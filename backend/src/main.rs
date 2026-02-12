use axum::body::Body;
use axum::http::{HeaderValue, Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::{Router, routing::get, routing::post};
use kvin::Kvin;
use mime_guess::from_path;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::signal;
use tokio::sync::RwLock;
use tower::ServiceExt;
use tower_http::services::fs::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;

mod api;
mod error;
mod pexels;

use crate::api::{AppState, get_image, kv_delete, kv_get, kv_post, kv_put};

async fn serve_public(req: Request<Body>) -> impl IntoResponse {
    let path = req.uri().path().to_string();
    let mut res = match ServeDir::new("public")
        .fallback(ServeFile::new("public/index.html"))
        .oneshot(req)
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(target: "backend", "Failed to serve static file: {}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response();
        }
    };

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

    res.into_response()
}

fn load_env() {
    // PathBuf for correct path handling
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let env_path = manifest_dir.join(".env");

    match dotenvy::from_path(env_path) {
        Ok(_) => info!(target: "backend", "Environment file loaded successfully"),
        Err(e) => {
            error!(target: "backend", "Failed to load .env file: {}", e);
            std::process::exit(1);
        }
    }
}

fn open_kvin() -> Kvin {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let env_data_dir = std::env::var("DATA_DIR").ok();
    let data_dir = manifest_dir.join(env_data_dir.unwrap());

    match Kvin::open(data_dir) {
        Ok(kvin) => {
            info!(target: "backend", "Kvin store loaded successfully");
            kvin
        }
        Err(e) => {
            error!(target: "backend", "Failed to open Kvin store: {}", e);
            std::process::exit(1);
        }
    }
}

async fn close_kvin(state: AppState) {
    // PathBuf for correct path handling
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let env_data_dir = std::env::var("DATA_DIR").ok();
    let data_dir = manifest_dir.join(env_data_dir.unwrap());

    info!(target: "backend", "Saving Kvin store to disk at {:?}", data_dir);
    let store = state.kvin.write().await;
    let _ = store.save_to_dir(data_dir);
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_span_events(FmtSpan::CLOSE)
        .with_ansi(true)
        .with_level(true)
        .with_env_filter(EnvFilter::new("backend=debug"))
        .init();

    load_env();

    let kvin = open_kvin();

    let pexels_key = std::env::var("PEXELS_API_KEY").unwrap_or_else(|_| {
        error!(target: "backend", "PEXELS_API_KEY is missing in environment");
        std::process::exit(1);
    });

    let state = AppState {
        kvin: Arc::new(RwLock::new(kvin)),
        http: reqwest::Client::new(),
        pexels_key,
    };

    let app = Router::new()
        .route("/api/health", get(|| async { "OK" }))
        .route("/api/kv/{key}", get(kv_get).put(kv_put).delete(kv_delete))
        .route("/api/kv", post(kv_post))
        .route("/api/image", get(get_image))
        .fallback(serve_public) // This makes it to a single-page application!
        .with_state(state.clone())
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => {
            info!(target: "backend", "Listening on http://{}", addr);
            listener
        }
        Err(e) => {
            error!(target: "backend", "Failed to bind to address {}: {}", addr, e);
            std::process::exit(1);
        }
    };

    let shutdown_signal = async {
        signal::ctrl_c().await.expect("Failed to listen for ctrl-c");
        warn!(target: "backend", "Ctrl-C received, shutting down gracefully...");
    };

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await
        .unwrap();

    close_kvin(state.clone()).await;
}
