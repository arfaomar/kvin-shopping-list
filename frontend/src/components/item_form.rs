use web_sys::{FormData, HtmlFormElement};
use yew::prelude::*;

use crate::api::JsonEntry;

#[derive(Properties, PartialEq)]
pub struct ItemFormProps {
    pub on_submit: Callback<(Option<usize>, JsonEntry)>,
    pub entry: Option<(usize, JsonEntry)>,
}

#[component(ItemForm)]
pub fn item_form(props: &ItemFormProps) -> Html {
    let on_submit = {
        let callback = props.on_submit.clone();
        let index = props.entry.as_ref().map(|(idx, _)| *idx);

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let form: HtmlFormElement = e.target_dyn_into().unwrap();
            let form_data = FormData::new_with_form(&form).unwrap();

            let entry = JsonEntry {
                name: form_data.get("name").as_string().unwrap_or_default(),
                amount: form_data
                    .get("amount")
                    .as_string()
                    .unwrap_or_default()
                    .parse()
                    .unwrap_or(1),
                description: form_data.get("description").as_string(),
                image_url: form_data.get("image_url").as_string(),
            };
            callback.emit((index, entry));
        })
    };

    let new_entry = JsonEntry {
        name: "".to_string(),
        amount: 1,
        description: None,
        image_url: None,
    };

    let (entry, text_title, text_button) = match &props.entry {
        Some(entry) => (entry.clone().1, "Edit entry", "Save"),
        None => (new_entry, "New entry", "Add"),
    };

    html!(
        <>
            <h3 class="text-xl font-semibold mb-3">{text_title}</h3>
            <form class="item-form" onsubmit={on_submit}>
                <label for="name">{"Name:"}</label>
                <input type="text" id="name" name="name" required=true value={entry.name.clone()} />
                <label for="amount">{"Amount:"}</label>
                <input type="number" id="amount" name="amount" min="1" value={entry.amount.to_string()} />
                <label for="description">{"Description:"}</label>
                <input type="text" id="description" name="description" value={entry.description.clone().unwrap_or_default()} />
                <label for="image_url">{"Image URL:"}</label>
                <input type="text" id="image_url" name="image_url" value={entry.image_url.clone().unwrap_or_default()} />
                <button class="button-lg button-col-primary" type="submit">{text_button}</button>
            </form>
        </>
    )
}
