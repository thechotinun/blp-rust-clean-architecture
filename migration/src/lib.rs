pub use sea_orm_migration::prelude::*;

mod m20241206_000000_create_examples_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20241206_000000_create_examples_table::Migration),
        ]
    }
}
