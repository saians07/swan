use dioxus::prelude::*;

use crate::app::server_status::ServerStatus;

#[component]
pub(crate) fn Index() -> Element {
    rsx! {
        Body {}
        ServerStatus {}
    }
}

#[component]
pub(crate) fn Body() -> Element {
    rsx! {
        div {
            "This is the body"
        }
    }
}
