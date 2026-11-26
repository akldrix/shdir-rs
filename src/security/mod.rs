pub mod auth;
pub mod middleware;

pub use auth::AuthConfig;
pub const COOKIE_NAME: &str = "shdir_session";
