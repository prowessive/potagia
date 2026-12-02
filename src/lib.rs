use axum::{
    Router,
    body::Body,
    extract::{Path, State},
    http::{Response, StatusCode, header},
    response::IntoResponse,
    routing::get,
};

pub mod storage;

pub trait AssetRepository: Clone + Send + Sync + 'static {
    fn get_file<'a>(
        &'a self,
        path: &'a str,
    ) -> impl std::future::Future<Output = Result<Option<Vec<u8>>, String>> + Send + 'a;
}

pub fn app<S: AssetRepository>(store: S) -> Router {
    Router::new()
        .route("/", get(homepage::<S>))
        .route("/{*path}", get(asset::<S>))
        .with_state(store)
}

async fn homepage<S: AssetRepository>(State(store): State<S>) -> Response<Body> {
    serve_file(&store, "/index.html").await
}

async fn asset<S: AssetRepository>(
    Path(path): Path<String>,
    State(store): State<S>,
) -> Response<Body> {
    serve_file(&store, &format!("/{path}")).await
}

async fn serve_file<S: AssetRepository>(store: &S, path: &str) -> Response<Body> {
    match store.get_file(path).await {
        Ok(Some(file)) => {
            let mut content_type = mime_guess::from_path(path)
                .first_or_octet_stream()
                .to_string();
            if content_type.starts_with("text/") || content_type.contains("javascript") {
                content_type.push_str("; charset=utf-8");
            }

            match Response::builder()
                .header(header::CONTENT_TYPE, content_type)
                .body(Body::from(file))
            {
                Ok(response) => response,
                Err(error) => {
                    tracing::error!(%error, "Failed to build an asset response");
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
            }
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::error!(%error, path, "Failed to load an asset from PostgreSQL");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use tower::ServiceExt;

    use super::{AssetRepository, app};

    #[derive(Clone, Default)]
    struct MemoryAssetRepository(HashMap<String, Vec<u8>>);

    impl AssetRepository for MemoryAssetRepository {
        #[allow(clippy::manual_async_fn)]
        fn get_file<'a>(
            &'a self,
            path: &'a str,
        ) -> impl std::future::Future<Output = Result<Option<Vec<u8>>, String>> + Send + 'a
        {
            async move { Ok(self.0.get(path).cloned()) }
        }
    }

    #[tokio::test]
    async fn homepage_returns_the_expected_html() {
        let expected_html = b"<!doctype html><html><main>Magic</main></html>";
        let store = MemoryAssetRepository(HashMap::from([(
            "/index.html".to_owned(),
            expected_html.to_vec(),
        )]));
        let response = app(store)
            .oneshot(Request::get("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body.as_ref(), expected_html);
    }

    #[tokio::test]
    async fn unknown_route_returns_not_found() {
        let response = app(MemoryAssetRepository::default())
            .oneshot(Request::get("/missing").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn unsupported_method_returns_method_not_allowed() {
        let response = app(MemoryAssetRepository::default())
            .oneshot(Request::post("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn serves_assets_with_content_type_from_the_path() {
        let store = MemoryAssetRepository(HashMap::from([(
            "/styles.css".to_owned(),
            b"body {}".to_vec(),
        )]));

        let response = app(store)
            .oneshot(Request::get("/styles.css").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/css; charset=utf-8"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body.as_ref(), b"body {}");
    }
}
