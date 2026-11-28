use axum::http::StatusCode;
use axum::response::Html;
use minijinja::Environment;
use sqlx::SqlitePool;
use std::{path::PathBuf, sync::Arc};

use crate::{cli::Args, security::AuthConfig};

pub struct AppState {
    pub env: Environment<'static>,
    pub base_dir: PathBuf,
    pub auth: AuthConfig,
    pub args: Args,
    pub db: SqlitePool,
}
impl AppState {
    pub fn render<S: serde::Serialize>(
        &self,
        template_name: &str,
        ctx: S,
    ) -> Result<Html<String>, (StatusCode, String)> {
        let template = self.env.get_template(template_name).map_err(|err| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Template error: {}", err),
            )
        })?;

        let html = template.render(ctx).map_err(|err| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Render error: {}", err),
            )
        })?;
        Ok(Html(html))
    }
}
pub type SharedState = Arc<AppState>;
