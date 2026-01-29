mod pages;
mod route;
mod api;

use yew::prelude::*;
use yew_router::{BrowserRouter, Switch};
use route::Route;
use pages::{index::Index, list::List, list_edit::ListEdit};

fn switch(route: Route) -> Html {
    match route {
        Route::Index => html! { <Index /> },
        Route::List { id } => html! { <List id={id} /> },
        Route::ListEditNew => html! { <ListEdit id={None} /> },
        Route::ListEdit { id } => html! { <ListEdit id={id} /> },
        Route::NotFound => html! { <h1>{"404"}</h1> },
    }
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={switch} />
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}