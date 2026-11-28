use crate::colors::{BLUE, RESET};
use crate::security::COOKIE_NAME;
use crate::state::SharedState;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use minijinja::context;
use rand::Rng;
use serde::Deserialize;
use subtle::ConstantTimeEq;

#[derive(Clone)]
pub struct AuthConfig {
    is_enabled: bool,
    server_code: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub code: String,
}

pub fn constant_time_eq(l: &str, r: &str) -> bool {
    l.as_bytes().ct_eq(r.as_bytes()).into()
}

impl AuthConfig {
    pub fn new(auth_flag: bool, code: Option<String>) -> Self {
        if let Some(code) = code {
            print!("\n{BLUE}Auth code: {code}{RESET}\n");
            Self {
                is_enabled: true,
                server_code: Some(code),
            }
        } else if auth_flag {
            let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
            print!("\n{BLUE}Auth code: {code}{RESET}\n");

            Self {
                is_enabled: true,
                server_code: Some(code),
            }
        } else {
            Self {
                is_enabled: false,
                server_code: None,
            }
        }
    }
    pub fn is_enabled(&self) -> bool {
        self.is_enabled
    }
    pub fn verify_code(&self, input: &str) -> bool {
        self.server_code
            .as_deref()
            .map(|expected| constant_time_eq(input, expected))
            .unwrap_or(false)
    }
}

pub async fn login(
    State(state): State<SharedState>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Result<Response, (StatusCode, String)> {
    if !state.auth.is_enabled {
        return Ok(Redirect::to("/").into_response());
    }
    if !state.auth.verify_code(&form.code) {
        let html = state.render("login-page.html", context! {error => true,})?;

        return Ok((StatusCode::UNAUTHORIZED, html).into_response());
    }
    let mut cookie = Cookie::new(COOKIE_NAME, form.code);

    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Lax);
    cookie.set_path("/");
    cookie.set_secure(state.args.https);

    Ok((jar.add(cookie), Redirect::to("/")).into_response())
}
