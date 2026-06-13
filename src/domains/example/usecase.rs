use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;
use std::sync::Arc;

use crate::http::exception::api_exception::ApiException;
use super::{
    dto::{CreateExampleRequest, ExampleResponse, UpdateExampleRequest},
    entity::Example,
    exception::ExampleException,
    repository::ExampleRepository,
};

#[async_trait]
pub trait ExampleUsecase: Send + Sync {
    async fn find_all(&self, page: u64, limit: u64) -> Result<(Vec<ExampleResponse>, u64), ApiException>;
    async fn find_by_id(&self, id: Uuid) -> Result<ExampleResponse, ApiException>;
    async fn create(&self, req: CreateExampleRequest, created_by: String) -> Result<ExampleResponse, ApiException>;
    async fn update(&self, id: Uuid, req: UpdateExampleRequest, updated_by: String) -> Result<ExampleResponse, ApiException>;
    async fn delete(&self, id: Uuid, deleted_by: String) -> Result<(), ApiException>;
}

pub struct ExampleUsecaseImpl {
    repo: Arc<dyn ExampleRepository>,
}

impl ExampleUsecaseImpl {
    pub fn new(repo: Arc<dyn ExampleRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl ExampleUsecase for ExampleUsecaseImpl {
    async fn find_all(&self, page: u64, limit: u64) -> Result<(Vec<ExampleResponse>, u64), ApiException> {
        let (examples, total) = self.repo.find_all_active(page, limit).await
            .map_err(|_| ExampleException::not_found())?;
        Ok((examples.into_iter().map(ExampleResponse::from).collect(), total))
    }

    async fn find_by_id(&self, id: Uuid) -> Result<ExampleResponse, ApiException> {
        let example = self.repo.find_by_id(id).await
            .map_err(|_| ExampleException::not_found())?
            .filter(|e| e.deleted_at.is_none())
            .ok_or_else(ExampleException::not_found)?;
        Ok(ExampleResponse::from(example))
    }

    async fn create(&self, req: CreateExampleRequest, created_by: String) -> Result<ExampleResponse, ApiException> {
        if self.repo.find_by_name(&req.name).await.ok().flatten().is_some() {
            return Err(ExampleException::already_exist());
        }

        let now = Utc::now().fixed_offset();
        let entity = Example {
            id: Uuid::new_v4(),
            name: req.name,
            status: true,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            deleted_at: None,
            deleted_by: None,
        };

        let result = self.repo.create(entity).await
            .map_err(|_| ExampleException::create_error())?;
        Ok(ExampleResponse::from(result))
    }

    async fn update(&self, id: Uuid, req: UpdateExampleRequest, updated_by: String) -> Result<ExampleResponse, ApiException> {
        let mut example = self.repo.find_by_id(id).await
            .map_err(|_| ExampleException::not_found())?
            .filter(|e| e.deleted_at.is_none())
            .ok_or_else(ExampleException::not_found)?;

        if let Some(name) = req.name {
            example.name = name;
        }
        if let Some(status) = req.status {
            example.status = status;
        }
        example.updated_at = Utc::now().fixed_offset();
        example.updated_by = updated_by;

        let result = self.repo.update(example).await
            .map_err(|_| ExampleException::update_error())?;
        Ok(ExampleResponse::from(result))
    }

    async fn delete(&self, id: Uuid, deleted_by: String) -> Result<(), ApiException> {
        let mut example = self.repo.find_by_id(id).await
            .map_err(|_| ExampleException::not_found())?
            .filter(|e| e.deleted_at.is_none())
            .ok_or_else(ExampleException::not_found)?;

        example.deleted_at = Some(Utc::now().fixed_offset());
        example.deleted_by = Some(deleted_by);

        self.repo.update(example).await
            .map_err(|_| ExampleException::delete_error())?;
        Ok(())
    }
}
