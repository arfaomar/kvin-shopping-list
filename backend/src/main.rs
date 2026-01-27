use axum::{routing::post, routing::get, Router};
use axum::http::{header, HeaderValue, Request};
use axum::body::Body;
use axum::{response::IntoResponse};
use tower::{ServiceExt};
use tower_http::services::fs::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use std::net::{SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use kvin::{Kvin};
use mime_guess::from_path;
use tokio::signal;
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;

mod api;
use crate::api::{kv_put, kv_get, kv_post, kv_delete, AppState};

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

fn open_kvin() -> AppState {
    // PathBuf for correct path handling
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let env_data_dir = std::env::var("DATA_DIR").ok();
    let data_dir = manifest_dir.join(env_data_dir.unwrap());

    let kvin = Kvin::open(data_dir);
    match kvin {
        Ok(kvin) => {
            info!(target: "backend", "Kvin store loaded successfully");
            AppState {
                kvin: Arc::new(RwLock::new(kvin)),
            }
        }
        Err(e) => {
            error!(target: "backend", "Failed to load .env file: {}", e);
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

    let state = open_kvin();

    let app = Router::new()
        .route("/api/health", get(|| async { "OK" }))
        .route("/api/kv/{key}", get(kv_get).put(kv_put).delete(kv_delete))
        .route("/api/kv", post(kv_post))
        .fallback(serve_public)// This makes it to a single-page application!
        .with_state(state.clone())
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => {
            info!(target: "backend", "Listening on http://{}", addr);
            listener
        },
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