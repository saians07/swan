use dioxus::prelude::*;

use crate::app::commons::navigations::page::Page;

#[component]
pub(crate) fn Assistant() -> Element {
    rsx! {
        Page {
            title: "Assistant",
            garuda: None,
            currency: None,
            children: rsx! {"Hello, I am AI"}
        }
    }
}
