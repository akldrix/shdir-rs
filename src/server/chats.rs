use axum::{
    Form,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, Json, Redirect},
};

use crate::{
    database::{
        self,
        models::{Chat, Message},
    },
    state::SharedState,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct ChatsContext<'a> {
    chats: &'a [Chat],
}

#[derive(Deserialize)]
pub struct CreateChatForm {
    pub name: String,
}

#[derive(Serialize)]
struct MessageContext<'a> {
    messages: &'a [Message],
    chat_id: i64,
}

#[derive(Deserialize)]
pub struct MessageForm {
    text: String,
}

fn database_error(error: sqlx::Error) -> (StatusCode, String) {
    eprintln!("Database error: {error}");

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Database operation failed".to_string(),
    )
}

pub async fn get_chats(
    State(state): State<SharedState>,
) -> Result<Html<String>, (StatusCode, String)> {
    let chats = database::list_chats(&state.db)
        .await
        .map_err(database_error)?;

    state.render("chats.html", ChatsContext { chats: &chats })
}

pub async fn create_chat(
    State(state): State<SharedState>,
    Form(form): Form<CreateChatForm>,
) -> Result<Redirect, (StatusCode, String)> {
    let name = form.name.trim();

    if name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Chat name cannot be empty".to_string(),
        ));
    }
    if name.chars().count() > 69 {
        return Err((StatusCode::BAD_REQUEST, "Chat name is too long".to_string()));
    }
    database::create_chat(&state.db, name)
        .await
        .map_err(database_error)?;
    Ok(Redirect::to("/chat"))
}

pub async fn delete_chat(
    State(state): State<SharedState>,
    Path(chat_id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = database::delete_chat(&state.db, chat_id)
        .await
        .map_err(database_error)?;

    if !deleted {
        return Err((StatusCode::NOT_FOUND, "Chat not found".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_chats_messages(
    State(state): State<SharedState>,
    Path(chat_id): Path<i64>,
) -> Result<Html<String>, (StatusCode, String)> {
    let exists = database::chat_exists(&state.db, chat_id)
        .await
        .map_err(database_error)?;

    if !exists {
        return Err((StatusCode::NOT_FOUND, "Chat not found".to_string()));
    }
    let messages = database::list_messages(&state.db, chat_id)
        .await
        .map_err(database_error)?;

    state.render(
        "messages.html",
        MessageContext {
            messages: &messages,
            chat_id: chat_id,
        },
    )
}

pub async fn send_message(
    State(state): State<SharedState>,
    Path(chat_id): Path<i64>,
    Form(form): Form<MessageForm>,
) -> Result<Redirect, (StatusCode, String)> {
    if form.text.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Message cannot be empty".to_string(),
        ));
    }
    let exists = database::chat_exists(&state.db, chat_id)
        .await
        .map_err(database_error)?;

    if !exists {
        return Err((StatusCode::NOT_FOUND, "Chat not found".to_string()));
    }
    database::create_message(&state.db, chat_id, &form.text)
        .await
        .map_err(database_error)?;
    Ok(Redirect::to(&format!("/chat/{chat_id}")))
}

pub async fn update_message(
    State(state): State<SharedState>,
    Path((chat_id, message_id)): Path<(i64, i64)>,
    Form(form): Form<MessageForm>,
) -> Result<Json<Message>, (StatusCode, String)> {
    if form.text.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Message cannot be empty".to_string(),
        ));
    }

    let message = database::update_message(&state.db, chat_id, message_id, &form.text)
        .await
        .map_err(database_error)?;

    let Some(message) = message else {
        return Err((StatusCode::NOT_FOUND, "Message not found".to_string()));
    };
    Ok(Json(message))
}

pub async fn delete_message(
    State(state): State<SharedState>,
    Path((chat_id, message_id)): Path<(i64, i64)>,
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = database::delete_message(&state.db, chat_id, message_id)
        .await
        .map_err(database_error)?;

    if !deleted {
        return Err((StatusCode::NOT_FOUND, "Message not found".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}
