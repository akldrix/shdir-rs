use axum::{
    body::Body,
    extract::State,
    http::Request,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use axum_extra::extract::CookieJar;

use crate::{security::COOKIE_NAME, state::SharedState};

pub async fn require_auth(
    State(state): State<SharedState>,
    jar: CookieJar,
    req: Request<Body>,
    next: Next,
) -> Response {
    if !state.auth.is_enabled() {
        return next.run(req).await;
    }
    let path = req.uri().path();

    if path == "/login" || path.starts_with("/static/") {
        return next.run(req).await;
    }

    let valid = jar
        .get(COOKIE_NAME)
        .map(|cookie| state.auth.verify_code(cookie.value()))
        .unwrap_or(false);

    if valid {
        next.run(req).await
    } else {
        Redirect::to("/login").into_response()
    }
}
