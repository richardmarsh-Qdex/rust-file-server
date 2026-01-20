use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
    routing::{get, post, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tower_http::services::ServeDir;
use tower_http::cors::CorsLayer;

type FileStore = Arc<RwLock<HashMap<String, FileMetadata>>>;

#[derive(Serialize, Deserialize, Clone)]
struct FileMetadata {
    name: String,
    size: u64,
    content_type: String,
    uploaded_at: String,
}

#[derive(Deserialize)]
struct UploadQuery {
    name: String,
}

#[tokio::main]
async fn main() {
    let file_store: FileStore = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/", get(root))
        .route("/api/files", get(list_files))
        .route("/api/files/:id", get(get_file_info))
        .route("/api/files/:id", delete(delete_file))
        .nest_service("/files", ServeDir::new("uploads"))
        .layer(CorsLayer::permissive())
        .with_state(file_store);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "message": "File Server API",
        "version": "1.0.0"
    }))
}

async fn list_files(
    axum::extract::State(store): axum::extract::State<FileStore>,
) -> Json<Vec<FileMetadata>> {
    let files = store.read().unwrap();
    Json(files.values().cloned().collect())
}

async fn get_file_info(
    Path(id): Path<String>,
    axum::extract::State(store): axum::extract::State<FileStore>,
) -> Result<Json<FileMetadata>, StatusCode> {
    let files = store.read().unwrap();
    match files.get(&id) {
        Some(metadata) => Ok(Json(metadata.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete_file(
    Path(id): Path<String>,
    axum::extract::State(store): axum::extract::State<FileStore>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mut files = store.write().unwrap();
    match files.remove(&id) {
        Some(_) => Ok(Json(serde_json::json!({
            "message": "File deleted successfully"
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}
