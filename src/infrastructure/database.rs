use crate::infrastructure::configuration::Config;
use sea_orm::{Database, ConnectOptions, DbErr, DatabaseConnection};
use std::sync::Arc;
use std::time::Duration;    

pub async fn conn_getting(config: Arc<Config>) -> Result<DatabaseConnection, DbErr> {
    let database_url = config.database.url.clone();

    let mut opt = ConnectOptions::new(database_url);

    opt.max_connections(100)
       .min_connections(5)
       .connect_timeout(Duration::from_secs(8))
       .acquire_timeout(Duration::from_secs(8))
       .idle_timeout(Duration::from_secs(8))
       .max_lifetime(Duration::from_secs(8 * 60 * 60))
       .sqlx_logging(true)
       .sqlx_logging_level(log::LevelFilter::Info);

    let db = Database::connect(opt).await?;

    Ok(db)
}