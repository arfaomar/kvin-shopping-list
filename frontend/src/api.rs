use gloo_net::http::{Method, Request, Response};
use serde::{Deserialize, Serialize};
use serde_json::to_string;
use web_sys::console;

#[derive(Deserialize, Serialize, Clone)]
pub struct JsonProducts {
    pub(crate) products: Vec<JsonEntry>,
}

#[derive(Deserialize, Serialize, Clone, PartialEq)]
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

    // TODO: Should check for 201 (has to be fixed in backend first)
    // if response.status() != 201 {
    //     return Err(format!("Failed to create shopping list: HTTP {}", response.status()));
    // }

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

// TODO REMOVE DEBUG LOGS
pub async fn get_image_url_for_item(item_name: &str) -> Result<Option<String>, String> {
    let q = urlencoding::encode(item_name);

    console::log_1(&format!("Fetching image for query: {}", q).into());
    let response: Response = Request::get(&format!("/api/image?query={}", q))
        .send()
        .await
        .map_err(|e| format!("Request error: {:?}", e))?;
    console::log_1(&format!("After response for query: {}", q).into());

    if response.status() != 200 {
        return Err(format!("Failed to fetch image: HTTP {}", response.status()));
    }
    console::log_1(&format!("After Status - Before json parse for query: {}", q).into());

    let body: ImageResponse = response
        .json()
        .await
        .map_err(|e| format!("Deserialization error: {:?}", e))?;
    console::log_1(&format!("After JSON parse for query: {}", q).into());

    Ok(body.url)
}
