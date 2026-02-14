use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::console;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::route::Route;

use crate::api::{JsonProducts, get_shopping_list};

use crate::components::item_table::ItemTable;

#[derive(Properties, PartialEq)]
pub struct ListProps {
    pub id: uuid::Uuid,
}

#[function_component(List)]
pub fn list(props: &ListProps) -> Html {
    let navigator = use_navigator().unwrap();

    let is_shared = use_state(|| false);

    let on_share = {
        let is_shared = is_shared.clone();
        Callback::from(move |_| {
            let is_shared = is_shared.clone();
            let window = web_sys::window().unwrap();
            let href = window.location().href().unwrap();

            let clipboard = window.navigator().clipboard();

            spawn_local(async move {
                let promise = clipboard.write_text(&href);
                is_shared.set(!*is_shared);
                let _ = JsFuture::from(promise).await;
            });
        })
    };

    let on_create_new = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            navigator.push(&Route::ListEditNew);
        })
    };

    let on_edit = {
        let navigator = navigator.clone();
        let id = props.id.clone();
        Callback::from(move |_| {
            navigator.push(&Route::ListEdit { id });
        })
    };

    let products = use_state(|| JsonProducts { products: vec![] });
    let load_error = use_state(|| false);
    {
        let products = products.clone();
        let load_error = load_error.clone();
        let id = props.id;

        use_effect_with((), move |_| {
            let products = products.clone();
            let id = id.clone();

            console::log_1(&format!("Fetching products for ID: {}", id).into());
            spawn_local(async move {
                match get_shopping_list(id).await {
                    Ok(fetched_products) => {
                        console::log_1(&"Products fetched successfully.".into());
                        products.set(fetched_products.clone());
                    }
                    Err(err) => {
                        load_error.set(true);
                        console::log_1(&format!("Error fetching products: {}", err).into());
                    }
                }
            })
        });
    }

    html! {
        <div class="container">
            <header class="flex flex-col gap-y-2">
                <h1 class="text-3xl font-bold">{"View List"}</h1>
                <small class="text-gray-600">
                    {"This is the shopping list page. You can edit the list or create a new one."}
                </small>
            </header>
            <div class="toolbar my-4">
                <div class="flex justify-between items-center gap-6">
                    <button class="button-lg button-col-primary" onclick={on_create_new}>{"Create List"}</button>
                    <button class="button-lg button-col-primary focus:button-col-neutral" onclick={on_share}>{
                            if *is_shared {
                                "Copied"
                            } else {
                                "Copy URL"
                            }
                        }</button>
                </div>
                <button class="button-lg button-col-primary" onclick={on_edit}>{"Edit List"}</button>
            </div>
            <div class="card">
                {
                    if *load_error {
                        html! {
                            <p class="text-red-500">
                                {"Failed to load products. Please try again later."}
                            </p>
                        }
                    } else {
                        html! { <ItemTable products={products.clone()} /> }
                    }
                }
            </div>
        </div>
    }
}
