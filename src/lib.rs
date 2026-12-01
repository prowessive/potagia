use axum::{Router, response::Html, routing::get};

const HOMEPAGE_HTML: &str = "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>¡Magia Potagia!</title></head><body><main>¡Magia Potagia!</main></body></html>";

pub fn app() -> Router {
    Router::new().route("/", get(homepage))
}

async fn homepage() -> Html<&'static str> {
    Html(HOMEPAGE_HTML)
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use tower::ServiceExt;

    use super::{HOMEPAGE_HTML, app};

    #[tokio::test]
    async fn homepage_returns_the_expected_html() {
        let response = app()
            .oneshot(Request::get("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body.as_ref(), HOMEPAGE_HTML.as_bytes());
        assert_eq!(HOMEPAGE_HTML.matches("¡Magia Potagia!").count(), 2);
    }

    #[tokio::test]
    async fn unknown_route_returns_not_found() {
        let response = app()
            .oneshot(Request::get("/missing").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn unsupported_method_returns_method_not_allowed() {
        let response = app()
            .oneshot(Request::post("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
}
