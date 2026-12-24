use dioxus::prelude::*;

use crate::app::{index::Index, user_detail::UserDetail};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    // #[layout()]
    #[route("/")]
    Index {},

    #[route("/user/:id")]
    UserDetail { id: i32 }
}

// #[derive(Debug, Clone, Routable, PartialEq)]
// #[rustfmt::skip]
// enum Route {
//     #[layout(Navbar)]
//     #[route("/")]
//     Home {},
//     #[route("/blog/:id")]
//     Blog { id: i32 },
// }
