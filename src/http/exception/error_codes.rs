use once_cell::sync::Lazy;
use std::collections::HashMap;

pub static ERROR_CODES: Lazy<HashMap<u32, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();

    // General errors
    m.insert(0, "UNDEFINED_ERROR");
    m.insert(900000, "PROTOTYPE_ERROR");
    m.insert(900403, "UNAUTHORIZED");
    m.insert(900422, "VALIDATE_ERROR");
    m.insert(900423, "BAD_REQUEST");

    m.insert(100101, "AUTH_SERVICE_ERROR");
    m.insert(100102, "AUTH_UNAUTHORIZED");

    m.insert(200101, "EXAMPLE_NOT_FOUND");
    m.insert(200102, "EXAMPLE_DELETE_ERROR");
    m.insert(200103, "EXAMPLE_CREATE_ERROR");
    m.insert(200104, "EXAMPLE_UPDATE_ERROR");
    m.insert(200105, "EXAMPLE_EXIST");

    m
});

pub fn get_error_message(code: u32) -> &'static str {
    ERROR_CODES.get(&code).unwrap_or(&"UNKNOWN_ERROR")
}
