use dioxus::prelude::*;
use dioxus_i18n::{prelude::*, unic_langid::LanguageIdentifier};

use super::enums::Language;

const COOKIE: &str = "language";
const INDONESIAN: &str = include_str!("../../locales/id-ID.ftl");
const ENGLISH: &str = include_str!("../../locales/en-US.ftl");

fn language_id(language: Language) -> LanguageIdentifier {
    language.tag().parse().expect("language tags are valid")
}

/// Provides translations and the selected `Signal<Language>` to all children.
pub fn use_language_provider(initial: Language) -> Signal<Language> {
    use_init_i18n(|| {
        I18nConfig::new(language_id(initial))
            .with_locale((language_id(Language::Indonesian), INDONESIAN))
            .with_locale((language_id(Language::English), ENGLISH))
            .with_fallback(language_id(Language::Indonesian))
    });
    use_context_provider(|| Signal::new(initial))
}

/// The visitor's saved language. The server reads it from the cookie and hands
/// it to the client, so both render the same text during hydration.
pub fn use_saved_language() -> Language {
    let tag = use_server_cached(|| request_language().tag().to_string());
    Language::from_tag(&tag).unwrap_or_default()
}

#[cfg(feature = "server")]
fn request_language() -> Language {
    dioxus::fullstack::FullstackContext::current()
        .and_then(|context| {
            let parts = context.parts_mut();
            let cookies = parts.headers.get("cookie")?.to_str().ok()?;
            language_from_cookies(cookies)
        })
        .unwrap_or_default()
}

#[cfg(not(feature = "server"))]
fn request_language() -> Language {
    Language::default()
}

#[cfg(feature = "server")]
fn language_from_cookies(cookies: &str) -> Option<Language> {
    cookies
        .split(';')
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .and_then(|(_, tag)| Language::from_tag(tag))
}

/// Returns a function that switches the language and remembers it for a year.
pub fn use_set_language() -> impl FnMut(Language) + Copy {
    let mut i18n = use_context::<I18n>();
    let mut selected = use_context::<Signal<Language>>();

    move |language: Language| {
        i18n.set_language(language_id(language));
        selected.set(language);
        document::eval(&format!(
            "document.cookie = '{COOKIE}={}; path=/; max-age=31536000; samesite=lax';",
            language.tag()
        ));
    }
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;

    fn keys(source: &str) -> Vec<&str> {
        let mut keys: Vec<_> = source
            .lines()
            .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
            .filter_map(|line| line.split_once(" = "))
            .map(|(key, _)| key)
            .collect();
        keys.sort_unstable();
        keys
    }

    #[test]
    fn languages_have_the_same_messages() {
        assert!(!keys(INDONESIAN).is_empty());
        assert_eq!(keys(INDONESIAN), keys(ENGLISH));
    }

    #[test]
    fn reads_language_from_cookies() {
        let read = language_from_cookies;
        assert_eq!(read("a=1; language=en-US; b=2"), Some(Language::English));
        assert_eq!(read("language=id-ID"), Some(Language::Indonesian));
        assert_eq!(read("language=xx"), None);
        assert_eq!(read("other=en-US"), None);
    }
}
