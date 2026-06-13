use crate::http::exception::error_codes::get_error_message;
use std::fmt;

#[derive(Debug, Clone)]
pub struct ApiException {
    pub error_code: u32,
    pub error_message: String,
    pub errors: Vec<String>,
    pub http_status: u16,
}

impl ApiException {
    pub fn new(error_code: u32, errors: Vec<String>, http_status: u16) -> Self {
        Self {
            error_code,
            error_message: get_error_message(error_code).to_string(),
            errors,
            http_status,
        }
    }

    pub fn with_default_status(error_code: u32, errors: Vec<String>) -> Self {
        Self::new(error_code, errors, 422)
    }
}

impl fmt::Display for ApiException {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "ApiException: {} (code: {}, status: {})",
            self.error_message, self.error_code, self.http_status
        )
    }
}

impl std::error::Error for ApiException {}
