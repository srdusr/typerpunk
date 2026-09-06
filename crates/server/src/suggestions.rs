//! The suggestion box.
//!
//! One text field, sent to the maintainer, read on the admin screen. It is
//! deliberately not a forum: there is no thread, no reply and no public
//! listing, because every one of those is a moderation duty that lasts for
//! ever on a project with one maintainer.
//!
//! Signing in is not required. Most of the people worth hearing from are the
//! ones who bounced off the app before making an account, so the endpoint is
//! open and rate-limited by address instead.

use crate::auth::current_user_or_token;
use crate::error::AppError;
use crate::rate_limit::client_ip;
use crate::state::AppState;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use std::net::SocketAddr;
use std::sync::Arc;
use time::OffsetDateTime;

/// Short enough to be an accident, and long enough to say something real.
const MIN_BODY: usize = 10;
const MAX_BODY: usize = 2000;
const MAX_PAGE: usize = 40;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/suggestions", post(submit))
        .route("/api/suggestions/queue", get(queue))
        .route("/api/suggestions/:id/handled", post(mark_handled))
}

#[derive(Debug, Deserialize)]
pub struct SubmitBody {
    pub body: String,
    pub page: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SuggestionView {
    pub id: String,
    pub body: String,
    pub page: Option<String>,
    pub handled: bool,
    pub created_at: String,
    /// The account it came from, or None when it was sent signed out.
    pub username: Option<String>,
}

async fn submit(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<SubmitBody>,
) -> Result<impl IntoResponse, AppError> {
    if !state.suggestion_rate_limiter.check(client_ip(&headers, &addr)) {
        return Err(AppError::RateLimited);
    }

    let text = body.body.trim();
    let count = text.chars().count();
    if count < MIN_BODY || count > MAX_BODY {
        return Err(AppError::InvalidInput(format!(
            "a suggestion must be between {MIN_BODY} and {MAX_BODY} characters"
        )));
    }
    // Newlines are kept: this is prose somebody wrote, not a passage that has
    // to render on one line. Other control characters are not.
    if text.chars().any(|c| c.is_control() && c != '\n' && c != '\r') {
        return Err(AppError::InvalidInput("that contains control characters".into()));
    }

    let page = body
        .page
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty() && p.chars().count() <= MAX_PAGE);

    // Signed in is a bonus, not a requirement: it only means a reply is
    // possible.
    let user = current_user_or_token(&state.db, &jar, &headers).await;

    sqlx::query(
        "INSERT INTO suggestions (id, user_id, body, page, created_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(user.map(|u| u.id))
    .bind(text)
    .bind(&page)
    .bind(crate::auth::format_timestamp(OffsetDateTime::now_utc()))
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "status": "received" })))
}

/// Everything sent in, newest first. Moderators only - a suggestion is
/// addressed to the maintainer, not to the public.
async fn queue(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    require_moderator(&state, &jar, &headers).await?;

    let rows = sqlx::query(
        "SELECT s.id, s.body, s.page, s.handled, s.created_at, u.username
         FROM suggestions s
         LEFT JOIN users u ON u.id = s.user_id
         ORDER BY s.handled ASC, s.created_at DESC
         LIMIT 500",
    )
    .fetch_all(&state.db)
    .await?;

    let items: Vec<SuggestionView> = rows
        .iter()
        .map(|row| SuggestionView {
            id: row.try_get("id").unwrap_or_default(),
            body: row.try_get("body").unwrap_or_default(),
            page: row.try_get("page").unwrap_or(None),
            handled: row.try_get("handled").unwrap_or(false),
            created_at: row.try_get("created_at").unwrap_or_default(),
            username: row.try_get("username").unwrap_or(None),
        })
        .collect();

    Ok(Json(items))
}

async fn mark_handled(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_moderator(&state, &jar, &headers).await?;

    let result = sqlx::query("UPDATE suggestions SET handled = TRUE WHERE id = $1")
        .bind(&id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(serde_json::json!({ "status": "handled" })))
}

async fn require_moderator(
    state: &Arc<AppState>,
    jar: &CookieJar,
    headers: &HeaderMap,
) -> Result<(), AppError> {
    let user = current_user_or_token(&state.db, jar, headers)
        .await
        .ok_or(AppError::Unauthorized)?;
    let is_moderator: bool = sqlx::query_scalar("SELECT is_moderator FROM users WHERE id = $1")
        .bind(&user.id)
        .fetch_optional(&state.db)
        .await?
        .unwrap_or(false);
    if !is_moderator {
        // Unauthorized rather than NotFound: the caller is signed in, they
        // simply are not a moderator, and saying so is not a leak.
        return Err(AppError::Unauthorized);
    }
    Ok(())
}
