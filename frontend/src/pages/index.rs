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
        <div class="container">
            <div class="flex flex-col gap-2 mb-6">
                <h1 class="text-3xl font-bold">{"KVIN x Shopping List"}</h1>
                <small class="text-gray-600">
                    {"This is the home page. Navigate using the router."}
                </small>
            </div>
            <div class="card justify-center items-center p-12 flex flex-col gap-6">
                <button class="button-xl button-col-primary" onclick={on_create_new}>{"Create New List"}</button>
            </div>
        </div>
    }
}