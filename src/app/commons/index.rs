use dioxus::prelude::*;

use super::server_status::ServerStatus;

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
