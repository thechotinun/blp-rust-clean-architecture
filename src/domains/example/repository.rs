use async_trait::async_trait;
use uuid::Uuid;

use crate::common::base_repository::{BaseRepository, RepositoryResult};
use super::entity::Example;

#[async_trait]
pub trait ExampleRepository: BaseRepository<Example, Uuid> + Send + Sync {
    async fn find_by_name(&self, name: &str) -> RepositoryResult<Option<Example>>;
    async fn find_all_active(&self, page: u64, limit: u64) -> RepositoryResult<(Vec<Example>, u64)>;
}
