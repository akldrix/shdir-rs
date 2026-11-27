mod cli;
mod colors;
mod security;
mod server;
mod state;
use crate::cli::Args;
use crate::cli::make_qr;
use crate::security::AuthConfig;
use crate::security::auth::login;
use crate::security::middleware::require_auth;
use crate::server::files::{get_login_page, get_main_page, upload_files};
use crate::state::{AppState, SharedState};
use axum::middleware;
use axum::{
    Router,
    routing::{get, post},
};
use clap::Parser;
use local_ip_address::local_ip;
use minijinja::{Environment, path_loader};
use std::error::Error;
use tower_http::services::ServeDir;

fn get_ip() -> String {
    match local_ip() {
        Ok(ip) => ip.to_string(),
        Err(_) => "127.0.0.1".to_string(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut env = Environment::new();
    let template_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates");
    let static_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");
    env.set_loader(path_loader(template_dir));
    let args = Args::parse();
    let auth_flag = args.auth || args.code.is_some();
    let auth = AuthConfig::new(auth_flag, args.code.clone());
    let port = args.port.clone();
    let base_dir = args
        .dir
        .clone()
        .map_or_else(|| std::env::current_dir(), Ok)?;

    let state = SharedState::new(AppState {
        env,
        base_dir,
        auth,
        args,
    });

    make_qr(&state.args, &get_ip());
    let app = Router::new()
        .route("/login", get(get_login_page).post(login))
        .route("/", get(get_main_page).post(upload_files))
        .route("/{*subpath}", get(get_main_page).post(upload_files))
        .nest_service("/static", ServeDir::new(static_dir))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
