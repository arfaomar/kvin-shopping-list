use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use tracing::{debug, error};
#[derive(Debug)]
pub enum ApiError {
    Kv(kvin::KvinError),
    Json(serde_json::Error),
    UnsupportedValueType,
    NotFound,
}

impl From<kvin::KvinError> for ApiError {
    fn from(e: kvin::KvinError) -> Self {
        Self::Kv(e)
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, msg) = match &self {
            ApiError::NotFound => {
                debug!(target: "backend", "API error: not found");
                (StatusCode::NOT_FOUND, "not found".to_string())
            }

            ApiError::UnsupportedValueType => {
                error!(target: "backend", "API error: unsupported value type in store");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "unsupported value type".to_string(),
                )
            }

            ApiError::Json(e) => {
                debug!(target: "backend", "API error: invalid json: {:?}", e);
                (StatusCode::BAD_REQUEST, "invalid json".to_string())
            }

            ApiError::Kv(e) => {
                use kvin::KvinError::*;
                match e {
                    KeyNotFound => {
                        debug!(target: "backend", "API error: key not found");
                        (StatusCode::NOT_FOUND, "key not found".to_string())
                    }

                    KeyExists => {
                        debug!(target: "backend", "API error: key already exists");
                        (StatusCode::CONFLICT, "key already exists".to_string())
                    }

                    MalformedEntry | IncompleteBody | CorruptedIndex => {
                        error!(
                            target: "backend",
                            "API error: store corrupted: {:?}",
                            e
                        );
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "store corrupted".to_string(),
                        )
                    }

                    AutosaveFailed(s) => {
                        error!(
                            target: "backend",
                            "API error: autosave failed: {}",
                            s
                        );
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "autosave failed".to_string(),
                        )
                    }

                    other => {
                        error!(
                            target: "backend",
                            "API error: unexpected kv error: {:?}",
                            other
                        );
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "internal server error".to_string(),
                        )
                    }
                }
            }
        };

        (status, Json(ErrorBody { error: msg })).into_response()
    }
}
