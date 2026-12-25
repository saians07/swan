use dioxus::prelude::*;
use dioxus_i18n::tid;

use crate::server::common::check_health;

#[component]
pub fn ServerStatus() -> Element {
    let mut response = use_signal(|| String::new());

    rsx! {
        div {
            id: "server_status",
            h4 { {tid!("server-status")} }
            input {
                class: "rounded-lg border border-line-strong px-4 placeholder:text-ink-muted",
                placeholder: tid!("server-status-placeholder"),
                // TODO: register bounce system here
                oninput: move |event| async move {
                    let data = check_health(event.value()).await.unwrap();
                    response.set(data);
                }
            }

            if !response().is_empty() {
                p {
                    {tid!("server-response")}
                    " "
                    i { "{response}"}
                }
            }
        }
    }
}
