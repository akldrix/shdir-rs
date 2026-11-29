mod cli;
mod colors;
mod database;
mod embedded;
mod security;
mod server;
mod state;
use crate::cli::Args;
use crate::cli::make_qr;
use crate::security::AuthConfig;
use crate::security::auth::login;
use crate::security::https;
use crate::security::middleware::require_auth;
use crate::server::chats;
use crate::server::files::MAX_UPLOAD_SIZE;
use crate::server::files::get_subpath_page;
use crate::server::files::{get_login_page, get_main_page, upload_root, upload_subpath};
use crate::state::{AppState, SharedState};
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::put;
use axum::{
    Router,
    body::Body,
    http::{Request, Response as HttpResponse},
    routing::{get, post},
};
use clap::Parser;
use directories::ProjectDirs;
use local_ip_address::local_ip;
use minijinja::{Environment, path_loader};
use std::error::Error;
use std::time::Duration;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tracing::Span;
use tracing_subscriber::EnvFilter;

fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(true)
        .with_target(false)
        .compact()
        .init();
}

fn get_ip() -> String {
    match local_ip() {
        Ok(ip) => ip.to_string(),
        Err(_) => "127.0.0.1".to_string(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    init_logging();

    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Could not set default provider");

    let project_dirs = ProjectDirs::from("com", "shdir", "Shdir")
        .ok_or("Cannot determine application data directory")?;

    let data_dir = project_dirs.data_local_dir();

    std::fs::create_dir_all(data_dir)?;

    let db_path = data_dir.join("shdir.sqlite3");
    let db = database::connect(&db_path).await?;
    database::migrate(&db).await?;

    tracing::info!(
        database = %db_path.display(),
        "Database initialized"
    );

    let mut env = Environment::new();
    let template_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates");
    let static_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");
    env.set_loader(path_loader(template_dir));

    env.add_filter("truncate", |value: String, len: usize| -> String {
        if value.chars().count() <= len {
            value
        } else {
            let truncated: String = value.chars().take(len).collect();
            format!("{truncated}...")
        }
    });

    let args = Args::parse();
    let auth_flag = args.auth || args.code.is_some();
    let auth = AuthConfig::new(auth_flag, args.code.clone());
    let https_enabled = args.https;
    let port = args.port;

    let base_dir = args
        .dir
        .clone()
        .map_or_else(|| std::env::current_dir(), Ok)?;

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));

    let state = SharedState::new(AppState {
        env,
        base_dir,
        auth,
        args,
        db,
    });
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(|request: &Request<Body>| {
            tracing::info_span!(
                "http_request",
                method = %request.method(),
                uri = %request.uri(),
                version = ?request.version(),
            )
        })
        .on_request(|_request: &Request<Body>, _span: &Span| {
            tracing::info!("Request started,");
        })
        .on_response(
            |response: &HttpResponse<Body>, latency: Duration, _span: &Span| {
                tracing::info!(
                    status = %response.status(),
                    latency_ms = latency.as_millis(),
                    "Request completed,"
                );
            },
        );
    make_qr(&state.args, &get_ip());
    let app = Router::new()
        .route("/login", get(get_login_page).post(login))
        .route("/", get(get_main_page).post(upload_root))
        .route("/{*subpath}", get(get_subpath_page).post(upload_subpath))
        .route("/chat", get(chats::get_chats).post(chats::create_chat))
        .route(
            "/chat/{chat_id}",
            get(chats::get_chats_messages)
                .post(chats::send_message)
                .delete(chats::delete_chat),
        )
        .route(
            "/chat/{chat_id}/messages/{message_id}",
            put(chats::update_message).delete(chats::delete_message),
        )
        .nest_service("/static", ServeDir::new(static_dir))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_SIZE))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .layer(trace_layer)
        .with_state(state);

    if https_enabled {
        let tls_config = https::create_temp_tls_config(&get_ip()).await?;

        axum_server::bind_rustls(addr, tls_config)
            .serve(app.into_make_service())
            .await?;
    } else {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
    }

    Ok(())
}
