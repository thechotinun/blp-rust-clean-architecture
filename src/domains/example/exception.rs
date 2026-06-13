use crate::http::exception::api_exception::ApiException;

pub struct ExampleException;

impl ExampleException {
    pub fn not_found() -> ApiException {
        ApiException::new(200101, vec![], 404)
    }

    pub fn already_exist() -> ApiException {
        ApiException::with_default_status(200105, vec![])
    }

    pub fn create_error() -> ApiException {
        ApiException::with_default_status(200103, vec![])
    }

    pub fn update_error() -> ApiException {
        ApiException::with_default_status(200104, vec![])
    }

    pub fn delete_error() -> ApiException {
        ApiException::with_default_status(200102, vec![])
    }
}
