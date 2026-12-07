use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::app::router;
use crate::fixtures::live_state;
use crate::i18n::Messages;
use crate::state::AppState;
use crate::view::schema;

const LOCALES: [&str; 2] = ["en-US", "de-DE"];
const PAGES: [&str; 9] = [
    "",
    "/basecamp",
    "/about",
    "/experience",
    "/projects",
    "/contact",
    "/privacy",
    "/impressum",
    "/missing",
];

struct Rendered {
    locale: &'static str,
    path: String,
    body: String,
}

impl Rendered {
    async fn get(locale: &'static str, page: &str) -> Self {
        let path = format!("/{locale}{page}");
        let request = Request::builder().uri(&path).body(Body::empty()).unwrap();
        let response = router(live_state()).oneshot(request).await.unwrap();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(bytes.to_vec()).unwrap();
        Self { locale, path, body }
    }

    async fn all() -> Vec<Self> {
        let mut rendered = Vec::new();
        for locale in LOCALES {
            for page in PAGES {
                rendered.push(Self::get(locale, page).await);
            }
            for project in &live_state().i18n.get(locale).projects.items {
                rendered.push(Self::get(locale, &format!("/projects/{}", project.id)).await);
            }
        }
        rendered
    }

    fn description(&self) -> String {
        let open = r#"<meta name="description" content=""#;
        let (_, rest) = self.body.split_once(open).unwrap();
        rest.split_once('"').unwrap().0.replace("&amp;", "&")
    }

