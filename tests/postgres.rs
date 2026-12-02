#![cfg(feature = "postgres-integration-tests")]

use std::{env, fs};

use axum::{body::Body, http::Request};
use potagia::{app, storage::AssetStore};
use tower::ServiceExt;

#[tokio::test]
async fn creates_the_database_and_serves_seeded_assets() {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let asset_directory = tempfile::tempdir().unwrap();
    let nested_directory = asset_directory.path().join("images");
    fs::create_dir(&nested_directory).unwrap();

    let homepage = b"<!doctype html><html><body>PostgreSQL-backed</body></html>";
    let image = [0_u8, 1, 2, 255];
    fs::write(asset_directory.path().join("index.html"), homepage).unwrap();
    fs::write(nested_directory.join("rabbit.bin"), image).unwrap();

    let store = AssetStore::initialize(&database_url, asset_directory.path())
        .await
        .unwrap();

    assert_eq!(
        store.get_file("/images/rabbit.bin").await.unwrap(),
        Some(image.to_vec())
    );

    let response = app(store)
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(body.as_ref(), homepage);
}
