use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::api::{JsonEntry, get_image_url_for_item};

#[derive(Properties, PartialEq)]
pub struct ItemImageProps {
    pub entry: JsonEntry,
}

#[function_component(ItemImage)]
pub fn item_image(props: &ItemImageProps) -> Html {
    let entry = &props.entry;
    let fetched_url = use_state(|| None::<String>);

    {
        let fetched_url = fetched_url.clone();
        let name = entry.name.clone();
        let has_provided_image = entry.image_url.is_some();

        web_sys::console::log_1(
            &format!(
                "Fetching fetched image (ItemImage): {:?}",
                fetched_url.clone()
            )
                .into(),
        );

        use_effect_with((name.clone(), !has_provided_image), {
            let fetched_url = fetched_url.clone();
            move |deps: &(String, bool)| {
                let (name, has_provided_image) = deps;

                if *has_provided_image {
                    return;
                }

                let fetched_url = fetched_url.clone();
                let name = name.clone();

                spawn_local(async move {
                    match get_image_url_for_item(&name).await {
                        Ok(Some(url)) => fetched_url.set(Some(url)),
                        Ok(None) => (),
                        Err(e) => web_sys::console::error_1(&format!("{}", e).into()),
                    }
                });
            }
        });
    }

    let image_url = entry
        .image_url
        .clone()
        .filter(|url| !url.is_empty())
        .or_else(|| (*fetched_url).clone());

    html!(
        if let Some(url) = image_url {
            <img class="w-20 h-16 object-cover rounded-sm" src={url} alt={entry.name.clone()} />
        } else {
            <div class="w-20 h-16 bg-gray-300 flex items-center justify-center rounded-sm">
                <span class="text-gray-600 text-xs">{"No image"}</span>
            </div>
        }
    )
}