use yew_router::prelude::*;

#[derive(Routable, PartialEq, Clone, Debug)]
pub enum Route {
    #[at("/")]
    Index,

    #[at("/list/:id")]
    List { id: uuid::Uuid },

    #[at("/list/edit")]
    ListEditNew,
    
    #[at("/list/edit/:id")]
    ListEdit { id: uuid::Uuid },

    #[not_found]
    #[at("/404")]
    NotFound,
}