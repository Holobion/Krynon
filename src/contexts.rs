use dioxus::prelude::*;

/// Text typed in the product search box, shared by every page.
///
/// Dioxus looks a context up by its type, so each shared signal needs a type of its own.
#[derive(Clone, Copy, PartialEq)]
pub struct SearchQuery(pub Signal<String>);

/// BCP 47 locale used when an entity has no translation in the active language.
#[derive(Clone, Copy, PartialEq)]
pub struct DefaultLocale(pub Signal<String>);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_query_and_default_locale_do_not_share_a_value() {
        let dom = VirtualDom::new(|| rsx! {});

        dom.in_scope(ScopeId::ROOT, || {
            provide_context(SearchQuery(Signal::new(String::new())));
            provide_context(DefaultLocale(Signal::new("en".to_string())));

            let SearchQuery(mut search_query) = consume_context();
            let DefaultLocale(default_locale) = consume_context();
            assert_eq!(search_query(), "");
            assert_eq!(default_locale(), "en");

            search_query.set("coffee".to_string());
            assert_eq!(search_query(), "coffee");
            assert_eq!(default_locale(), "en");
        });
    }
}
