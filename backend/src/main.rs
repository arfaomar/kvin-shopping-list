use axum::{routing::get, Router};
use axum::http::{header, HeaderValue, Request};
use axum::body::Body;
use axum::{response::IntoResponse};
use tower::{ServiceExt};
use tower_http::services::fs::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use std::net::{SocketAddr};
use mime_guess::from_path;

async fn serve_public(req: Request<Body>) -> impl IntoResponse {
    let path = req.uri().path().to_string();
    let mut res = ServeDir::new("public")
        .fallback(ServeFile::new("public/index.html"))
        .oneshot(req)
        .await
        .unwrap();  // TODO: handle error properly

    if path.ends_with(".wasm") {
        res.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/wasm"),
        );
    } else if let Some(mime) = from_path(&path).first() {
        res.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_str(mime.as_ref()).expect("invalid MIME type from mime_guess"),
        );
    }

    res
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/health", get(|| async { "OK" }))
        .fallback(serve_public)// This makes it to a single-page application!
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}