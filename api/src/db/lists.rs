use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgExecutor};
use tracing::{debug, instrument};
use uuid::Uuid;

#[derive(Clone, FromRow)]
pub struct ListRow {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[instrument(level = "debug", skip_all, fields(%owner_id, limit, offset), err(level = "debug"))]
pub async fn page_for_owner(
    ex: impl PgExecutor<'_>,
    owner_id: Uuid,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<ListRow>> {
    let rows = sqlx::query_as(include_str!("../../queries/lists/page_for_owner.sql"))
        .bind(owner_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(ex)
        .await?;
    debug!(count = rows.len(), "lists loaded");
    Ok(rows)
}

#[instrument(level = "debug", skip_all, fields(%owner_id), err(level = "debug"))]
pub async fn count_for_owner(ex: impl PgExecutor<'_>, owner_id: Uuid) -> sqlx::Result<i64> {
    let count = sqlx::query_scalar(include_str!("../../queries/lists/count_for_owner.sql"))
        .bind(owner_id)
        .fetch_one(ex)
        .await?;
    debug!(count, "lists counted");
    Ok(count)
}

#[instrument(level = "debug", skip_all, fields(%id, %owner_id), err(level = "debug"))]
pub async fn find_for_owner(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    owner_id: Uuid,
) -> sqlx::Result<Option<ListRow>> {
    let row = sqlx::query_as(include_str!("../../queries/lists/find_for_owner.sql"))
        .bind(id)
        .bind(owner_id)
        .fetch_optional(ex)
        .await?;
    debug!(found = row.is_some(), "list looked up");
    Ok(row)
}

/// Same as [`find_for_owner`], holding a row lock until the transaction ends:
/// every change to a list's content goes through it, one at a time.
#[instrument(level = "debug", skip_all, fields(%id, %owner_id), err(level = "debug"))]
pub async fn lock_for_owner(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    owner_id: Uuid,
) -> sqlx::Result<Option<ListRow>> {
    let row = sqlx::query_as(include_str!("../../queries/lists/lock_for_owner.sql"))
        .bind(id)
        .bind(owner_id)
        .fetch_optional(ex)
        .await?;
    debug!(found = row.is_some(), "list locked");
    Ok(row)
}

#[instrument(level = "debug", skip_all, fields(%id, %owner_id), err(level = "debug"))]
pub async fn create(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    owner_id: Uuid,
    name: &str,
) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/lists/create.sql"))
        .bind(id)
        .bind(owner_id)
        .bind(name)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "list inserted");
    Ok(())
}

#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn rename(ex: impl PgExecutor<'_>, id: Uuid, name: &str) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/lists/rename.sql"))
        .bind(id)
        .bind(name)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "list updated");
    Ok(())
}

#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn delete(ex: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/lists/delete.sql"))
        .bind(id)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "list deleted");
    Ok(())
}
