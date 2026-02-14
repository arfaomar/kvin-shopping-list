use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::route::Route;

use crate::api::{JsonEntry, JsonProducts, get_shopping_list};

use crate::components::item_form::ItemForm;
use crate::components::item_table::ItemTable;

#[derive(Properties, PartialEq)]
pub struct ListEditProps {
    pub id: Option<uuid::Uuid>,
}

#[component(ListEdit)]
pub fn list_edit(props: &ListEditProps) -> Html {
    let navigator = use_navigator().unwrap();

    let products = use_state(|| JsonProducts { products: vec![] });
    {
        let products = products.clone();
        use_effect_with(props.id, move |list_id| {
            if let Some(id) = *list_id {
                spawn_local(async move {
                    match get_shopping_list(id).await {
                        Ok(fetched_products) => {
                            web_sys::console::log_1(&"Products fetched successfully.".into());
                            products.set(fetched_products.clone());
                        }
                        Err(err) => {
                            web_sys::console::log_1(
                                &format!("Error fetching products: {}", err).into(),
                            );
                        }
                    }
                });
            }
        });
    }

    let on_save = {
        let navigator = navigator.clone();
        let products = products.clone();
        let id = props.id.clone();
        Callback::from(move |_| {
            let navigator = navigator.clone();
            let products = products.clone();

            spawn_local(async move {
                if let Some(id) = id {
                    // Update existing list
                    match crate::api::update_shopping_list(id, &products).await {
                        Ok(_) => {
                            web_sys::console::log_1(&"List updated successfully.".into());
                            navigator.push(&Route::List { id });
                        }
                        Err(err) => {
                            web_sys::console::log_1(
                                &format!("Error updating list: {}", err).into(),
                            );
                        }
                    }
                } else {
                    // Create new list
                    match crate::api::create_shopping_list(&products).await {
                        Ok(new_id) => {
                            web_sys::console::log_1(&"List created successfully.".into());
                            navigator.push(&Route::List { id: new_id });
                        }
                        Err(err) => {
                            web_sys::console::log_1(
                                &format!("Error creating list: {}", err).into(),
                            );
                        }
                    }
                }
            })
        })
    };

    let on_cancel = {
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

    let on_delete = {
        let navigator = navigator.clone();
        let id = props.id.clone();
        Callback::from(move |_| {
            let navigator = navigator.clone();
            if let Some(id) = id {
                spawn_local(async move {
                    match crate::api::delete_shopping_list(id).await {
                        Ok(_) => {
                            web_sys::console::log_1(&"List deleted successfully.".into());
                            navigator.push(&Route::Index);
                        }
                        Err(err) => {
                            web_sys::console::log_1(
                                &format!("Error deleting list: {}", err).into(),
                            );
                        }
                    }
                });
            }
        })
    };

    let current_edited_entry = use_state(|| None::<(usize, JsonEntry)>);

    let on_table_edit = {
        let products = products.clone();
        let current_edited_entry = current_edited_entry.clone();
        Callback::from(move |index| {
            let entry = products
                .products
                .get(index)
                .cloned()
                .unwrap_or_else(|| JsonEntry {
                    name: "".to_string(),
                    amount: 0,
                    description: None,
                    image_url: None,
                });
            current_edited_entry.set(Some((index, entry)));
        })
    };

    let on_table_delete = {
        let products = products.clone();
        Callback::from(move |index| {
            products.set(JsonProducts {
                products: products
                    .products
                    .iter()
                    .enumerate()
                    .filter_map(|(i, entry)| {
                        if i == index {
                            None
                        } else {
                            Some(entry.clone())
                        }
                    })
                    .collect(),
            });
        })
    };

    let on_form_submit = {
        let products = products.clone();
        let current_edited_entry = current_edited_entry.clone();
        Callback::from(move |(index, entry): (Option<usize>, JsonEntry)| {
            products.set(JsonProducts {
                products: if let Some(idx) = index {
                    products
                        .products
                        .iter()
                        .enumerate()
                        .map(|(i, e)| if i == idx { entry.clone() } else { e.clone() })
                        .collect()
                } else {
                    let mut new_products = products.products.clone();
                    new_products.push(entry.clone());
                    new_products
                },
            });
            current_edited_entry.set(None);
        })
    };

    html!(
        <div class="container">
            <header class="flex flex-col gap-y-2">
                <h1 class="text-3xl font-bold">{"Edit List"}</h1>
                <small class="text-gray-600">
                    {"This is the shopping list edit page. \
                    You can add, edit, or remove entries from the list."}
                </small>
            </header>
            <div class="toolbar my-4">
                <div class="flex justify-between items-center gap-6">
                    <button class="button-lg button-col-primary" onclick={on_save}>
                        {"Save"}
                    </button>
                    <button class="button-lg button-col-neutral" onclick={on_cancel}>
                        {"Cancel"}
                    </button>
                </div>
                {
                    if props.id.is_some() {
                        html! {
                            <button class="button-lg button-col-warning" onclick={on_delete}>
                                {"Delete"}
                            </button>
                        }
                    } else {
                        html! {}
                    }
                }
            </div>
            <div class="grid grid-cols-10 gap-4">
                <div class="card col-span-7">
                    <ItemTable
                        on_edit={on_table_edit}
                        on_delete={on_table_delete}
                        products={products.clone()}
                    />
                </div>
                <div class="card col-span-3">
                    <ItemForm on_submit={on_form_submit} entry={(*current_edited_entry).clone()}/>
                </div>
            </div>
        </div>
    )
}
