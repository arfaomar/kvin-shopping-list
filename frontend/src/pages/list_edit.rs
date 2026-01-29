use wasm_bindgen_futures::spawn_local;
use web_sys::{FormData, HtmlFormElement, console};
use yew::prelude::*;
use yew_router::prelude::*;

use crate::api::{
    JsonEntry, JsonProducts, create_shopping_list, delete_shopping_list, update_shopping_list,
};
use crate::components::item_row::ItemRow;
use crate::route::Route;

#[derive(Properties, PartialEq)]
pub struct ListEditProps {
    // optional
    pub id: Option<uuid::Uuid>,
}

#[function_component(ListEdit)]
pub fn list_edit(props: &ListEditProps) -> Html {
    let navigator = use_navigator().unwrap();

    let editable_products = use_state(|| JsonProducts { products: vec![] });

    // If props are set up correctly, fetch the shopping list from the backend
    {
        let editable_products = editable_products.clone();
        use_effect_with(props.id, move |list_id| {
            if let Some(id) = *list_id {
                let editable_products = editable_products.clone();
                console::log_1(&format!("Fetching products for ID: {}", id).into());
                spawn_local(async move {
                    match crate::api::get_shopping_list(id).await {
                        Ok(fetched_products) => {
                            console::log_1(&"Products fetched successfully.".into());
                            editable_products.set(fetched_products);
                        }
                        Err(err) => {
                            console::log_1(&format!("Error fetching products: {}", err).into());
                        }
                    }
                });
            }
        });
    }

    let on_add = {
        let editable_products = editable_products.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let form: HtmlFormElement = e.target_dyn_into().unwrap();
            let form_data = FormData::new_with_form(&form).unwrap();

            let name = form_data.get("name").as_string().unwrap_or_default();
            let amount_str = form_data.get("amount").as_string().unwrap_or_default();
            let amount: u32 = amount_str.parse().unwrap_or(1);
            let description = form_data.get("description").as_string();
            let image_url = form_data.get("image_url").as_string();

            let new_entry = JsonEntry {
                name,
                amount,
                description,
                image_url,
            };

            let mut current_products = (*editable_products).clone();
            current_products.products.push(new_entry);
            editable_products.set(Some(current_products).unwrap());
        })
    };

    let edit_mode = use_state(|| false);
    let current_edited_index = use_state(|| None::<usize>);

    let on_list_save = {
        let editable_products = editable_products.clone();
        let navigator = navigator.clone();
        let id = props.id.clone();
        Callback::from(move |_| {
            let products_clone = (*editable_products).clone();
            let navigator = navigator.clone();
            let id = id.clone();
            // If props.id is Some, we would update the existing list (not implemented yet)
            // If props.id is None, we create a new list
            spawn_local(async move {
                if id.is_none() {
                    match create_shopping_list(&products_clone).await {
                        Ok(new_id) => {
                            console::log_1(
                                &format!("Created new shopping list with ID: {}", new_id).into(),
                            );
                            navigator.push(&Route::List { id: new_id });
                        }
                        Err(err) => {
                            console::log_1(
                                &format!("Error creating shopping list: {}", err).into(),
                            );
                        }
                    }
                } else {
                    let list_id = id.unwrap();
                    match update_shopping_list(list_id, &products_clone).await {
                        Ok(_) => {
                            console::log_1(
                                &format!("Updated shopping list with ID: {}", list_id).into(),
                            );
                            navigator.push(&Route::List { id: list_id });
                        }
                        Err(err) => {
                            console::log_1(
                                &format!("Error updating shopping list: {}", err).into(),
                            );
                        }
                    }
                }
            });
        })
    };

    let on_list_cancel = {
        let navigator = navigator.clone();
        let id = props.id.clone();
        // If props.id is Some, navigate to that list, else navigate to index
        Callback::from(move |_| {
            if let Some(id) = id {
                navigator.push(&Route::List { id });
            } else {
                navigator.back();
            }
        })
    };

    let on_list_delete = {
        let navigator = navigator.clone();
        let id = props.id.clone();
        Callback::from(move |_| {
            if let Some(id) = id {
                let navigator = navigator.clone();
                spawn_local(async move {
                    match delete_shopping_list(id).await {
                        Ok(_) => {
                            console::log_1(
                                &format!("Deleted shopping list with ID: {}", id).into(),
                            );
                            navigator.push(&Route::Index);
                        }
                        Err(err) => {
                            console::log_1(
                                &format!("Error deleting shopping list: {}", err).into(),
                            );
                        }
                    }
                });
            }
        })
    };

    html! {
        <div class="container">
            <header class="flex flex-col gap-2 mb-6">
                <h1 class="text-3xl font-bold">{"Edit List"}</h1>
                <small class="text-gray-600">
                    {"This is the shopping list edit page. You can add, edit, or remove entries from the list."}
                </small>
            </header>
            <div class="toolbar my-4">
                <div class="flex justify-between items-center gap-6">
                    <button class="button-lg button-col-primary" onclick={on_list_save}>{"Save"}</button>
                    <button class="button-lg button-col-neutral" onclick={on_list_cancel}>{"Cancel"}</button>
                </div>
                {
                    if props.id.is_some() {
                        html! { <button class="button-lg button-col-warning" onclick={on_list_delete}>{"Delete"}</button> }
                    } else {
                        html! {}
                    }
                }
            </div>
            <div class="grid grid-cols-10 gap-4">
                <div class="card col-span-7">
                    <table class="w-full gap-2">
                        <thead>
                            <tr>
                                <th class="w-32"></th>
                                <th class="text-left">{"Item"}</th>
                                <th class="text-left">{"Quantity"}</th>
                                <th class="w-28"></th>
                            </tr>
                        </thead>
                        <tbody>
                            {
                                if editable_products.products.len() < 1 {
                                    html! { <li>{"No entries yet."}</li> }
                                } else {
                                    editable_products.products.iter().enumerate().map(|(i, entry)| {
                                        let idx = i;
                                        let on_delete = {
                                            let editable_products = editable_products.clone();
                                            Callback::from(move |_| {
                                                let mut current_products = (*editable_products).clone();
                                                if idx < current_products.products.len() {
                                                    current_products.products.remove(idx);
                                                    editable_products.set(current_products);
                                                }
                                            })
                                        };
                                        let on_edit = {
                                            let edit_mode = edit_mode.clone();
                                            let current_edited_index = current_edited_index.clone();
                                            Callback::from(move |_| {
                                                edit_mode.set(!*edit_mode);
                                                current_edited_index.set(Some(idx));
                                            })
                                        };


                                        html! {
                                            <ItemRow entry={entry.clone()}>
                                                <div class="flex justify-between gap-2">
                                                    <button class="button-sm button-col-primary w-1/2" onclick={on_edit}>{"✏️"}</button>
                                                    <button class="button-sm button-col-warning w-1/2" onclick={on_delete}>{"🗑️"}</button>
                                                </div>
                                            </ItemRow>
                                        }
                                    }).collect::<Html>()
                                }
                            }
                        </tbody>
                    </table>
                </div>
                <div class="card col-span-3">
                    {
                        if *edit_mode {
                            let edit_index = current_edited_index.clone();
                            if let Some(edit_index) = *edit_index {
                                if let Some(entry) = editable_products.products.get(edit_index) {
                                    let on_save = {
                                        let editable_products = editable_products.clone();
                                        let edit_mode = edit_mode.clone();
                                        let current_edited_index = current_edited_index.clone();
                                        Callback::from(move |e: SubmitEvent| {
                                            e.prevent_default();
                                            let form: HtmlFormElement = e.target_dyn_into().unwrap();
                                            let form_data = FormData::new_with_form(&form).unwrap();

                                            let name = form_data.get("name").as_string().unwrap_or_default();
                                            let amount_str = form_data.get("amount").as_string().unwrap_or_default();
                                            let amount: u32 = amount_str.parse().unwrap_or(0);
                                            let description = form_data.get("description").as_string();
                                            let image_url = form_data.get("image_url").as_string();

                                            let updated_entry = JsonEntry {
                                                name,
                                                amount,
                                                description,
                                                image_url,
                                            };

                                            let mut current_products = (*editable_products).clone();
                                            if let Some(idx) = *current_edited_index {
                                                if idx < current_products.products.len() {
                                                    current_products.products[idx] = updated_entry;
                                                    editable_products.set(current_products);
                                                }
                                            }
                                            edit_mode.set(false);
                                            current_edited_index.set(None);
                                        })
                                    };

                                    html! {
                                        <>
                                            <h3 class="text-xl font-semibold mb-3">{"Edit entry"}</h3>
                                            <form class="w-full grid grid-cols-2 gap-x-3 gap-y-2" onsubmit={on_save}>
                                                <label for="name">{"Name:"}</label>
                                                <input class="border-1 border-gray-300 rounded-sm" type="text" id="name" name="name" value={entry.name.clone()} />
                                                <label for="amount">{"Amount:"}</label>
                                                <input class="border-1 border-gray-300 rounded-sm [appearance:textfield] [&::-webkit-outer-spin-button]:appearance-none [&::-webkit-inner-spin-button]:appearance-none" type="number" id="amount" name="amount" value={entry.amount.to_string()} />
                                                <label for="description">{"Description:"}</label>
                                                <input class="border-1 border-gray-300 rounded-sm" type="text" id="description" name="description" value={entry.description.clone().unwrap_or_default()} />
                                                <label for="image_url">{"Image URL:"}</label>
                                                <input class="border-1 border-gray-300 rounded-sm" type="text" id="image_url" name="image_url" value={entry.image_url.clone().unwrap_or_default()} />
                                                <button class="button-sm button-col-primary" type="submit">{"Save Entry"}</button>
                                            </form>
                                        </>
                                    }
                                } else {
                                    html! {"No entry found for editing."}
                                }
                            } else {
                                html! {"No entry selected for editing."}
                            }
                        } else {
                            html! {
                                <>
                                    <h3 class="text-xl font-semibold mb-3">{"New entry"}</h3>
                                    <form class="w-full grid grid-cols-2 gap-x-3 gap-y-2" onsubmit={on_add}>
                                        <label for="name">{"Name:"}</label>
                                        <input class="border-1 border-gray-300 rounded-sm" type="text" id="name" name="name" />
                                        <label for="amount">{"Amount:"}</label>
                                        <input class="border-1 border-gray-300 rounded-sm" type="number" id="amount" name="amount" />
                                        <label for="description">{"Description:"}</label>
                                        <input class="border-1 border-gray-300 rounded-sm" type="text" id="description" name="description" />
                                        <label for="image_url">{"Image URL:"}</label>
                                        <input class="border-1 border-gray-300 rounded-sm" type="text" id="image_url" name="image_url" />
                                        <button class="button-sm button-col-primary" type="submit">{"Add Entry"}</button>
                                    </form>
                                </>
                            }
                        }
                    }
                </div>
            </div>
        </div>
    }
}
