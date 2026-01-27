use std::sync::Arc;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use kvin::{Key, Kvin, Value, KvStore, BorrowedValue};
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string};
use tokio::sync::RwLock;
use axum::extract::{State, Path, Json as AxumJson};
use tracing::{debug, error};

// It allows sharing the Kvin instance across different parts of the application
// with thread-safe read and write access.
#[derive(Clone)]
pub struct AppState {
    pub(crate) kvin: Arc<RwLock<Kvin>>,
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

pub async fn kv_post (
    State(state): State<AppState>,
    AxumJson(payload): AxumJson<JsonProducts>,
) -> impl IntoResponse {

    let value = match to_string(&payload) {
        Ok(json_str) => Value::Text(json_str),
        Err(e) => {
            error!(target: "backend", "(POST) Error serializing JSON: {:?}", e);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let uuid = uuid::Uuid::new_v4().to_string();
    let mut store = state.kvin.write().await;
    match store.put(Key::Text(uuid.clone()), value) {
        Ok(_) => {
            debug!(target: "backend", "(POST) Stored entry successfully with UUID: {:?}", uuid);
            (StatusCode::OK, uuid).into_response()
        },
        Err(e) => {
            debug!(target: "backend", "(POST) Error storing entry: {:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        },
    }
}

pub async fn kv_get(
    State(state): State<AppState>,
    Path(key_str): Path<String>,
) -> impl IntoResponse {

    let key = Key::Text(key_str.clone());

    let store = state.kvin.read().await;

    match store.get(&key) {
        Ok(Some(v)) => {
            let value_str : String = match v {
                BorrowedValue::Text(text) => text.to_string(),
                _ => "Unsupported value type".to_string(),
            };

            let response: JsonProducts = match from_str(&value_str) {
                Ok(products) => products,
                Err(e) => {
                    error!(target: "backend", "(GET) Error parsing JSON for key {:?}: {:?}", key_str, e);
                    return (StatusCode::INTERNAL_SERVER_ERROR, "Error parsing JSON").into_response();
                }
            };

            debug!(target: "backend", "(GET) Key found: {:?}", key_str);
            (StatusCode::OK, AxumJson(response)).into_response()
        },
        Ok(None) => {
            debug!(target: "backend", "(GET) Key not found: {:?}", key_str);
            (StatusCode::NOT_FOUND, "Key not found").into_response()
        },
        Err(e) => {
            error!(target: "backend", "(GET) Error retrieving key {:?}: {:?}", key_str, e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        },
    }
}

pub async fn kv_put(
    State(state): State<AppState>,
    Path(key_str): Path<String>,
    AxumJson(payload): AxumJson<JsonProducts>,
) -> impl IntoResponse {

    let key = Key::Text(key_str.clone());

    let value = match to_string(&payload) {
        Ok(json_str) => Value::Text(json_str),
        Err(e) => {
            error!(target: "backend", "(PUT) Error serializing JSON for key {:?}: {:?}", key_str, e);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let mut store = state.kvin.write().await;
    match store.update(&key, value) {
        Ok(_) => {
            debug!(target: "backend", "(PUT) Stored entry successfully for key: {:?}", key_str);
            StatusCode::OK.into_response()
        },
        Err(e) => {
            debug!(target: "backend", "(PUT) Error storing key {:?}: {:?}", key_str, e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        },
    }
}

pub async fn kv_delete(
    State(state): State<AppState>,
    Path(key_str): Path<String>,
) -> impl IntoResponse {

    let key = Key::Text(key_str.clone());

    let mut store = state.kvin.write().await;
    match store.delete(&key) {
        Ok(_) => {
            debug!(target: "backend", "(DELETE) Key deleted successfully: {:?}", key_str);
            StatusCode::OK.into_response()
        },
        Err(e) => {
            debug!(target: "backend", "(DELETE) Error deleting key {:?}: {:?}", key_str, e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        },
    }
}