use axum::Router;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
};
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

    // Optionally serve the built web UI from the same origin as the API.
    // Anything that isn't an API route falls back to index.html so the SPA
    // can be served without an extra web server.
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "static".to_string());
    let index_file = format!("{static_dir}/index.html");
    let static_files = ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_file));

    let app = Router::new()
        .merge(api::routes::router())
        .fallback_service(static_files)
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
