use garde::Validate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::entity::Example;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateExampleRequest {
    #[garde(length(min = 1, max = 255))]
    pub name: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateExampleRequest {
    #[garde(inner(length(min = 1, max = 255)))]
    pub name: Option<String>,
    #[garde(skip)]
    pub status: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleResponse {
    pub id: Uuid,
    pub name: String,
    pub status: bool,
}

impl From<Example> for ExampleResponse {
    fn from(e: Example) -> Self {
        Self {
            id: e.id,
            name: e.name,
            status: e.status,
        }
    }
}
