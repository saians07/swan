use dioxus::prelude::*;

use crate::app::{
    commons::{index::Index, navbar::Navbar},
    domains::user_detail::UserDetail,
};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]

    #[route("/")]
    Index {},

    #[route("/user/:id")]
    UserDetail { id: i32 }
}
