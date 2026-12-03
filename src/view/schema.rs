use maud::{Markup, PreEscaped, html};
use serde_json::{Value, json};

use crate::i18n::Messages;
use crate::state::AppState;
use crate::view::world::Island;

pub fn json_ld(value: &Value) -> Markup {
    let mut json = serde_json::to_string(value).unwrap_or_else(|_| "{}".into());
    json = json.replace("</", "<\\/");
    html! { script type="application/ld+json" { (PreEscaped(json)) } }
}

pub fn person_ref(state: &AppState) -> Value {
    json!({ "@id": format!("{}#person", state.settings.base_url) })
}

pub fn site_navigation(state: &AppState, locale: &str, m: &Messages) -> Value {
    let base = &state.settings.base_url;
    let items: Vec<(&str, &str)> = Island::ALL
        .iter()
        .map(|island| match island {
            Island::Overview => (m.navigation.home.as_str(), ""),
            _ => (island.label(m), island.path()),
        })
        .collect();

    json!({
        "@context": "https://schema.org",
        "@type": "SiteNavigationElement",
        "name": items.iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>(),
        "url":  items.iter().map(|(_, p)| format!("{base}/{locale}{p}")).collect::<Vec<_>>(),
    })
}

pub fn breadcrumb(state: &AppState, locale: &str, items: &[(&str, &str)]) -> Value {
    let base = &state.settings.base_url;
    let list: Vec<Value> = items
        .iter()
        .enumerate()
        .map(|(i, (name, path))| {
            json!({
                "@type": "ListItem",
                "position": i + 1,
                "name": name,
                "item": format!("{base}/{locale}{path}"),
            })
        })
        .collect();

    json!({
        "@context": "https://schema.org",
        "@type": "BreadcrumbList",
        "itemListElement": list,
    })
}

pub fn web_page(
    state: &AppState,
    locale: &str,
    path: &str,
    name: &str,
    description: &str,
    page_type: &str,
) -> Value {
    let base = &state.settings.base_url;
    let url = format!("{base}/{locale}{path}");
    json!({
        "@context": "https://schema.org",
        "@type": page_type,
        "@id": format!("{url}#webpage"),
        "url": url,
        "name": name,
        "description": description,
        "inLanguage": locale,
        "isPartOf": { "@id": format!("{base}#website") },
        "about": person_ref(state),
    })
}

pub fn person(state: &AppState, m: &Messages) -> Value {
    let base = &state.settings.base_url;
    let p = &m.structured_data.person;
    let mut node = json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "@id": format!("{base}#person"),
        "name": p.name,
        "jobTitle": p.job_title,
        "description": p.description,
        "image": absolute(base, &p.image),
        "url": base,
        "email": p.email,
        "sameAs": p.same_as,
        "homeLocation": { "@type": "Country", "name": m.hero.location },
        "knowsAbout": p.knows_about,
    });
    if let Some(station) = m.experience.items.first() {
        node["worksFor"] = json!({
            "@type": "Organization",
            "name": station.company,
            "url": m.hero.current_employer_url,
        });
    }
    node
}

pub fn website(state: &AppState, locale: &str, m: &Messages) -> Value {
    let base = &state.settings.base_url;
    let w = &m.structured_data.website;
    json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "@id": format!("{base}#website"),
        "name": w.name,
        "description": w.description,
        "url": base,
        "inLanguage": locale,
        "publisher": person_ref(state),
    })
}

pub fn portfolio(state: &AppState, locale: &str, m: &Messages) -> Value {
    let base = &state.settings.base_url;
    let p = &m.structured_data.portfolio;
    json!({
        "@context": "https://schema.org",
        "@type": "CreativeWork",
        "name": p.name,
        "description": p.description,
        "dateCreated": p.date_created,
        "genre": p.genre,
        "about": p.about,
        "author": person_ref(state),
        "url": format!("{base}/{locale}/projects"),
    })
}

