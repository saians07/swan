use dioxus::prelude::*;

use crate::server::common::check_health;

#[component]
pub fn ServerStatus() -> Element {
    let mut response = use_signal(|| String::new());

    rsx! {
        div {
            id: "server_status",
            h4 { "Server Status" }
            input {
                placeholder: "Type here to check server ...",
                oninput: move |event| async move {
                    let data = check_health(event.value()).await.unwrap();
                    response.set(data);
                }
            }

            if !response().is_empty() {
                p {
                    "Server response: "
                    i { "{response}"}
                }
            }
        }
    }
}
