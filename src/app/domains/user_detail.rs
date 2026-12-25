use dioxus::prelude::*;
use dioxus_i18n::tid;

use crate::route::Route;

#[component]
pub(crate) fn UserDetail(id: i32) -> Element {
    rsx! {
        div {
            id: "user_detail",
            h1 { {tid!("user-detail-title", id: id)} }

            Link {
                to: Route::UserDetail { id: id - 1 },
                class: "text-water",
                {tid!("user-previous")}
            }
            span { " <---------> " }
            Link {
                to: Route::UserDetail { id: id + 1 },
                class: "text-water",
                {tid!("user-next")}
            }
        }
    }
}