fn absolute(base: &str, url: &str) -> String {
    if url.starts_with("http") {
        url.to_string()
    } else {
        format!("{base}{url}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person_carries_identity_employer_and_country() {
        let state = crate::fixtures::live_state();
        for (locale, country) in [("de-DE", "Schweiz"), ("en-US", "Switzerland")] {
            let m = state.i18n.get(locale);
            let expected = json!({
                "@context": "https://schema.org",
                "@type": "Person",
                "@id": "https://example.test#person",
                "name": "Niklas Tat",
                "jobTitle": "Senior Backend & Platform Engineer",
                "description": m.structured_data.person.description,
                "image": "https://example.test/tat.webp",
                "url": "https://example.test",
                "email": "niklas@tat.systems",
                "sameAs": [
                    "https://github.com/b1e90ff",
                    "https://linkedin.com/in/niklas-tat-5219a024b",
                ],
                "homeLocation": { "@type": "Country", "name": country },
                "knowsAbout": m.structured_data.person.knows_about,
                "worksFor": {
                    "@type": "Organization",
                    "name": "Eventfrog AG",
                    "url": "https://eventfrog.net",
                },
            });
            assert_eq!(person(&state, &m), expected);
        }
    }

    #[test]
    fn person_without_a_station_has_no_employer() {
        let state = crate::fixtures::state();
        let mut m = crate::fixtures::messages("en-US");
        m.experience.items.clear();
        assert!(person(&state, &m).get("worksFor").is_none());
    }

    #[test]
    fn website_names_language_and_publisher() {
        let state = crate::fixtures::live_state();
        for locale in ["en-US", "de-DE"] {
            let m = state.i18n.get(locale);
            let expected = json!({
                "@context": "https://schema.org",
                "@type": "WebSite",
                "@id": "https://example.test#website",
                "name": "Niklas Tat | Senior Backend & Platform Engineer",
                "description": m.structured_data.website.description,
                "url": "https://example.test",
                "inLanguage": locale,
                "publisher": { "@id": "https://example.test#person" },
            });
            assert_eq!(website(&state, locale, &m), expected);
        }
    }

    #[test]
    fn portfolio_is_a_work_of_the_person() {
        let state = crate::fixtures::live_state();
        for (locale, genre) in [
            ("en-US", "Technical Portfolio"),
            ("de-DE", "Technisches Portfolio"),
        ] {
            let m = state.i18n.get(locale);
            let p = &m.structured_data.portfolio;
            let expected = json!({
                "@context": "https://schema.org",
                "@type": "CreativeWork",
                "name": "Portfolio | Senior Backend & Platform Engineer",
                "description": p.description,
                "dateCreated": "2025-06-10",
                "genre": genre,
                "about": p.about,
                "author": { "@id": "https://example.test#person" },
                "url": format!("https://example.test/{locale}/projects"),
            });
            assert_eq!(portfolio(&state, locale, &m), expected);
        }
    }

    #[test]
    fn navigation_pairs_names_with_addresses() {
        let state = crate::fixtures::live_state();
        for (locale, names) in [
            (
                "en-US",
                [
                    "Home",
                    "Basecamp",
                    "Projects",
                    "About me",
                    "Experience",
                    "Contact",
                ],
            ),
            (
                "de-DE",
                [
                    "Startseite",
                    "Basislager",
                    "Projekte",
                    "Über mich",
                    "Erfahrung",
                    "Kontakt",
                ],
            ),
        ] {
            let expected = json!({
                "@context": "https://schema.org",
                "@type": "SiteNavigationElement",
                "name": names,
                "url": [
                    format!("https://example.test/{locale}"),
                    format!("https://example.test/{locale}/basecamp"),
                    format!("https://example.test/{locale}/projects"),
                    format!("https://example.test/{locale}/about"),
                    format!("https://example.test/{locale}/experience"),
                    format!("https://example.test/{locale}/contact"),
                ],
            });
            let m = state.i18n.get(locale);
            assert_eq!(site_navigation(&state, locale, &m), expected);
        }
    }

    #[test]
    fn breadcrumb_uses_one_based_positions() {
        let state = crate::fixtures::live_state();
        for locale in ["en-US", "de-DE"] {
            let expected = json!({
                "@context": "https://schema.org",
                "@type": "BreadcrumbList",
                "itemListElement": [
                    {
                        "@type": "ListItem",
                        "position": 1,
                        "name": "Home",
                        "item": format!("https://example.test/{locale}"),
                    },
                    {
                        "@type": "ListItem",
                        "position": 2,
                        "name": "Projects",
                        "item": format!("https://example.test/{locale}/projects"),
                    },
                ],
            });
            let items = [("Home", ""), ("Projects", "/projects")];
            assert_eq!(breadcrumb(&state, locale, &items), expected);
        }
    }

    #[test]
    fn web_page_belongs_to_the_website_and_the_person() {
        let state = crate::fixtures::live_state();
        for locale in ["en-US", "de-DE"] {
            let url = format!("https://example.test/{locale}/about");
            let expected = json!({
                "@context": "https://schema.org",
                "@type": "AboutPage",
                "@id": format!("{url}#webpage"),
                "url": url,
                "name": "About",
                "description": "About description",
                "inLanguage": locale,
                "isPartOf": { "@id": "https://example.test#website" },
                "about": { "@id": "https://example.test#person" },
            });
            let page = web_page(
                &state,
                locale,
                "/about",
                "About",
                "About description",
                "AboutPage",
            );
            assert_eq!(page, expected);
        }
    }
}
