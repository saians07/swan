use dioxus::prelude::*;
use dioxus_i18n::tid;
use dioxus_icons::lucide::{Bot, ChartPie, Settings, TrendingUp, Wallet};

use crate::route::Route;

#[component]
pub(crate) fn NavItems(route: Route, collapsed: Signal<bool>) -> Element {
    rsx! {
        nav {
            class: "flex flex-1 flex-col gap-2.5 overflow-y-auto px-2 py-1",
            aria_label: tid!("nav-main"),
            NavItem {
                icon: rsx! { Bot {  } },
                label: tid!("nav-assistant"),
                to: Route::Assistant {  },
                active: matches!(route, Route::Assistant { .. }),
                collapsed: collapsed()
            }
            NavItem {
                icon: rsx! { ChartPie {  } },
                label: tid!("nav-portfolio"),
                to: Route::Portfolio { },
                active: matches!(route, Route::Portfolio { .. }),
                collapsed: collapsed()
            } // portfolio
            NavItem {
                icon: rsx! { TrendingUp {  } },
                label: tid!("nav-trading"),
                // TODO: point to its own route once the page exists
                to: Route::Portfolio { },
                active: false,
                collapsed: collapsed()
            }
            NavItem {
                icon: rsx! { Wallet {  } },
                label: tid!("nav-finance"),
                // TODO: point to its own route once the page exists
                to: Route::Portfolio { },
                active: false,
                collapsed: collapsed()
            }
            NavItem {
                icon: rsx! { Settings {  } },
                label: tid!("nav-settings"),
                // TODO: point to its own route once the page exists
                to: Route::Portfolio { },
                active: false,
                collapsed: collapsed()
            }
        }
    }
}

#[component]
fn NavGroup(
    icon: Element,
    #[props(into)] label: String,
    active: bool,
    mut collapsed: Signal<bool>,
    children: Element,
) -> Element {
    let mut open = use_signal(|| active);

    use_effect(use_reactive((&active,), move |(active,)| {
        if active {
            open.set(true);
        }
    }));

    let expanded = open() && !collapsed();

    rsx! {
        div { class: "flex shrink-0 flex-col gap-1",
            button {
                class: if active { "flex h-12 w-full shrink-0 cursor-pointer items-center gap-2 rounded-lg bg-ink/10 px-3 text-lg font-bold" } else { "flex h-12 w-full shrink-0 cursor-pointer items-center gap-2 rounded-lg px-3 text-lg font-medium hover:bg-ink/10" },
                r#type: "button",
                title: if collapsed() { label.clone() } else { String::new() },
                aria_expanded: if expanded { "true" } else { "false" },
                onclick: move |_| {
                    if collapsed() {
                        // Sidebar sedang ciut: lebarkan dulu, lalu buka grup.
                        collapsed.set(false);
                        open.set(true);
                    } else {
                        open.toggle();
                    }
                },
                {icon}
                span { class: if collapsed() { "sr-only" } else { "flex-1 truncate text-left" }, "{label}" }
                if !collapsed() {
                    ChartPie {size: 4, rotate: 90}
                }
            }

            if expanded {
                div { class: "flex flex-col gap-1 pl-8", {children} }
            }
        }
    }
}

#[component]
fn NavSubItem(#[props(into)] label: String, to: Route, active: bool) -> Element {
    rsx! {
        Link {
            to,
            class: if active { "flex h-12 items-center rounded-lg bg-ink text-on-ink px-3 font-bold" } else { "flex h-12 items-center rounded-lg px-3 font-medium hover:bg-ink/10" },
            span { class: "truncate", "{label}" }
        }
    }
}

#[component]
fn NavItem(
    icon: Element,
    #[props(into)] label: String,
    to: Route,
    active: bool,
    collapsed: bool,
) -> Element {
    rsx! {
        Link {
            to,
            class: if active { "flex h-12 shrink-0 items-center gap-2 rounded-lg bg-ink text-on-ink px-3 text-lg font-bold" } else { "flex h-12 shrink-0 items-center gap-2 rounded-lg px-3 text-lg font-medium hover:bg-ink/10" },
            title: if collapsed { label.clone() } else { String::new() },
            {icon}
            span { class: if collapsed { "sr-only" } else { "truncate" }, "{label}" }
        }
    }
}
