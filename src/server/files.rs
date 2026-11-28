use axum::{
    body::Body,
    extract::{Multipart, OriginalUri, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::CookieJar;
use minijinja::context;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use std::path::Path as StdPath;
use std::{
    io::{self, Write},
    path::{Path as FsPath, PathBuf},
};
use tokio::{fs as tokio_fs, io::AsyncWriteExt, sync::mpsc};
use tokio_stream::wrappers::ReceiverStream;
use tokio_util::io::ReaderStream;

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{
    security::COOKIE_NAME,
    server::filesystem::{dir_walk, resolve_inside_path},
    state::SharedState,
};
use serde::{Deserialize, Serialize};

pub const MAX_UPLOAD_SIZE: usize = 10 * 1024 * 1024 * 1024;
const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024 * 1024;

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
struct ZipSource {
    disk_path: PathBuf,
    entry_name: String,
    is_dir: bool,
}

struct ChannelWriter {
    sender: mpsc::Sender<Result<Vec<u8>, io::Error>>,
}

impl Write for ChannelWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        self.sender
            .blocking_send(Ok(buf.to_vec()))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "Client disconnected"))?;
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

type HandlerResult = Result<Response, (StatusCode, String)>;
type UploadResult = Result<Redirect, (StatusCode, String)>;

fn map_io_error(err: io::Error) -> (StatusCode, String) {
    let status = match err.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => StatusCode::NOT_FOUND,
        io::ErrorKind::PermissionDenied => StatusCode::FORBIDDEN,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, err.to_string())
}

pub async fn get_login_page(State(state): State<SharedState>, jar: CookieJar) -> HandlerResult {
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
) -> HandlerResult {
    handle_files_request(state, String::new(), query).await
}

pub async fn get_subpath_page(
    State(state): State<SharedState>,
    Path(subpath): Path<String>,
    Query(query): Query<FileQuery>,
) -> HandlerResult {
    handle_files_request(state, subpath, query).await
}

pub async fn upload_root(
    State(state): State<SharedState>,
    OriginalUri(uri): OriginalUri,
    multipart: Multipart,
) -> UploadResult {
    upload_to_directory(state, String::new(), uri.path().to_string(), multipart).await
}

pub async fn upload_subpath(
    State(state): State<SharedState>,
    Path(subpath): Path<String>,
    OriginalUri(uri): OriginalUri,
    multipart: Multipart,
) -> UploadResult {
    upload_to_directory(state, subpath, uri.path().to_string(), multipart).await
}

async fn upload_to_directory(
    state: SharedState,
    subpath: String,
    return_to: String,
    mut multipart: Multipart,
) -> UploadResult {
    if state.args.no_upload {
        return Err((StatusCode::FORBIDDEN, "File uploads are disabled".into()));
    }
    let target_dir = resolve_inside_path(&state.base_dir, &subpath)
        .await
        .map_err(map_io_error)?;
    let mut uploaded = 0usize;

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|err| (StatusCode::BAD_REQUEST, err.to_string()))?
    {
        if field.name() != Some("files") {
            continue;
        }
        let filename = field
            .file_name()
            .ok_or((StatusCode::BAD_REQUEST, "Missing filename".to_string()))?
            .to_string();
        if filename.is_empty()
            || filename == "."
            || filename == ".."
            || filename.contains("/")
            || filename.contains("\\")
            || filename.chars().any(char::is_control)
        {
            return Err((StatusCode::BAD_REQUEST, "Invalid fiilename".into()));
        }
        let destination = target_dir.join(&filename);

        let temp = tempfile::Builder::new()
            .prefix(".shdir-upload-")
            .tempfile_in(&target_dir)
            .map_err(map_io_error)?;

        let std_file = temp.reopen().map_err(map_io_error)?;

        let mut output = tokio::fs::File::from_std(std_file);
        let mut file_size = 0u64;

        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|err| (StatusCode::BAD_REQUEST, err.to_string()))?
        {
            file_size = file_size
                .checked_add(chunk.len() as u64)
                .ok_or((StatusCode::PAYLOAD_TOO_LARGE, "File is too large".into()))?;

            if file_size > MAX_FILE_SIZE {
                return Err((
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "File exceeds upload limit".into(),
                ));
            }
            output.write_all(&chunk).await.map_err(map_io_error)?;
        }
        output.flush().await.map_err(map_io_error)?;
        drop(output);

        temp.persist(&destination)
            .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.error.to_string()))?;
        uploaded += 1;
        tracing::info!(
            filename = %filename,
            size = file_size,
            "File uploaded"
        );
    }
    if uploaded == 0 {
        return Err((StatusCode::BAD_REQUEST, "No files were uploaded".into()));
    }

    tracing::info!(
        count = uploaded,
        directory = %target_dir.display(),
        "Upload completed"
    );
    Ok(Redirect::to(&return_to))
}

