pub mod auth;
pub mod https;
pub mod middleware;
pub use auth::AuthConfig;
pub const COOKIE_NAME: &str = "shdir_session";
