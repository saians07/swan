use dioxus::prelude::*;
use swan::{
    assets::{FAVICON, FONT_ARCHIVO, MAIN_CSS, TAILWIND_CSS},
    route::Route,
    utils::i18n::{use_language_provider, use_saved_language},
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let language = use_language_provider(use_saved_language());
    use_effect(move || {
        document::eval(&format!(
            "document.documentElement.lang = '{}';",
            language().tag()
        ));
    });

    // Declared here because the bundled font file name contains a hash.
    let font_face = format!(
        "@font-face {{ font-family: 'Archivo'; src: url('{FONT_ARCHIVO}') format('woff2'); \
         font-weight: 100 900; font-stretch: 62% 125%; font-display: swap; }}"
    );

    rsx! {
        document::Style { {font_face} }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Router::<Route> {}
    }
}
