use dioxus::prelude::*;
use dioxus_i18n::tid;

use crate::utils::enums::{Currency, GarudaStatus};

/// Body template for every page: title on the left, optional controls on the
/// right, page content below. Leave out `garuda` or `currency` to hide them.
#[component]
pub fn Page(
    #[props(into)] title: String,
    garuda: Option<GarudaStatus>,
    currency: Option<Signal<Currency>>,
    children: Element,
) -> Element {
    rsx! {
        main { class: "flex flex-col gap-8 px-5 py-8 md:px-10",
            header { class: "flex min-h-12 flex-wrap items-center justify-between gap-x-8 gap-y-3",
                h1 { class: "text-xl/7 font-semibold", "{title}" }
                div { class: "flex flex-wrap items-center gap-x-8 gap-y-3",
                    if let Some(status) = garuda {
                        GarudaBadge { status }
                    }
                    if let Some(selected) = currency {
                        CurrencySwitch { selected }
                    }
                }
            }
            {children}
        }
    }
}

#[component]
fn GarudaBadge(status: GarudaStatus) -> Element {
    let (dot, label) = match status {
        GarudaStatus::Active => ("size-3 animate-lamp rounded-full bg-beak shadow-[0_0_6px_1px_var(--color-beak),0_0_16px_4px_var(--color-beak)] motion-reduce:animate-none", tid!("garuda-active")),
        GarudaStatus::Down => ("size-3 rounded-full bg-line-strong", tid!("garuda-down")),
    };

    rsx! {
        div { class: "flex items-center gap-3 text-[15px]/[22px] font-semibold", role: "status",
            span { class: dot, aria_hidden: "true" }
            "{label}"
        }
    }
}

#[component]
fn CurrencySwitch(mut selected: Signal<Currency>) -> Element {
    rsx! {
        div {
            class: "flex rounded-lg border border-line-strong text-[15px]/[22px] font-semibold",
            role: "group",
            aria_label: tid!("currency"),
            for currency in Currency::ALL {
                button {
                    key: "{currency.code()}",
                    class: if selected() == currency { "h-12 cursor-pointer bg-ink px-4 text-on-ink first:rounded-l-[7px] last:rounded-r-[7px]" }
                        else { "h-12 cursor-pointer px-4 first:rounded-l-[7px] last:rounded-r-[7px] hover:bg-ink/10" },
                    r#type: "button",
                    aria_pressed: if selected() == currency { "true" } else { "false" },
                    onclick: move |_| selected.set(currency),
                    "{currency.code()}"
                }
            }
        }
    }
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use crate::utils::{enums::Language, i18n::use_language_provider};

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus::ssr::render(&dom)
    }

    #[test]
    fn hides_controls_that_are_not_requested() {
        let html = render(|| {
            use_language_provider(Language::Indonesian);
            rsx! { Page { title: "Pengaturan", "isi" } }
        });
        assert!(html.contains("Pengaturan") && html.contains("isi"));
        assert!(!html.contains("Garuda") && !html.contains("IDR"));
    }

    #[component]
    fn AllControls(language: Language) -> Element {
        use_language_provider(language);
        let currency = use_signal(|| Currency::Usd);
        rsx! { Page { title: "Portfolio", garuda: GarudaStatus::Down, currency } }
    }

    #[test]
    fn shows_requested_controls_in_both_languages() {
        let indonesian = render(|| rsx! { AllControls { language: Language::Indonesian } });
        let english = render(|| rsx! { AllControls { language: Language::English } });
        assert!(indonesian.contains("Garuda mati") && indonesian.contains("Mata uang"));
        assert!(english.contains("Garuda inactive") && english.contains("Currency"));
        for html in [indonesian, english] {
            assert!(html.contains("bg-line-strong"));
            assert!(html.contains("IDR") && html.contains("USD"));
        }
    }
}
