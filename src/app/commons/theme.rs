use dioxus::prelude::*;
use dioxus_i18n::tid;
use dioxus_icons::lucide::{ToggleLeft, ToggleRight};

#[component]
pub(crate) fn ThemeTogler(collapsed: bool) -> Element {
    let mut dark = use_signal(|| false);
    use_future(move || async move {
        let saved = document::eval(
            r#"
            const t = localStorage.getItem("theme");
            const d = t ? t === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
            document.documentElement.classList.toggle("dark", d);
            return d;
            "#,
        )
        .join::<bool>()
        .await;

        if let Ok(value) = saved {
            dark.set(value);
        }
    });

    let label = if dark() { tid!("theme-light") } else { tid!("theme-dark") };

    rsx! {
        button {
            class: if collapsed { "flex size-12 shrink-0 cursor-pointer items-center justify-center rounded-lg hover:bg-ink/10" }
                else { "flex h-12 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-lg px-3 text-lg font-medium hover:bg-ink/10" },
            r#type: "button",
            title: "{label}",
            onclick: move |_| {
                let next = !dark();
                dark.set(next);
                document::eval(&format!(
                    "document.documentElement.classList.toggle('dark', {next}); \
                     localStorage.setItem('theme', {next} ? 'dark' : 'light');"
                ));
            },
            if dark() {
                ToggleRight {}
            } else {
                ToggleLeft {}
            }
            span { class: if collapsed { "sr-only" } else { "truncate" }, "{label}" }
        }
    }
}
