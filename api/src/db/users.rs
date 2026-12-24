use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgExecutor};
use tracing::{debug, instrument};
use uuid::Uuid;

#[derive(FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub username: String,
    pub is_admin: bool,
    pub token_version: i32,
}

#[derive(FromRow)]
pub struct CredentialsRow {
    pub id: Uuid,
    pub username: String,
    pub is_admin: bool,
    pub token_version: i32,
    pub password_hash: Option<String>,
}

#[derive(FromRow)]
pub struct UserSummaryRow {
    pub id: Uuid,
    pub username: String,
    pub is_admin: bool,
    pub invitation_expires_at: Option<DateTime<Utc>>,
    pub has_password: bool,
    pub list_count: i64,
}

#[instrument(level = "debug", skip_all, fields(username), err(level = "debug"))]
pub async fn upsert_admin(
    ex: impl PgExecutor<'_>,
    username: &str,
    password_hash: &str,
) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/users/upsert_admin.sql"))
        .bind(Uuid::new_v4())
        .bind(username)
        .bind(password_hash)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "administrator upserted");
    Ok(())
}

#[instrument(
    level = "debug",
    skip_all,
    fields(except_username),
    err(level = "debug")
)]
pub async fn demote_admins(ex: impl PgExecutor<'_>, except_username: &str) -> sqlx::Result<u64> {
    let result = sqlx::query(include_str!("../../queries/users/demote_admins.sql"))
        .bind(except_username)
        .execute(ex)
        .await?;
    debug!(
        rows = result.rows_affected(),
        "other administrators demoted"
    );
    Ok(result.rows_affected())
}

// The username stays out of the logs: people type their password there by mistake.
#[instrument(level = "debug", skip_all, err(level = "debug"))]
pub async fn find_credentials(
    ex: impl PgExecutor<'_>,
    username: &str,
) -> sqlx::Result<Option<CredentialsRow>> {
    let row = sqlx::query_as(include_str!("../../queries/users/find_credentials.sql"))
        .bind(username)
        .fetch_optional(ex)
        .await?;
    debug!(found = row.is_some(), "credentials looked up");
    Ok(row)
}

#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn find(ex: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<UserRow>> {
    let row = sqlx::query_as(include_str!("../../queries/users/find.sql"))
        .bind(id)
        .fetch_optional(ex)
        .await?;
    debug!(found = row.is_some(), "user looked up");
    Ok(row)
}

/// Returns `false` when the username is taken.
#[instrument(level = "debug", skip_all, fields(%id, username), err(level = "debug"))]
pub async fn create(ex: impl PgExecutor<'_>, id: Uuid, username: &str) -> sqlx::Result<bool> {
    let result = sqlx::query(include_str!("../../queries/users/create.sql"))
        .bind(id)
        .bind(username)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "user inserted");
    Ok(result.rows_affected() == 1)
}

#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn delete(ex: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/users/delete.sql"))
        .bind(id)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "user deleted");
    Ok(())
}

#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn set_password(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    password_hash: &str,
) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/users/set_password.sql"))
        .bind(id)
        .bind(password_hash)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "password updated");
    Ok(())
}

/// Leaves the row alone when the password changed since `old_hash` was read.
#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn replace_password_hash(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    old_hash: &str,
    new_hash: &str,
) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!(
        "../../queries/users/replace_password_hash.sql"
    ))
    .bind(id)
    .bind(old_hash)
    .bind(new_hash)
    .execute(ex)
    .await?;
    debug!(rows = result.rows_affected(), "password hash replaced");
    Ok(())
}

/// Revokes every token issued to the user so far.
#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn bump_token_version(ex: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/users/bump_token_version.sql"))
        .bind(id)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "token version bumped");
    Ok(())
}

#[instrument(level = "debug", skip_all, err(level = "debug"))]
pub async fn count(ex: impl PgExecutor<'_>) -> sqlx::Result<i64> {
    let count = sqlx::query_scalar(include_str!("../../queries/users/count.sql"))
        .fetch_one(ex)
        .await?;
    debug!(count, "users counted");
    Ok(count)
}

#[instrument(level = "debug", skip_all, fields(limit, offset), err(level = "debug"))]
pub async fn page(
    ex: impl PgExecutor<'_>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<UserSummaryRow>> {
    let rows = sqlx::query_as(include_str!("../../queries/users/page.sql"))
        .bind(limit)
        .bind(offset)
        .fetch_all(ex)
        .await?;
    debug!(count = rows.len(), "users loaded");
    Ok(rows)
}
