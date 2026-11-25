use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::EnvFilter;

mod api;
mod services;

#[derive(Clone)]
pub struct AppState {
    // Future: DB pools, config, caches
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("info"))
        .init();

    let state = AppState {};
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .merge(api::routes::router())
        .layer(cors)
        .with_state(state);

    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    // Bind to all interfaces so the service is reachable from other
    // containers/pods (e.g. prayingtimes-timeskeeper) and not just localhost.
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("🕌 Prayer Times API starting on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
