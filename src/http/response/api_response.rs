use crate::http::exception::http_status::get_status_message;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<serde_json::Value>,
    pub status: StatusInfo,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorResponse {
    pub status: StatusInfo,
    pub error: ErrorInfo,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusInfo {
    pub code: u16,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorInfo {
    pub code: u32,
    pub message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
}

pub struct ApiResource;

impl ApiResource {
    pub fn success<T: Serialize>(data: Option<T>) -> ApiResponse<T> {
        ApiResponse {
            data,
            links: None,
            meta: None,
            status: StatusInfo {
                code: 200,
                message: get_status_message(200).to_string(),
            },
        }
    }

    pub fn success_with_pagination<T: Serialize>(
        data: T,
        links: Option<serde_json::Value>,
        meta: serde_json::Value,
    ) -> ApiResponse<T> {
        ApiResponse {
            data: Some(data),
            links,
            meta: Some(meta),
            status: StatusInfo {
                code: 200,
                message: get_status_message(200).to_string(),
            },
        }
    }

    pub fn created<T: Serialize>(data: T) -> ApiResponse<T> {
        ApiResponse {
            data: Some(data),
            links: None,
            meta: None,
            status: StatusInfo {
                code: 201,
                message: get_status_message(201).to_string(),
            },
        }
    }

    pub fn error(
        error_code: u32,
        error_message: String,
        errors: Vec<String>,
        http_status: u16,
    ) -> ApiErrorResponse {
        ApiErrorResponse {
            status: StatusInfo {
                code: http_status,
                message: get_status_message(http_status).to_string(),
            },
            error: ErrorInfo {
                code: error_code,
                message: error_message,
                errors,
            },
        }
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        let status_code = StatusCode::from_u16(self.status.code).unwrap_or(StatusCode::OK);
        (status_code, Json(self)).into_response()
    }
}

impl IntoResponse for ApiErrorResponse {
    fn into_response(self) -> Response {
        let status_code =
            StatusCode::from_u16(self.status.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status_code, Json(self)).into_response()
    }
}
