use axum::{
    extract::rejection::JsonRejection,
    response::{IntoResponse, Response},
};
use garde::Validate;

use crate::http::response::api_response::ApiResource;

pub fn rejection_to_response(rejection: JsonRejection) -> Response {
    let (error_code, message, http_status) = match &rejection {
        JsonRejection::MissingJsonContentType(_) => (
            900423u32,
            "Content-Type must be application/json".to_string(),
            400u16,
        ),
        JsonRejection::JsonDataError(e) => (
            900422,
            e.body_text().replace(
                "Failed to deserialize the JSON body into the target type: ",
                "",
            ),
            422,
        ),
        JsonRejection::JsonSyntaxError(e) => (
            900422,
            e.body_text().replace(
                "Failed to deserialize the JSON body into the target type: ",
                "",
            ),
            422,
        ),
        _ => (900423, "Bad request".to_string(), 400),
    };
    ApiResource::error(error_code, message, vec![], http_status).into_response()
}

pub fn validate_payload<T>(data: &T) -> Result<(), Response>
where
    T: Validate,
    T::Context: Default,
{
    data.validate().map_err(|report| {
        let errors: Vec<String> = report
            .iter()
            .map(|(path, error)| format!("{path}: {error}"))
            .collect();
        ApiResource::error(900422, "Validation failed".to_string(), errors, 422)
            .into_response()
    })
}
