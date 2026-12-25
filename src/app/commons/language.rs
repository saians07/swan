use dioxus::prelude::*;
use dioxus_i18n::tid;
use dioxus_icons::lucide::Languages;

use crate::utils::{enums::Language, i18n::use_set_language};

/// Switches between Indonesian and English. Shows the language it switches to.
#[component]
pub(crate) fn LanguageToggle(collapsed: bool) -> Element {
    let selected = use_context::<Signal<Language>>();
    let mut set_language = use_set_language();
    let next = selected().other();

    rsx! {
        button {
            class: if collapsed { "flex size-12 shrink-0 cursor-pointer items-center justify-center rounded-lg hover:bg-ink/10" }
                else { "flex h-12 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-lg px-3 text-lg font-medium hover:bg-ink/10" },
            r#type: "button",
            title: tid!("language-switch"),
            onclick: move |_| set_language(next),
            Languages {}
            span { class: if collapsed { "sr-only" } else { "truncate" }, lang: next.tag(), "{next.name()}" }
        }
    }
}
