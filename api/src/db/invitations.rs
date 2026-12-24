use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgExecutor};
use tracing::{debug, instrument};
use uuid::Uuid;

#[derive(FromRow)]
pub struct PendingInvitationRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub expires_at: DateTime<Utc>,
}

#[instrument(level = "debug", skip_all, fields(%user_id), err(level = "debug"))]
pub async fn revoke_pending(ex: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/invitations/revoke_pending.sql"))
        .bind(user_id)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "pending invitations deleted");
    Ok(())
}

#[instrument(level = "debug", skip_all, fields(%user_id, %expires_at), err(level = "debug"))]
pub async fn create(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    token_hash: &[u8],
    expires_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/invitations/create.sql"))
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(token_hash)
        .bind(expires_at)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "invitation inserted");
    Ok(())
}

/// Locks the invitation row, so that it can be accepted only once.
#[instrument(level = "debug", skip_all, err(level = "debug"))]
pub async fn find_pending(
    ex: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> sqlx::Result<Option<PendingInvitationRow>> {
    let row = sqlx::query_as(include_str!("../../queries/invitations/find_pending.sql"))
        .bind(token_hash)
        .fetch_optional(ex)
        .await?;
    debug!(found = row.is_some(), "pending invitation looked up");
    Ok(row)
}

#[instrument(level = "debug", skip_all, fields(%id), err(level = "debug"))]
pub async fn mark_used(ex: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    let result = sqlx::query(include_str!("../../queries/invitations/mark_used.sql"))
        .bind(id)
        .execute(ex)
        .await?;
    debug!(rows = result.rows_affected(), "invitation marked as used");
    Ok(())
}
