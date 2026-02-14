use yew::prelude::*;

use crate::api::JsonProducts;

use crate::components::item_image::ItemImage;

#[derive(Properties, PartialEq)]
pub struct ItemTableProps {
    #[prop_or_default]
    pub on_edit: Option<Callback<usize>>,
    #[prop_or_default]
    pub on_delete: Option<Callback<usize>>,
    #[prop_or_default]
    pub products: Option<UseStateHandle<JsonProducts>>,
}

#[component(ItemTable)]
pub fn item_table(props: &ItemTableProps) -> Html {
    let on_edit = props
        .on_edit
        .clone()
        .unwrap_or_else(|| Callback::from(|_| {}));
    let on_delete = props
        .on_delete
        .clone()
        .unwrap_or_else(|| Callback::from(|_| {}));

    if let Some(products) = &props.products
        && !products.products.is_empty()
    {
        html! {
            <table class="w-full gap-2">
                <thead>
                    <tr>
                        <th class="w-24"></th>
                        <th class="text-left">{"Item"}</th>
                        <th class="text-left">{"Quantity"}</th>
                        <th class="w-28"></th>
                    </tr>
                </thead>
                <tbody>
                    {
                        products.products.iter().enumerate().map(|(index, entry)| {
                            html!(
                                <tr key={index.clone()} class="w-full hover:bg-gray-200 rounded border-rounded-xl">
                                    <td>
                                        <ItemImage entry={entry.clone()}/>
                                    </td>
                                    <td class="flex flex-col gap-y-2">
                                        <div class="align-center">
                                            <p class="font-semibold">{ &entry.name }</p>
                                            <p class="text-xs text-gray-600">
                                                {
                                                    if let Some(description) = &entry.description {
                                                        html! { description }
                                                    } else {
                                                        html! { "No description" }
                                                    }
                                                }
                                            </p>
                                        </div>
                                    </td>
                                    <td class="items-center align-center">{entry.amount}</td>
                                    <td class="items-center align-center">
                                        {
                                            if props.on_edit.is_some() && props.on_delete.is_some() {
                                                html! {
                                                    <div class="flex items-center justify-center gap-2">
                                                    <button
                                                        class="rounded-lg button-sm button-col-primary p-2"
                                                        onclick={on_edit.reform(move |_| index)}
                                                    >
                                                        <img
                                                            src="/assets/icons/edit.svg"
                                                            alt="Edit"
                                                            class="w-4 h-4 invert"
                                                        />
                                                    </button>
                                                    <button
                                                        class="rounded-lg button-sm button-col-warning p-2"
                                                        onclick={on_delete.reform(move |_| index)}
                                                    >
                                                        <img
                                                            src="/assets/icons/delete.svg"
                                                            alt="Delete"
                                                            class="w-4 h-4 invert"
                                                        />
                                                    </button>
                                                </div>
                                                }
                                            } else {
                                                html! {}
                                            }
                                        }
                                    </td>
                                </tr>
                            )
                        }).collect::<Html>()
                    }
                </tbody>
            </table>
        }
    } else {
        html! {
            <h1 class="text-2xl font-semibold text-gray-600 text-center items-center align-center">
                {"No items to display."}
            </h1>
        }
    }
}
