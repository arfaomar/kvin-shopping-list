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
        <div style="padding: 2rem; font-family: sans-serif; display: flex; flex-direction: column;">
            <h2>{"Home"}</h2>

            <small style="color: #666;">
                {"This is the home page. Navigate using the router."}
            </small>
            <button onclick={on_create_new}>{"Create New List"}</button>
        </div>
    }
}