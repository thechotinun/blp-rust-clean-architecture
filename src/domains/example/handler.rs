use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::http::{
    exception::api_exception::ApiException,
    response::{api_response::ApiResource, pagination::PaginationMeta},
};
use super::{
    dto::{CreateExampleRequest, UpdateExampleRequest},
    usecase::ExampleUsecase,
};

#[derive(Clone)]
pub struct ExampleState {
    pub usecase: Arc<dyn ExampleUsecase>,
}

#[derive(Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u64>,
    pub limit: Option<u64>,
}

pub fn routes(usecase: Arc<dyn ExampleUsecase>) -> Router {
    Router::new()
        .route("/examples", get(list).post(create))
        .route("/examples/{id}", get(get_one).put(update).delete(delete_one))
        .with_state(ExampleState { usecase })
}

fn err_response(e: ApiException) -> axum::response::Response {
    ApiResource::error(e.error_code, e.error_message, e.errors, e.http_status).into_response()
}

async fn list(
    State(state): State<ExampleState>,
    Query(query): Query<PaginationQuery>,
) -> impl IntoResponse {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(10).min(100);

    match state.usecase.find_all(page, limit).await {
        Ok((data, total)) => {
            let meta = PaginationMeta::new(total, page, limit);
            ApiResource::success_with_pagination(data, None, meta.to_json()).into_response()
        }
        Err(e) => err_response(e),
    }
}

async fn get_one(
    State(state): State<ExampleState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match state.usecase.find_by_id(id).await {
        Ok(data) => ApiResource::success(Some(data)).into_response(),
        Err(e) => err_response(e),
    }
}

async fn create(
    State(state): State<ExampleState>,
    Json(body): Json<CreateExampleRequest>,
) -> impl IntoResponse {
    match state.usecase.create(body, "system".to_string()).await {
        Ok(data) => ApiResource::created(data).into_response(),
        Err(e) => err_response(e),
    }
}

async fn update(
    State(state): State<ExampleState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateExampleRequest>,
) -> impl IntoResponse {
    match state.usecase.update(id, body, "system".to_string()).await {
        Ok(data) => ApiResource::success(Some(data)).into_response(),
        Err(e) => err_response(e),
    }
}

async fn delete_one(
    State(state): State<ExampleState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match state.usecase.delete(id, "system".to_string()).await {
        Ok(_) => ApiResource::success::<()>(None).into_response(),
        Err(e) => err_response(e),
    }
}
