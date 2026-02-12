use wasm_bindgen_futures::spawn_local;
use web_sys::console;
use yew::prelude::*;

use crate::api::{JsonEntry, get_image_url_for_item};

#[derive(Properties, PartialEq)]
pub struct ItemRowProps {
    pub children: Children,
    pub entry: JsonEntry,
}

#[function_component(ItemRow)]
pub fn item_row(props: &ItemRowProps) -> Html {
    let entry = &props.entry;
    let fetched_url = use_state(|| None::<String>);

    {
        let fetched_url = fetched_url.clone();
        let name = entry.name.clone();
        let has_provided_image = entry.image_url.is_some();

        console::log_1(
            &format!(
                "Fetching fetched image (ItemRow): {:?}",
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
                        Err(e) => console::error_1(&format!("{}", e).into()),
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

    console::log_1(&format!("Rendering ItemRow with image URL: {:?}", image_url).into());

    html! {
        <tr class="w-full hover:bg-gray-200 rounded border-rounded-xl">
            <td>
                {
                    if let Some(url) = image_url {
                        html! { <img class="h-16 object-cover" src={url} alt={entry.name.clone()} /> }
                    } else {
                        html! {}
                    }
                }
            </td>
            <td class="flex flex-col gap-y-2">
                <div class="align-center">
                    <p class="font-semibold">{ &entry.name }</p>
                    {
                        if let Some(description) = &entry.description {
                            html! {<p class="text-xs text-gray-600">{ description }</p> }
                        } else {
                            html! {}
                        }
                    }
                </div>
            </td>
            <td class="items-center align-center">{ entry.amount }</td>
            <td class="items-center align-center">
                {props.children.clone()}
            </td>
        </tr>
    }
}
