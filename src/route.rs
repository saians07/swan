use dioxus::prelude::*;

use crate::app::{
    commons::{index::Index, navigations::navbar::Navbar},
    domains::{assistant::Assistant, portfolio::Portfolio, user_detail::UserDetail},
};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]

    #[route("/")]
    Index {},

    #[route("/user/:id")]
    UserDetail { id: i32 },

    #[route("/portfolio")]
    Portfolio {},

    #[route("/assistant")]
    Assistant {}
}
