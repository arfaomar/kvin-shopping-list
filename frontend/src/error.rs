use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Request error: {0}")]
    Request(#[from] gloo_net::Error),

    #[error("HTTP error: {0}")]
    Http(u16),

    #[error("Deserialization error: {0}")]
    Deserialization(String),
}
