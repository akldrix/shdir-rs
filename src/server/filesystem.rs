use std::path::{Path, PathBuf};
use tokio::{fs, io};

pub struct Fs {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
}

pub async fn resolve_inside_path(base_dir: &Path, relative_path: &str) -> io::Result<PathBuf> {
    let sub = base_dir.join(relative_path);
    let target = tokio::fs::canonicalize(sub).await?;

    if !target.starts_with(base_dir) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Access denied",
        ));
    }
    Ok(target)
}

pub async fn dir_walk(dir: &Path) -> io::Result<Vec<Fs>> {
    let mut all_in_dir: Vec<Fs> = Vec::new();

    let mut entries = fs::read_dir(dir).await?;

    while let Some(entry) = entries.next_entry().await? {
        let metadata = entry.metadata().await?;
        let path = entry.path();
        let file_type = entry.file_type().await?;

        let item = Fs {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir: file_type.is_dir(),
            size: if file_type.is_dir() {
                0
            } else {
                metadata.len()
            },
            path: path,
        };
        all_in_dir.push(item);
    }

    Ok(all_in_dir)
}
