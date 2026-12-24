use dioxus::prelude::*;

use crate::{app::icon::Icon, assets::ICON_PANEL};

#[component]
pub(crate) fn ThemeTogler() -> Element {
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

    let label = if dark() { "Mode terang" } else { "Mode gelap" };

    rsx! {
        button {
            class: "flex h-[53px] w-full cursor-pointer items-center gap-2 rounded-lg px-[13px] text-lg font-medium hover:bg-white/10",
            r#type: "button",
            title: label,
            onclick: move |_| {
                let next = !dark();
                dark.set(next);
                document::eval(&format!(
                    "document.documentElement.classList.toggle('dark', {next}); \
                     localStorage.setItem('theme', {next} ? 'dark' : 'light');"
                ));
            },
            Icon { path: ICON_PANEL, class: "size-[26px] shrink-0" }
            // span { class: if collapsed { "sr-only" } else { "truncate" }, "{label}" }
        }
    }
}
