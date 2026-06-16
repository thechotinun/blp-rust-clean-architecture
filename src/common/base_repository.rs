use async_trait::async_trait;

pub type RepositoryError = Box<dyn std::error::Error + Send + Sync>;
pub type RepositoryResult<T> = Result<T, RepositoryError>;

#[async_trait]
pub trait BaseRepository<T, ID: Send> {
    async fn find_by_id(&self, id: ID) -> RepositoryResult<Option<T>>;
    async fn find_all(&self) -> RepositoryResult<Vec<T>>;
    async fn create(&self, entity: T) -> RepositoryResult<T>;
    async fn update(&self, entity: T) -> RepositoryResult<T>;
    async fn delete(&self, id: ID) -> RepositoryResult<bool>;
}
