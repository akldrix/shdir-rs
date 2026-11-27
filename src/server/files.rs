use std::path::Path as StdPath;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::CookieJar;
use minijinja::context;

use crate::state::SharedState;
use crate::{
    security::COOKIE_NAME,
    server::filesystem::{dir_walk, resolve_inside_path},
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct FileQuery {
    pub zip: Option<String>,
    pub media: Option<String>,
}
#[derive(Serialize)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct FileEntry {
    name: String,
    path: String,
    ext: String,
}

pub async fn get_login_page(
    State(state): State<SharedState>,
    jar: CookieJar,
) -> Result<Response, (StatusCode, String)> {
    if !state.auth.is_enabled() {
        return Ok(Redirect::to("/").into_response());
    }

    let authenticated = jar
        .get(COOKIE_NAME)
        .map(|cookie| state.auth.verify_code(cookie.value()))
        .unwrap_or(false);

    if authenticated {
        return Ok(Redirect::to("/").into_response());
    }

    Ok(state
        .render("login-page.html", context! {error => false,})?
        .into_response())
}
pub async fn get_main_page(
    State(state): State<SharedState>,
    Query(query): Query<FileQuery>,
) -> Result<Response, (StatusCode, String)> {
    render_directory(state, String::new()).await
}

pub async fn get_subpath_page(
    State(state): State<SharedState>,
    Path(subpath): Path<String>,
    Query(query): Query<FileQuery>,
) -> Result<Response, (StatusCode, String)> {
    render_directory(state, subpath).await
}

pub async fn get_dir_page(
    state: SharedState,
    subpath: String,
    query: FileQuery,
) -> Result<Response, (StatusCode, String)> {
    let target_path = resolve_inside_path(&state.base_dir, &subpath)
        .await
        .map_err(|err| {
            let status = match err.kind() {
                std::io::ErrorKind::NotFound => StatusCode::NOT_FOUND,
                std::io::ErrorKind::PermissionDenied => StatusCode::FORBIDDEN,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, err.to_string())
        })?;
    if !target_path.is_dir() {
        return Err((StatusCode::NOT_FOUND, "Directory not found".to_string()));
    }

    let items = dir_walk(&target_path)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    todo!()
}
pub async fn upload_files() {
    todo!()
}

async fn render_directory(
    state: SharedState,
    subpath: String,
) -> Result<Response, (StatusCode, String)> {
    let target_path = resolve_inside_path(&state.base_dir, &subpath)
        .await
        .map_err(|err| {
            let status = match err.kind() {
                std::io::ErrorKind::NotFound => StatusCode::NOT_FOUND,
                std::io::ErrorKind::PermissionDenied => StatusCode::FORBIDDEN,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };

            (status, err.to_string())
        })?;

    if target_path.is_file() {
        return Err((
            StatusCode::NOT_IMPLEMENTED,
            "Make downloading files later!!!!!!!".to_string(),
        ));
    }
    if !target_path.is_dir() {
        return Err((StatusCode::NOT_FOUND, "Directory not found".to_string()));
    }
    let items = dir_walk(&target_path)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for item in items {
        let rel_path = item
            .path
            .strip_prefix(&state.base_dir)
            .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

        let web_path = rel_path.to_string_lossy().replace('\\', "/");

        if item.is_dir {
            dirs.push(DirectoryEntry {
                name: item.name,
                path: web_path,
            });
        } else {
            let ext = StdPath::new(&item.name)
                .extension()
                .map(|ext| format!(".{}", ext.to_string_lossy()))
                .unwrap_or_default();

            files.push(FileEntry {
                name: item.name,
                path: web_path,
                ext,
            });
        }
    }
    let is_root = target_path == state.base_dir;

    let parent_path = if is_root {
        String::new()
    } else {
        target_path
            .parent()
            .and_then(|parent| parent.strip_prefix(&state.base_dir).ok())
            .map(|path| path.to_string_lossy().replace("\\", "/"))
            .unwrap_or_default()
    };
    let depth = subpath.split('/').filter(|part| !part.is_empty()).count();

    let show_home = depth >= 2;

    let html = state.render(
        "index.html",
        context! {
            files => files,
            dirs => dirs,
            subpath => subpath,
            parent_path => parent_path,
            is_root => is_root,
            root => "",
            show_home => show_home,
            upload => !state.args.no_upload,
        },
    )?;

    Ok(html.into_response())
}