async fn handle_files_request(
    state: SharedState,
    subpath: String,
    query: FileQuery,
) -> HandlerResult {
    if let Some(zip_path) = query.zip {
        return download_directory_zip(&state, &zip_path).await;
    }

    if let Some(media_path) = query.media {
        let target = resolve_inside_path(&state.base_dir, &media_path)
            .await
            .map_err(map_io_error)?;
        if !target.is_file() {
            return Err((StatusCode::NOT_FOUND, "File not found".into()));
        }
        return file_stream(target, true).await;
    }
    let target_path = resolve_inside_path(&state.base_dir, &subpath)
        .await
        .map_err(map_io_error)?;

    if target_path.is_file() {
        return file_stream(target_path, false).await;
    }
    if !target_path.is_dir() {
        return Err((StatusCode::NOT_FOUND, "Directory not found".into()));
    }
    render_directory(state, subpath, target_path).await
}

async fn render_directory(
    state: SharedState,
    subpath: String,
    target_path: PathBuf,
) -> HandlerResult {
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
                .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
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

async fn file_stream(path: PathBuf, inline: bool) -> HandlerResult {
    let file = tokio_fs::File::open(&path).await.map_err(map_io_error)?;
    let metadata = file.metadata().await.map_err(map_io_error)?;
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("download");

    let disposition = make_disposition(if inline { "inline" } else { "attachment" }, filename)?;
    let content_type = if inline {
        mime_guess::from_path(&path)
            .first_or_octet_stream()
            .to_string()
    } else {
        "application/octet-stream".to_string()
    };
    let stream = ReaderStream::with_capacity(file, 64 * 1024);

    let mut response = Response::new(Body::from_stream(stream));

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
    );

    response
        .headers_mut()
        .insert(header::CONTENT_DISPOSITION, disposition);

    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&metadata.len().to_string())
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
    );

    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    Ok(response)
}

fn make_disposition(kind: &str, filename: &str) -> Result<HeaderValue, (StatusCode, String)> {
    let fallback: String = filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();

    let encoded = utf8_percent_encode(filename, NON_ALPHANUMERIC);
    let value = format!("{kind}; filename=\"{fallback}\"; filename*=UTF-8''{encoded}");
    HeaderValue::from_str(&value).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

async fn collect_zip_sources(root: &FsPath) -> io::Result<Vec<ZipSource>> {
    let mut entries = Vec::new();
    let mut pending = vec![root.to_path_buf()];

    while let Some(current_dir) = pending.pop() {
        let mut reader = tokio_fs::read_dir(&current_dir).await?;

        while let Some(entry) = reader.next_entry().await? {
            let file_type = entry.file_type().await?;

            if file_type.is_symlink() {
                continue;
            }

            let path = entry.path();

            let relative = path
                .strip_prefix(root)
                .map_err(|_| io::Error::other("Invalid archive path"))?;
            let mut entry_name = relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");

            if file_type.is_dir() {
                entry_name.push('/');

                entries.push(ZipSource {
                    disk_path: path.clone(),
                    entry_name,
                    is_dir: true,
                });

                pending.push(path);
            } else if file_type.is_file() {
                entries.push(ZipSource {
                    disk_path: path,
                    entry_name,
                    is_dir: false,
                });
            }
        }
    }
    entries.sort_by(|a, b| a.entry_name.cmp(&b.entry_name));
    Ok(entries)
}

fn create_zip(
    entries: Vec<ZipSource>,
    output: ChannelWriter,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut archive = ZipWriter::new_stream(output);

    for entry in entries {
        if entry.is_dir {
            archive.add_directory(
                entry.entry_name,
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
            )?;
        } else {
            archive.start_file(
                entry.entry_name,
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
            )?;
            let mut file = std::fs::File::open(&entry.disk_path)?;
            std::io::copy(&mut file, &mut archive)?;
        }
    }
    archive.finish()?;
    Ok(())
}

async fn download_directory_zip(state: &SharedState, relative_path: &str) -> HandlerResult {
    let target = resolve_inside_path(&state.base_dir, relative_path)
        .await
        .map_err(map_io_error)?;

    if !target.is_dir() {
        return Err((StatusCode::NOT_FOUND, "Directory not found".into()));
    }
    let entries = collect_zip_sources(&target).await.map_err(map_io_error)?;

    let archive_name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "root".to_string());

    let disposition = make_disposition("attachment", &format!("{archive_name}.zip"))?;

    let (tx, rx) = mpsc::channel(16);

    let error_tx = tx.clone();

    tokio::task::spawn_blocking(move || {
        let result = create_zip(entries, ChannelWriter { sender: tx });

        if let Err(err) = result {
            let _ = error_tx.blocking_send(Err(io::Error::other(err.to_string())));
        }
    });

    let stream = ReceiverStream::new(rx);

    let mut response = Response::new(Body::from_stream(stream));

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/zip"),
    );

    response
        .headers_mut()
        .insert(header::CONTENT_DISPOSITION, disposition);

    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    Ok(response)
}
