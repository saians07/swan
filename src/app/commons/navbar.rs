use dioxus::prelude::*;
use dioxus_icons::lucide::{ChartPie, PanelLeftClose, PanelLeftOpen, Settings, TrendingUp, Wallet};

use super::theme::ThemeTogler;
use crate::{
    assets::{LOGO, LOGO_DARK, LOGO_HORIZONTAL, LOGO_HORIZONTAL_DARK},
    route::Route,
};

#[component]
pub(crate) fn Navbar() -> Element {
    let mut collapsed = use_signal(|| false);
    let route = use_route::<Route>();
    rsx! {
        div {
            class: "flex min-h-screen bg-feather font-sans text-ink",
            aside {
                class: if collapsed() { "sticky top-0 flex h-screen w-16 shrink-0 flex-col bg-feather-shade text-ink transition-[width] duration-200" }
                    else { "sticky top-0 flex h-screen w-[308px] shrink-0 flex-col bg-feather-shade text-ink transition-[width] duration-200" },
                div {
                    class: if collapsed() { "flex h-[71px] shrink-0 items-center justify-center" }
                        else { "flex h-[71px] shrink-0 items-center justify-between pr-3.5 pl-5" },
                    if collapsed() {
                        Link { to: Route::Index {}, class: "flex size-12 items-center justify-center",
                            img { class: "size-12 object-contain dark:hidden", src: LOGO, alt: "SWAN" }
                            img { class: "hidden size-12 object-contain dark:block", src: LOGO_DARK, alt: "SWAN" }
                        }
                    } else {
                        Link { to: Route::Index {}, class: "flex h-16 items-center",
                            img { class: "h-16 w-auto object-contain dark:hidden", src: LOGO_HORIZONTAL, alt: "SWAN" }
                            img { class: "hidden h-16 w-auto object-contain dark:block", src: LOGO_HORIZONTAL_DARK, alt: "SWAN" }
                        }
                    }
                }
                div {
                    class: if collapsed() { "flex shrink-0 flex-col items-center px-2" } else { "flex shrink-0 items-center px-2" },
                    if collapsed() {
                        button {
                            class: "flex size-12 shrink-0 cursor-pointer items-center justify-center rounded-lg hover:bg-ink/10",
                            r#type: "button",
                            aria_label: if collapsed() { "Buka sidebar" } else { "Ciutkan sidebar" },
                            aria_expanded: if collapsed() { "false" } else { "true" },
                            onclick: move |_| collapsed.toggle(),
                            PanelLeftOpen {}
                        }
                        ThemeTogler { collapsed: collapsed() }
                    } else {
                        ThemeTogler { collapsed: collapsed() }
                        button {
                            class: "flex size-12 shrink-0 cursor-pointer items-center justify-center rounded-lg hover:bg-ink/10",
                            r#type: "button",
                            aria_label: if collapsed() { "Buka sidebar" } else { "Ciutkan sidebar" },
                            aria_expanded: if collapsed() { "false" } else { "true" },
                            onclick: move |_| collapsed.toggle(),
                            PanelLeftClose {}
                        }
                    }
                }
                nav {
                    class: "flex flex-1 flex-col gap-2.5 overflow-y-auto px-2 py-1",
                    aria_label: "Main Navigation",
                    NavItem {
                        icon: rsx! { ChartPie {  } },
                        label: "Portfolio",
                        to: Route::Portfolio { },
                        active: matches!(route, Route::Portfolio { .. }),
                        collapsed: collapsed()
                    }
                    NavItem {
                        icon: rsx! { TrendingUp {  } },
                        label: "Trading",
                        // TODO: point to its own route once the page exists
                        to: Route::Portfolio { },
                        active: false,
                        collapsed: collapsed()
                    }
                    NavItem {
                        icon: rsx! { Wallet {  } },
                        label: "Keuangan",
                        // TODO: point to its own route once the page exists
                        to: Route::Portfolio { },
                        active: false,
                        collapsed: collapsed()
                    }
                    NavItem {
                        icon: rsx! { Settings {  } },
                        label: "Pengaturan",
                        // TODO: point to its own route once the page exists
                        to: Route::Portfolio { },
                        active: false,
                        collapsed: collapsed()
                    }
                }
            }

            div {
                class: "min-w-0 flex-1",
                Outlet::<Route> {}
            }
        }
        // TODO: Add implementation for user login, logut, user detail, and administration
    }
}

#[component]
fn NavGroup(
    icon: Element,
    label: &'static str,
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
                title: if collapsed() { label } else { "" },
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
fn NavSubItem(label: &'static str, to: Route, active: bool) -> Element {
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
    label: &'static str,
    to: Route,
    active: bool,
    collapsed: bool,
) -> Element {
    rsx! {
        Link {
            to,
            class: if active { "flex h-12 shrink-0 items-center gap-2 rounded-lg bg-ink text-on-ink px-3 text-lg font-bold" } else { "flex h-12 shrink-0 items-center gap-2 rounded-lg px-3 text-lg font-medium hover:bg-ink/10" },
            title: if collapsed { label } else { "" },
            {icon}
            span { class: if collapsed { "sr-only" } else { "truncate" }, "{label}" }
        }
    }
}
