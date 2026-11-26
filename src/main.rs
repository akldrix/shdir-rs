mod cli;
mod colors;
mod security;
mod server;
mod state;
use crate::cli::Args;
use std::{path::PathBuf, sync::Arc};

use crate::server::dir_walk;
use crate::state::SharedState;
use axum::middleware;
use axum::{
    Router,
    response::Redirect,
    routing::{get, post},
};
use minijinja::{Environment, path_loader};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let mut env = Environment::new();
    env.set_loader(path_loader("templates"));

    let app = Router::new()
        .route("/login", get(get_login_page).post(login))
        .route("/", get(get_main_page).post(upload_files))
        .nest_service("/static", ServeDir::new("static"));
}

// async fn get_login_page(args: Args, auth: AuthConfig) -> Redirect {}
