use yew::prelude::*;
use yew_router::prelude::*;

use crate::route::Route;

#[function_component(Index)]
pub fn index() -> Html {
    let navigator = use_navigator().unwrap();

    let on_create_new = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            navigator.push(&Route::ListEditNew);
        })
    };

    html! {
        <div class="container flex flex-col gap-y-6">
            <header class="flex flex-col gap-y-2">
                    <h1 class="text-3xl font-bold">{"Kvin x Shopping List"}</h1>
                    <small class="text-gray-600">
                        {"This is a shopping list web app that uses our Kvin KV Store for storage."}
                    </small>
            </header>
            <main>

                <div class="card justify-center items-center p-12 flex">
                    <button class="button-xl button-col-primary" onclick={on_create_new}>{"Create New List"}</button>
                </div>
            </main>
        </div>
    }
}
