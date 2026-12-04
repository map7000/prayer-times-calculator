use crate::api::error::AppError;
use crate::api::handlers::{health, methods, prayer_times, qibla, range};
use crate::AppState;
use axum::{
    http::Uri,
    routing::{any, get},
    Router,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/api/v1/methods", get(methods::get_methods))
        .route("/api/v1/prayer-times", get(prayer_times::get_prayer_times))
        .route(
            "/api/v1/prayer-times/range",
            axum::routing::get(range::get_prayer_times_range),
        )
        .route("/api/v1/qibla", get(qibla::get_qibla))
        // Unknown API paths must be JSON 404s; the SPA fallback in `main` only
        // applies to non-API paths.
        .route("/api/{*rest}", any(api_not_found))
}

async fn api_not_found(uri: Uri) -> AppError {
    AppError::NotFound(format!("No API route for {}", uri.path()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn unknown_api_paths_return_json_404() {
        let response = router()
            .with_state(AppState {})
            .oneshot(
                Request::builder()
                    .uri("/api/does-not-exist")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/json"
        );
    }

    #[tokio::test]
    async fn unversioned_api_paths_return_json_404() {
        let response = router()
            .with_state(AppState {})
            .oneshot(
                Request::builder()
                    .uri("/api/methods")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/json"
        );
    }

    #[tokio::test]
    async fn versioned_api_paths_are_served() {
        let response = router()
            .with_state(AppState {})
            .oneshot(
                Request::builder()
                    .uri("/api/v1/methods")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
