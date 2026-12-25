use dioxus::prelude::*;
use dioxus_i18n::tid;

use crate::app::commons::navigations::page::Page;

#[component]
pub(crate) fn Assistant() -> Element {
    rsx! {
        Page {
            title: tid!("nav-assistant"),
            garuda: None,
            currency: None,
            children: rsx! { {tid!("assistant-greeting")} }
        }
    }
}
