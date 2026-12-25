use dioxus::prelude::*;
use dioxus_i18n::tid;

use crate::{
    app::commons::navigations::page::Page,
    utils::enums::{Currency, GarudaStatus},
};

#[component]
pub(crate) fn Portfolio() -> Element {
    let currency = use_signal(|| Currency::Idr);
    let garuda = use_signal(|| GarudaStatus::Down);

    rsx! {
        Page {
            title: tid!("nav-portfolio"),
            garuda: garuda(),
            currency,
        }
    }
}