    fn nodes(&self) -> Vec<Value> {
        self.body
            .split(r#"<script type="application/ld+json">"#)
            .skip(1)
            .map(|part| serde_json::from_str(part.split_once("</script>").unwrap().0).unwrap())
            .collect()
    }

    fn node(&self, ty: &str) -> Value {
        let found = self.nodes().into_iter().find(|n| n["@type"] == ty);
        found.unwrap_or_else(|| panic!("{}: no {ty}", self.path))
    }
}

fn descendants(value: &Value) -> Vec<&Value> {
    let children: Vec<&Value> = match value {
        Value::Object(map) => map.values().collect(),
        Value::Array(items) => items.iter().collect(),
        _ => Vec::new(),
    };
    children
        .into_iter()
        .flat_map(|child| [vec![child], descendants(child)].concat())
        .collect()
}

#[tokio::test]
async fn every_nested_id_names_a_node_of_the_same_page() {
    for page in Rendered::all().await {
        let nodes = page.nodes();
        let used: Vec<&Value> = nodes
            .iter()
            .flat_map(descendants)
            .filter_map(|v| v.get("@id"))
            .collect();
        assert!(!used.is_empty(), "{}", page.path);
        for id in used {
            let defined = nodes.iter().any(|n| n.get("@id") == Some(id));
            assert!(defined, "{}: {id}", page.path);
        }
    }
}

#[tokio::test]
async fn every_page_has_exactly_one_person_and_no_service_node() {
    for page in Rendered::all().await {
        let nodes = page.nodes();
        let count = |ty: &str| {
            let nested = nodes.iter().flat_map(descendants);
            nodes
                .iter()
                .chain(nested)
                .filter(|n| n["@type"] == ty)
                .count()
        };
        let found = (count("Person"), count("ProfessionalService"));
        assert_eq!(found, (1, 0), "{}", page.path);
    }
}

#[tokio::test]
async fn every_description_is_short_and_distinct_within_its_locale() {
    let pages = Rendered::all().await;
    for (i, page) in pages.iter().enumerate() {
        let description = page.description();
        let length = description.chars().count();
        assert!((40..=155).contains(&length), "{}: {length}", page.path);
        for other in &pages[..i] {
            let same = other.locale == page.locale && other.description() == description;
            assert!(!same, "{} and {}", page.path, other.path);
        }
    }
}

fn site_nodes(state: &AppState, locale: &str, m: &Messages) -> Vec<Value> {
    vec![
        schema::person(state, m),
        schema::website(state, locale, m),
        schema::site_navigation(state, locale, m),
    ]
}

type ContentPage<'a> = (&'static str, &'static str, &'a str, &'a str);

fn content_pages(m: &Messages) -> [ContentPage<'_>; 7] {
    let (basecamp, about, experience) = (&m.basecamp, &m.about, &m.experience);
    let (projects, contact) = (&m.projects, &m.contact);
    let (privacy, impressum) = (&m.privacy, &m.impressum);
    [
        (
            "/basecamp",
            "ProfilePage",
            &basecamp.page_title,
            &basecamp.description,
        ),
        (
            "/about",
            "AboutPage",
            &about.about_title,
            &about.description,
        ),
        (
            "/experience",
            "WebPage",
            &experience.title,
            &experience.description,
        ),
        (
            "/projects",
            "CollectionPage",
            &projects.title,
            &projects.description,
        ),
        (
            "/contact",
            "ContactPage",
            &contact.title,
            &contact.description,
        ),
        ("/privacy", "WebPage", &privacy.title, &privacy.description),
        (
            "/impressum",
            "WebPage",
            &impressum.title,
            &impressum.description,
        ),
    ]
}

#[tokio::test]
async fn every_page_carries_the_site_nodes_and_its_own() {
    let state = live_state();
    for locale in LOCALES {
        let m = state.i18n.get(locale);
        let home = (m.navigation.home.as_str(), "");
        for (path, page_type, name, description) in content_pages(&m) {
            let page = Rendered::get(locale, path).await;
            assert_eq!(page.description(), description, "{}", page.path);
            let crumb = if path == "/about" {
                m.navigation.about.as_str()
            } else {
                name
            };
            let mut expected = site_nodes(&state, locale, &m);
            expected.push(schema::web_page(
                &state,
                locale,
                path,
                name,
                description,
                page_type,
            ));
            expected.push(schema::breadcrumb(&state, locale, &[home, (crumb, path)]));
            if path == "/projects" {
                expected.push(project_list(locale, &m));
            }
            assert_eq!(page.nodes(), expected, "{}", page.path);
        }
    }
}

#[tokio::test]
async fn the_home_page_adds_the_portfolio() {
    let state = live_state();
    for locale in LOCALES {
        let m = state.i18n.get(locale);
        let page = Rendered::get(locale, "").await;
        let mut expected = site_nodes(&state, locale, &m);
        expected.push(schema::portfolio(&state, locale, &m));
        expected.push(schema::web_page(
            &state,
            locale,
            "",
            &m.hero.page_title,
            &m.metadata.description,
            "WebPage",
        ));
        let home = (m.navigation.home.as_str(), "");
        expected.push(schema::breadcrumb(&state, locale, &[home]));
        assert_eq!(page.nodes(), expected, "{locale}");
    }
}

#[tokio::test]
async fn a_missing_page_carries_only_the_site_nodes() {
    let state = live_state();
    for locale in LOCALES {
        let m = state.i18n.get(locale);
        let page = Rendered::get(locale, "/missing").await;
        assert_eq!(page.description(), m.notfound.message, "{locale}");
        assert_eq!(page.nodes(), site_nodes(&state, locale, &m), "{locale}");
    }
}

fn project_list(locale: &str, m: &Messages) -> Value {
    let url = format!("https://example.test/{locale}/projects");
    let entries = m.projects.items.iter().zip(1..).map(|(project, position)| {
        json!({
            "@type": "ListItem",
            "position": position,
            "url": format!("{url}/{}", project.id),
            "name": project.title,
        })
    });
    json!({
        "@context": "https://schema.org",
        "@type": "ItemList",
        "@id": format!("{url}#projects"),
        "name": m.projects.title,
        "itemListElement": entries.collect::<Vec<_>>(),
    })
}

#[tokio::test]
async fn every_project_page_credits_the_work_to_the_person() {
    let state = live_state();
    for locale in LOCALES {
        let m = state.i18n.get(locale);
        for project in &m.projects.items {
            let path = format!("/projects/{}", project.id);
            let page = Rendered::get(locale, &path).await;
            assert_eq!(page.description(), project.description, "{}", page.path);
            let url = format!("https://example.test{}", page.path);
            let crumbs = [
                (m.navigation.home.as_str(), ""),
                (m.projects.title.as_str(), "/projects"),
                (project.title.as_str(), path.as_str()),
            ];
            let mut expected = site_nodes(&state, locale, &m);
            expected.push(schema::web_page(
                &state,
                locale,
                &path,
                &project.title,
                &project.description,
                "WebPage",
            ));
            expected.push(schema::breadcrumb(&state, locale, &crumbs));
            expected.push(json!({
                "@context": "https://schema.org",
                "@type": "CreativeWork",
                "@id": format!("{url}#work"),
                "url": url,
                "name": project.title,
                "description": project.description,
                "image": format!("https://example.test{}", project.image),
                "dateCreated": project.date,
                "creator": { "@id": "https://example.test#person" },
                "keywords": project.technologies,
            }));
            assert_eq!(page.nodes(), expected, "{}", page.path);
        }
    }
}

#[tokio::test]
async fn the_person_knows_about_the_core_topics() {
    for (locale, topics) in [
        (
            "en-US",
            json!([
                "Java",
                "Rust",
                "Spring",
                "Quarkus",
                "platform architecture",
                "Kubernetes",
                "Google Cloud",
                "CI/CD",
                "GitHub Actions",
                "microservices",
                "observability",
                "security"
            ]),
        ),
        (
            "de-DE",
            json!([
                "Java",
                "Rust",
                "Spring",
                "Quarkus",
                "Plattformarchitektur",
                "Kubernetes",
                "Google Cloud",
                "CI/CD",
                "GitHub Actions",
                "Microservices",
                "Observability",
                "Security"
            ]),
        ),
    ] {
        let person = Rendered::get(locale, "").await.node("Person");
        assert_eq!(person["knowsAbout"], topics);
    }
}

#[tokio::test]
async fn the_about_description_is_not_taken_from_the_bio() {
    for locale in LOCALES {
        let bio = &live_state().i18n.get(locale).about.bio.content;
        let opening: String = bio.chars().take(40).collect();
        let about = Rendered::get(locale, "/about").await;
        assert!(!about.description().contains(&opening), "{locale}");
    }
}

#[tokio::test]
async fn the_home_description_is_the_site_description() {
    for (locale, description) in [
        (
            "en-US",
            "Senior Platform & Backend Engineer from Switzerland: reliable platforms for on-premises and cloud, and backend development with Java and Rust.",
        ),
        (
            "de-DE",
            "Senior Platform & Backend Engineer aus der Schweiz: zuverlässige Plattformen für On-Premises und Cloud sowie Backend-Entwicklung mit Java und Rust.",
        ),
    ] {
        assert_eq!(Rendered::get(locale, "").await.description(), description);
    }
}

#[tokio::test]
async fn no_page_carries_a_keywords_meta() {
    for page in Rendered::all().await {
        assert!(!page.body.contains(r#"name="keywords""#), "{}", page.path);
    }
}

#[tokio::test]
async fn headings_name_the_person() {
    for (locale, greeting) in [
        ("en-US", "Hi, I'm Niklas Tat."),
        ("de-DE", "Hi, ich bin Niklas Tat."),
    ] {
        let home = Rendered::get(locale, "").await;
        let heading = r#"<h1 tabindex="-1">Niklas <span>Tat</span></h1>"#;
        assert!(home.body.contains(heading), "{locale}");
        let basecamp = Rendered::get(locale, "/basecamp").await;
        assert!(basecamp.body.contains(greeting), "{locale}");
    }
}
