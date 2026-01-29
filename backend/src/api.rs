use crate::error::ApiError;
use axum::Json;
use axum::extract::{Json as AxumJson, Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use kvin::{BorrowedValue, Key, KvStore, Kvin, Value};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::from_str;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error};

// It allows sharing the Kvin instance across different parts of the application
// with thread-safe read and write access.
#[derive(Clone)]
pub struct AppState {
    pub kvin: Arc<RwLock<Kvin>>,
    pub http: reqwest::Client,
    pub pexels_key: String,
}

#[derive(Deserialize, Serialize)]
pub struct JsonProducts {
    products: Vec<JsonEntry>,
}

#[derive(Deserialize, Serialize)]
struct JsonEntry {
    name: String,
    amount: u32,
    description: Option<String>,
    image_url: Option<String>,
}

pub async fn kv_post(
    State(state): State<AppState>,
    AxumJson(payload): AxumJson<JsonProducts>,
) -> Result<impl IntoResponse, ApiError> {
    let json_str = serde_json::to_string(&payload)?;
    let value = Value::Text(json_str);

    let uuid = uuid::Uuid::new_v4().to_string();
    let mut store = state.kvin.write().await;

    store.put(Key::Text(uuid.clone()), value)?; // KeyExists -> 409 automatically

    debug!(target: "backend", "(POST) Created new key successfully");
    Ok((StatusCode::CREATED, uuid))
}

pub async fn kv_get(
    State(state): State<AppState>,
    Path(key_str): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let store = state.kvin.read().await;

    let v = store.get(Key::Text(key_str))?; // Kv error -> ApiError mapping

    let v = match v {
        Some(v) => v,
        None => return Err(ApiError::NotFound),
    };

    let s = match v {
        BorrowedValue::Text(t) => t,
        _ => return Err(ApiError::UnsupportedValueType),
    };

    let response: JsonProducts = from_str(s).map_err(|e| {
        // treat as server-side data corruption rather than client error
        tracing::error!(target: "backend", "(GET) Stored JSON invalid: {e:?}");
        ApiError::UnsupportedValueType
    })?;

    debug!(target: "backend", "(GET) Retrieved key successfully");
    Ok((StatusCode::OK, AxumJson(response)))
}

pub async fn kv_put(
    State(state): State<AppState>,
    Path(key_str): Path<String>,
    AxumJson(payload): AxumJson<JsonProducts>,
) -> Result<impl IntoResponse, ApiError> {
    let json_str = serde_json::to_string(&payload)?;
    let value = Value::Text(json_str);

    let mut store = state.kvin.write().await;
    store.update(&Key::Text(key_str), value)?; // KeyNotFound -> 404

    debug!(target: "backend", "(PUT) Updated key successfully");
    Ok(StatusCode::NO_CONTENT)
}

pub async fn kv_delete(
    State(state): State<AppState>,
    Path(key_str): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let mut store = state.kvin.write().await;

    let deleted = store.delete(Key::Text(key_str))?;
    match deleted {
        Some(_) => Ok({
            debug!(target: "backend", "(DELETE) Deleted key successfully");
            StatusCode::NO_CONTENT
        }),
        None => Err({
            debug!(target: "backend", "(DELETE) Key not found");
            ApiError::NotFound
        }),
    }
}

#[derive(Serialize)]
pub struct ImageResponse {
    url: Option<String>,
}

pub async fn get_image(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<ImageResponse>, ApiError> {
    debug!(target: "backend", "(GET_IMAGE) Handling image request with params: {:?}", params);
    let query = params
        .get("query")
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();

    debug!(target: "backend", "(GET_IMAGE) Received image query: '{}'", query);
    if query.is_empty() {
        debug!(target: "backend", "(GET_IMAGE) Image query is empty");
        return Ok(Json(ImageResponse { url: None }));
    }

    debug!(target: "backend", "(GET_IMAGE) Fetching image from Pexels for query: '{} {:?}'", query, state.pexels_key);
    let url = crate::pexels::fetch_tiny_image(&state.http, &state.pexels_key, query)
        .await
        .map_err(|e| {
            error!(target: "backend", "(GET_IMAGE) Failed to fetch image from Pexels: {}", e);
            ApiError::UnsupportedValueType
        })?;

    debug!(target: "backend", "(GET_IMAGE) Fetched image URL successfully");
    Ok(Json(ImageResponse { url }))
}
