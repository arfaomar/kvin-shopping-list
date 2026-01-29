use serde::Deserialize;
use tracing::debug;

#[derive(Deserialize)]
struct PexelsResponse {
    photos: Vec<PexelsPhoto>,
}

#[derive(Deserialize)]
struct PexelsPhoto {
    src: PexelsSrc,
}

#[derive(Deserialize)]
struct PexelsSrc {
    tiny: String,
}

pub async fn fetch_tiny_image(
    client: &reqwest::Client,
    api_key: &str,
    query: String,
) -> Result<Option<String>, String> {
    let resp = client
        .get("https://api.pexels.com/v1/search")
        .query(&[("query", query), ("per_page", "1".parse().unwrap())])
        .header("Authorization", api_key)
        .send()
        .await
        .map_err(|e| format!("Request error: {e}"))?;

    if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err("Pexels API key invalid".to_string());
    }
    if !resp.status().is_success() {
        return Err(format!("Pexels HTTP error {}", resp.status()));
    }

    let body: PexelsResponse = resp
        .json()
        .await
        .map_err(|e| format!("Pexels JSON parse error: {e}"))?;

    Ok(body.photos.into_iter().next().map(|p| p.src.tiny))
}
