use crate::errors::{AppError, AppResult};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{CreateItemPayload, Item, UpdateItemPayload};

type DbPool = State<PgPool>;

pub async fn create_item_handler(
    State(pool): DbPool,
    Json(payload): Json<CreateItemPayload>,
) -> AppResult<impl IntoResponse> {
    let item = sqlx::query_as::<_, Item>(
        r#"
        INSERT INTO items (name,description)
        Values ($1)
        RETURNING id,name,description,created_at,updated_at
        "#,
    )
    .bind(payload.name)
    .bind(payload.description)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn list_items_handler(State(pool): DbPool) -> AppResult<impl IntoResponse> {
    let items = sqlx::query_as::<_, Item>(
        r#"
        SELECT id,name,description,created_at,updated_at
        FROM items
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(items))
}

pub async fn get_item_handler(
    State(pool): DbPool,
    Path(item_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let item = sqlx::query_as::<_, Item>(
        r#"
        SELECT id,name,description,created_at,updated_at
        FROM items
        WHERE id = $1
        "#,
    )
    .bind(item_id)
    .fetch_one(&pool)
    .await?;

    Ok(Json(item))
}

pub async fn update_item_handler(
    State(pool): DbPool,
    Path(item_id): Path<Uuid>,
    Json(payload): Json<UpdateItemPayload>,
) -> AppResult<impl IntoResponse> {
    let current_item = sqlx::query_as::<_, Item>(
        r#"
        SELECT id,name,description,created_at,updated_at
        FROM items
        WHERE id = $1 
        "#,
    )
    .bind(item_id)
    .fetch_optional(&pool)
    .await?;

    let item_to_update = match current_item {
        Some(item) => item,
        None =>  return Err(AppError::NotFound),
    };

    let name = payload.name.unwrap_or(item_to_update.name().to_string());
    let description = payload.description.unwrap_or(item_to_update.description());

    let updated_item = sqlx::query_as::<_,Item>(
        r#"
        UPDATE items
        SET name = $1, description = $2
        WHERE id = $3
        RETURNING id, name,description,created_at,updated_at
        "#
        
    )
    .bind(name)
    .bind(description)
    .bind(item_id)
    .fetch_one(&pool)
    .await?;

    Ok(Json(updated_item))
}

pub async fn delete_item_handler(
    State(pool): DbPool,
    Path(item_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let result = sqlx::query(
        r#"
        DELETE FROM items
        WHERE id = $1
        "#
    )
    .bind(item_id)
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
