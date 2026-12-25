use dioxus::prelude::*;

use crate::{
    app::commons::navigations::page::Page,
    utils::enums::{Currency, GarudaStatus},
};

#[component]
pub(crate) fn Portfolio() -> Element {
    let currency = use_signal(|| Currency::Idr);
    let garuda = use_signal(|| GarudaStatus::Active);

    rsx! {
        Page {
            title: "Portfolio",
            // TODO: replace with the real status once Garuda is connected
            garuda: garuda(),
            currency,
        }
    }
}
