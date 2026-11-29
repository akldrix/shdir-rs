pub mod models;
use std::path::Path;

use sqlx::{
    SqlitePool,
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::{
    database::models::{Chat, Message},
    server::chats,
};
static MIGRATOR: Migrator = sqlx::migrate!();

pub async fn connect(db_path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    Ok(pool)
}
pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

pub async fn list_chats(pool: &SqlitePool) -> Result<Vec<Chat>, sqlx::Error> {
    sqlx::query_as::<_, Chat>("SELECT id, name FROM chats ORDER BY id DESC")
        .fetch_all(pool)
        .await
}

pub async fn create_chat(pool: &SqlitePool, name: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO chats (name) VALUES (?)")
        .bind(name)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_chat(pool: &SqlitePool, chat_id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM chats
WHERE id = ?",
    )
    .bind(chat_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn chat_exists(pool: &SqlitePool, chat_id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_scalar::<_, i64>("SELECT id FROM chats WHERE id = ?")
        .bind(chat_id)
        .fetch_optional(pool)
        .await?;

    Ok(result.is_some())
}

pub async fn list_messages(pool: &SqlitePool, chat_id: i64) -> Result<Vec<Message>, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        "SELECT id, text, chat_id
FROM messages
WHERE chat_id = ?
ORDER BY id DESC",
    )
    .bind(chat_id)
    .fetch_all(pool)
    .await
}

pub async fn create_message(
    pool: &SqlitePool,
    chat_id: i64,
    text: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO messages (chat_id, text) VALUES (?, ?)")
        .bind(chat_id)
        .bind(text)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_message(
    pool: &SqlitePool,
    chat_id: i64,
    message_id: i64,
    text: &str,
) -> Result<Option<Message>, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        "UPDATE messages
        SET text = ?
        WHERE chat_id = ? AND id = ?
        RETURNING id, text, chat_id",
    )
    .bind(text)
    .bind(chat_id)
    .bind(message_id)
    .fetch_optional(pool)
    .await
}

pub async fn delete_message(
    pool: &SqlitePool,
    chat_id: i64,
    message_id: i64,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM messages
WHERE chat_id = ? AND id = ?",
    )
    .bind(chat_id)
    .bind(message_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
