# Rust File Server

A file server built with Rust, Tokio, and Axum.

## Features

- File listing
- File metadata
- File deletion
- Static file serving

## Build and Run

```bash
cargo build --release
cargo run
```

## API Endpoints

- GET / - API info
- GET /api/files - List all files
- GET /api/files/:id - Get file info
- DELETE /api/files/:id - Delete file
- GET /files/:filename - Serve file
