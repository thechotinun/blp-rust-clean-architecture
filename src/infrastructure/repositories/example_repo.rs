use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::common::base_repository::{BaseRepository, RepositoryResult};
use crate::domains::example::entity::Example;
use crate::domains::example::repository::ExampleRepository;
use crate::infrastructure::models::example::{self, ActiveModel, Entity as ExampleEntity};

pub struct ExampleRepositoryImpl {
    db: Arc<DatabaseConnection>,
}

impl ExampleRepositoryImpl {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }
}

fn to_entity(model: example::Model) -> Example {
    Example {
        id: model.id,
        name: model.name,
        status: model.status,
        created_at: model.created_at,
        created_by: model.created_by,
        updated_at: model.updated_at,
        updated_by: model.updated_by,
        deleted_at: model.deleted_at,
        deleted_by: model.deleted_by,
    }
}

fn to_active_model(entity: Example) -> ActiveModel {
    ActiveModel {
        id: ActiveValue::Set(entity.id),
        name: ActiveValue::Set(entity.name),
        status: ActiveValue::Set(entity.status),
        created_at: ActiveValue::Set(entity.created_at),
        created_by: ActiveValue::Set(entity.created_by),
        updated_at: ActiveValue::Set(entity.updated_at),
        updated_by: ActiveValue::Set(entity.updated_by),
        deleted_at: ActiveValue::Set(entity.deleted_at),
        deleted_by: ActiveValue::Set(entity.deleted_by),
    }
}

#[async_trait]
impl BaseRepository<Example, Uuid> for ExampleRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Example>> {
        let result = ExampleEntity::find_by_id(id)
            .one(self.db.as_ref())
            .await?;
        Ok(result.map(to_entity))
    }

    async fn find_all(&self) -> RepositoryResult<Vec<Example>> {
        let results = ExampleEntity::find().all(self.db.as_ref()).await?;
        Ok(results.into_iter().map(to_entity).collect())
    }

    async fn create(&self, entity: Example) -> RepositoryResult<Example> {
        let result = to_active_model(entity).insert(self.db.as_ref()).await?;
        Ok(to_entity(result))
    }

    async fn update(&self, entity: Example) -> RepositoryResult<Example> {
        let result = to_active_model(entity).update(self.db.as_ref()).await?;
        Ok(to_entity(result))
    }

    async fn delete(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = ExampleEntity::delete_by_id(id)
            .exec(self.db.as_ref())
            .await?;
        Ok(result.rows_affected > 0)
    }
}

#[async_trait]
impl ExampleRepository for ExampleRepositoryImpl {
    async fn find_by_name(&self, name: &str) -> RepositoryResult<Option<Example>> {
        let result = ExampleEntity::find()
            .filter(example::Column::Name.eq(name))
            .one(self.db.as_ref())
            .await?;
        Ok(result.map(to_entity))
    }

    async fn find_all_active(&self, page: u64, limit: u64) -> RepositoryResult<(Vec<Example>, u64)> {
        let paginator = ExampleEntity::find()
            .filter(example::Column::DeletedAt.is_null())
            .paginate(self.db.as_ref(), limit);

        let total = paginator.num_items().await?;
        let results = paginator.fetch_page(page - 1).await?;

        Ok((results.into_iter().map(to_entity).collect(), total))
    }
}
