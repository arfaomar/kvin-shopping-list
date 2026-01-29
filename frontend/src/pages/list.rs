use wasm_bindgen_futures::spawn_local;
use web_sys::console;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::api::{JsonProducts, get_shopping_list};
use crate::components::item_row::{ItemRow, ItemRowProps};
use crate::route::Route;

#[derive(Properties, PartialEq)]
pub struct ListProps {
    pub id: uuid::Uuid,
}

#[function_component(List)]
pub fn list(props: &ListProps) -> Html {
    let navigator = use_navigator().unwrap();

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

    let products = use_state(|| None::<JsonProducts>);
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
                        products.set(Some(fetched_products));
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
                <button class="button-lg button-col-primary" onclick={on_create_new}>{"Create List"}</button>
                <button class="button-lg button-col-primary" onclick={on_edit}>{"Edit List"}</button>
            </div>
            <div class="card">
                <table class="w-full">
                    <thead>
                        <tr>
                            <th class="w-32"></th>
                            <th class="text-left">{"Item"}</th>
                            <th class="text-left">{"Quantity"}</th>
                        </tr>
                    </thead>
                    <tbody>
                    {
                        if let Some(products) = &*products {
                            products.products.iter().cloned().map(|entry| {
                                html! { <ItemRow entry={entry}> <></> </ItemRow> }
                            }).collect::<Html>()
                        } else {
                            if *load_error {
                                html! { <p style="color: red;">{"Error loading products."}</p> }
                            } else {
                                html! { <p>{"Loading products..."}</p> }
                            }
                        }
                    }
                    </tbody>
                </table>
            </div>
        </div>
    }
}
