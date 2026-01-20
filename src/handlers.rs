use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub type FileStore = Arc<RwLock<HashMap<String, FileMetadata>>>;

#[derive(Serialize, Deserialize, Clone)]
pub struct FileMetadata {
    pub name: String,
    pub size: u64,
    pub content_type: String,
    pub uploaded_at: String,
}

pub async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "file-server"
    }))
}

pub async fn list_files(
    State(store): State<FileStore>,
) -> Json<Vec<FileMetadata>> {
    let files = store.read().unwrap();
    Json(files.values().cloned().collect())
}

pub async fn get_file_info(
    Path(id): Path<String>,
    State(store): State<FileStore>,
) -> Result<Json<FileMetadata>, StatusCode> {
    let files = store.read().unwrap();
    match files.get(&id) {
        Some(metadata) => Ok(Json(metadata.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}
