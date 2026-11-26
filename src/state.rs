use minijinja::Environment;
use std::{path::PathBuf, sync::Arc};

use crate::{cli::Args, security::AuthConfig};

pub struct AppState {
    pub env: Environment<'static>,
    pub base_dir: PathBuf,
    pub auth: AuthConfig,
    pub args: Args,
}

pub type SharedState = Arc<AppState>;
