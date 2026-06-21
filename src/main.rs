use {{project-name | snake_case}}::domains::example::{
    handler::routes as example_routes,
    usecase::ExampleUsecaseImpl,
};
use {{project-name | snake_case}}::infrastructure::{
    configuration::Config,
    database::conn_getting,
    repositories::example_repo::ExampleRepositoryImpl,
};
use std::net::SocketAddr;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::global();

    let db = conn_getting(Arc::new(config.clone()))
        .await
        .expect("Failed to connect to database");

    let db = Arc::new(db);

    let example_repo = Arc::new(ExampleRepositoryImpl::new(db.clone()));
    let example_usecase = Arc::new(ExampleUsecaseImpl::new(example_repo));

    let app = axum::Router::new()
        .nest(&config.server.api_prefix, example_routes(example_usecase));

    let listener = tokio::net::TcpListener::bind(config.server_address())
        .await
        .expect("Failed to bind server");

    tracing::info!("Server running on http://{}", config.server_address());

    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .expect("Server error");
}
