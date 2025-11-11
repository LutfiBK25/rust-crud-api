use std::net::SocketAddr;

use axum::{
    Router,
    routing::{delete, get, post, put},
};
use sqlx::postgres::PgPoolOptions;
use tower_http::trace::{DefaultMakeSpan, TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod errors;
mod handler;
mod models;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configuration work(.env if it exists)
    dotenvy::dotenv().ok();

    // Initialize tracing (for logging)
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_crud=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    //Get database URL from env variable
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    //Create a database connection
    let db_pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    tracing::info!("Database pool created successfully.");

    // Define Application routes
    let app = Router::new()
        .route("/items", post(handler::create_item_handler))
        .route("/items", get(handler::list_items_handler))
        .route("/items/{id}", get(handler::get_item_handler))
        .route("/items/{id}", put(handler::update_item_handler))
        .route("/items/{id}", delete(handler::delete_item_handler))
        .with_state(db_pool)
        .layer(
            TraceLayer::new_for_http().make_span_with(DefaultMakeSpan::new().include_headers(true)),
        );

    let port_str = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let port = port_str.parse::<u16>().unwrap();

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on {}.", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app.into_make_service()).await?;

    Ok(())
}
