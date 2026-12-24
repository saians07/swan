use dioxus::prelude::*;

use crate::route::Route;

#[component]
pub(crate) fn Navbar() -> Element {
    rsx! {
        div {
            id: "nav_side_bar",
            Link {
                to: Route::Index {  },
                "Home"
            }
            Link {
                to: Route::UserDetail { id: 1 },
                "User Information"
            }
        }

        Outlet::<Route> {}
    }
}
