use dioxus::prelude::*;
use dioxus_i18n::tid;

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
            {tid!("index-body")}
        }
    }
}
