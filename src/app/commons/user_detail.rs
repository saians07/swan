use dioxus::prelude::*;

use crate::route::Route;

#[component]
pub(crate) fn UserDetail(id: i32) -> Element {
    rsx! {
        div {
            id: "user_detail",
            h1 {"This is the detail of user: #{id}"},

            Link {
                to: Route::UserDetail { id: id - 1 },
                class: "text-water",
                "Previous User"
            }
            span { " <---------> " }
            Link {
                to: Route::UserDetail { id: id + 1 },
                class: "text-water",
                "Next User"
            }
        }
    }
}
