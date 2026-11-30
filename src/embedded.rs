use axum::{
    body::Body,
    extract::Path,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use minijinja::Environment;
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "templates/"]
pub struct Templates;

#[derive(Embed)]
#[folder = "static/"]
pub struct StaticFiles;

pub fn template_env() -> Environment<'static> {
    let mut env = Environment::new();

    env.set_loader(|name| {
        let template =
            Templates::get(name).and_then(|file| String::from_utf8(file.data.into_owned()).ok());
        Ok(template)
    });
    env
}

pub async fn serve_static(Path(path): Path<String>) -> Response {
    let path = path.trim_start_matches("/");

    if path.is_empty() || path.split("/").any(|part| part == "." || part == "..") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(file) = StaticFiles::get(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let content_type = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();

    let mut response = Response::new(Body::from(file.data.into_owned()));

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type)
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );

    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    response
}
