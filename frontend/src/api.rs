use crate::error::ApiError;
use gloo_net::http::{Method, Request, Response};
use serde::{Deserialize, Serialize};
use serde_json::to_string;

#[derive(Deserialize, Serialize, Clone, PartialEq, Debug)]
pub struct JsonProducts {
    pub(crate) products: Vec<JsonEntry>,
}

#[derive(Deserialize, Serialize, Clone, PartialEq, Debug)]
pub struct JsonEntry {
    pub name: String,
    pub amount: u32,
    pub description: Option<String>,
    pub image_url: Option<String>,
}

pub async fn get_shopping_list(id: uuid::Uuid) -> Result<JsonProducts, String> {
    let response: Response = Request::get(&format!("/api/kv/{}", id))
        .send()
        .await
        .map_err(|e| format!("Request error: {:?}", e))?;

    if response.status() != 200 {
        return Err(format!(
            "Failed to fetch products: HTTP {}",
            response.status()
        ));
    }

    let products: JsonProducts = response
        .json()
        .await
        .map_err(|e| format!("Deserialization error: {:?}", e))?;

    Ok(products)
}

pub async fn create_shopping_list(products: &JsonProducts) -> Result<uuid::Uuid, String> {
    let json_body = to_string(products).map_err(|e| format!("Serialization error: {:?}", e))?;

    let response = Request::post("/api/kv")
        .header("Content-Type", "application/json")
        .body(json_body)
        .map_err(|e| format!("Body error: {:?}", e))?
        .send()
        .await
        .map_err(|e| format!("Request error: {:?}", e))?;

    if response.status() != 201 {
        return Err(format!(
            "Failed to create shopping list: HTTP {}",
            response.status()
        ));
    }

    let id_str: String = response
        .text()
        .await
        .map_err(|e| format!("Deserialization error: {:?}", e))?;

    let id = uuid::Uuid::parse_str(&id_str).map_err(|e| format!("UUID parse error: {:?}", e))?;

    Ok(id)
}

pub async fn update_shopping_list(id: uuid::Uuid, products: &JsonProducts) -> Result<(), String> {
    let json_body = to_string(products).map_err(|e| format!("Serialization error: {:?}", e))?;

    let response = Request::put(&format!("/api/kv/{}", id))
        .method(Method::PUT)
        .header("Content-Type", "application/json")
        .body(json_body)
        .map_err(|e| format!("Body error: {:?}", e))?
        .send()
        .await
        .map_err(|e| format!("Request error: {:?}", e))?;

    if response.status() != 200 {
        return Err(format!(
            "Failed to update shopping list: HTTP {}",
            response.status()
        ));
    }

    Ok(())
}

pub async fn delete_shopping_list(id: uuid::Uuid) -> Result<(), String> {
    let response = Request::delete(&format!("/api/kv/{}", id))
        .send()
        .await
        .map_err(|e| format!("Request error: {:?}", e))?;

    if response.status() != 200 {
        return Err(format!(
            "Failed to delete shopping list: HTTP {}",
            response.status()
        ));
    }

    Ok(())
}

#[derive(Deserialize)]
pub struct ImageResponse {
    url: Option<String>,
}

pub async fn get_image_url_for_item(item_name: &str) -> Result<Option<String>, ApiError> {
    let q = urlencoding::encode(item_name);

    let response: Response = Request::get(&format!("/api/image?query={}", q))
        .send()
        .await?;

    if response.status() != 200 {
        return Err(ApiError::Http(response.status()));
    }

    let body: ImageResponse = response
        .json()
        .await
        .map_err(|e| ApiError::Deserialization(e.to_string()))?;

    Ok(body.url)
}
