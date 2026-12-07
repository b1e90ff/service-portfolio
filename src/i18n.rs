// The i18n catalogues mirror the JSON files 1:1, so the struct fields are
// driven by serde regardless of whether each one is currently bound in a
// view. We accept the dead-code warning at module scope rather than
// stripping fields and letting the JSON contract drift from the types.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::ordering;

pub const I18N_DIR: &str = "i18n";

#[derive(Debug, Clone)]
pub struct I18n {
    by_locale: HashMap<String, Arc<Messages>>,
    default_locale: String,
    locales: Vec<String>,
}

impl I18n {
    pub fn load(locales: &[String], default_locale: &str) -> Result<Self> {
        let mut by_locale = HashMap::with_capacity(locales.len());
        for locale in locales {
            let path = Path::new(I18N_DIR).join(format!("{locale}.json"));
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("read translation file {}", path.display()))?;
            let messages: Messages = serde_json::from_str(&raw)
                .with_context(|| format!("parse translation file {}", path.display()))?;
            by_locale.insert(locale.clone(), Arc::new(messages));
        }

        if !by_locale.contains_key(default_locale) {
            bail!("default locale {default_locale} not loaded");
        }

        Ok(Self {
            by_locale,
            default_locale: default_locale.to_string(),
            locales: locales.to_vec(),
        })
    }

    pub fn get(&self, locale: &str) -> Arc<Messages> {
        self.by_locale
            .get(locale)
            .cloned()
            .unwrap_or_else(|| self.by_locale[&self.default_locale].clone())
    }

    pub fn has(&self, locale: &str) -> bool {
        self.by_locale.contains_key(locale)
    }

    pub fn locales(&self) -> &[String] {
        &self.locales
    }

    pub fn default_locale(&self) -> &str {
        &self.default_locale
    }

    pub fn html_lang(locale: &str) -> &str {
        locale
    }

    pub fn og_locale(locale: &str) -> String {
        locale.replace('-', "_")
    }
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Messages {
    pub metadata: Metadata,
    pub navigation: Navigation,
    pub hero: Hero,
    pub about: About,
    pub skills: Skills,
    pub experience: Experience,
    pub projects: Projects,
    pub contact: Contact,
    pub footer: Footer,
    pub social: Social,
    pub impressum: Impressum,
    pub privacy: Privacy,
    #[serde(rename = "structuredData")]
    pub structured_data: StructuredData,
    pub notfound: NotFound,
    pub basecamp: Basecamp,
    pub world: World,
}

#[derive(Debug, Deserialize)]
pub struct Metadata {
    pub title: String,
    #[serde(rename = "titleTemplate")]
    pub title_template: String,
    pub description: String,
    pub titles: PageTitles,
    pub manifest: ManifestStrings,
}

#[derive(Debug, Deserialize)]
pub struct PageTitles {
    pub home: String,
    pub projects: String,
    pub about: String,
    pub experience: String,
    pub contact: String,
}

#[derive(Debug, Deserialize)]
pub struct ManifestStrings {
    pub name: String,
    #[serde(rename = "shortName")]
    pub short_name: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct Navigation {
    pub home: String,
    pub about: String,
    #[serde(rename = "skipToContent")]
    pub skip_to_content: String,
    #[serde(rename = "languageShort")]
    pub language_short: String,
}

#[derive(Debug, Deserialize)]
pub struct Hero {
    pub title: String,
    #[serde(rename = "pageTitle")]
    pub page_title: String,
    pub availability: String,
    pub description: String,
    #[serde(rename = "ctaProjects")]
    pub cta_projects: String,
    #[serde(rename = "ctaContact")]
    pub cta_contact: String,
    #[serde(rename = "currentlyAt")]
    pub currently_at: String,
    #[serde(rename = "openSource")]
    pub open_source: String,
    #[serde(rename = "currentEmployerUrl")]
    pub current_employer_url: String,
    pub location: String,
}

#[derive(Debug, Deserialize)]
pub struct About {
    #[serde(rename = "aboutTitle")]
    pub about_title: String,
    pub description: String,
    pub avatar: Avatar,
    pub bio: Bio,
    pub approach: Approach,
    pub interests: Interests,
}

#[derive(Debug, Deserialize)]
pub struct Avatar {
    pub image: String,
    pub alt: String,
}

#[derive(Debug, Deserialize)]
pub struct Bio {
    pub title: String,
    pub content: String,
    pub highlights: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Approach {
    pub title: String,
    pub content: String,
    pub principles: Vec<Principle>,
}

#[derive(Debug, Deserialize)]
pub struct Principle {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct Interests {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct Skills {
    pub title: String,
    pub more: String,
    pub categories: Vec<SkillCategory>,
}

#[derive(Debug, Deserialize)]
pub struct SkillCategory {
    pub name: String,
    pub skills: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Experience {
    pub title: String,
    pub heading: String,
    #[serde(rename = "rolesTitle")]
    pub roles_title: String,
    pub description: String,
    #[serde(deserialize_with = "ordering::newest_first")]
    pub items: Vec<ExperienceItem>,
}

#[derive(Debug, Deserialize)]
pub struct ExperienceItem {
    pub title: String,
    pub company: String,
    pub start: String,
    pub period: String,
    pub description: StationText,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum StationText {
    Text(String),
    Parts(Vec<StationPart>),
}

#[derive(Debug, Deserialize)]
pub struct StationPart {
    pub label: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct Projects {
    pub title: String,
    pub heading: String,
    pub description: String,
    #[serde(rename = "viewLive")]
    pub view_live: String,
    #[serde(rename = "viewCode")]
    pub view_code: String,
    #[serde(rename = "viewDocs")]
    pub view_docs: String,
    #[serde(rename = "viewDetails")]
    pub view_details: String,
    #[serde(rename = "backToProjects")]
    pub back_to_projects: String,
    #[serde(rename = "technologiesTitle")]
    pub technologies_title: String,
    #[serde(deserialize_with = "ordering::newest_first")]
    pub items: Vec<ProjectItem>,
}

#[derive(Debug, Deserialize)]
pub struct ProjectItem {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(rename = "extendedDescription")]
    pub extended_description: String,
    #[serde(default)]
    pub technologies: Vec<String>,
    pub image: String,
    #[serde(rename = "liveUrl", default)]
    pub live_url: Option<String>,
    #[serde(rename = "codeUrl", default)]
    pub code_url: Option<String>,
    #[serde(rename = "docsUrl", default)]
    pub docs_url: Option<String>,
    #[serde(rename = "statusLabel")]
    pub status_label: String,
    pub date: String,
}

#[derive(Debug, Deserialize)]
pub struct Contact {
    pub title: String,
    pub heading: String,
    pub description: String,
    pub intro: String,
    #[serde(rename = "channelHeading")]
    pub channel_heading: String,
    pub form: ContactForm,
}

#[derive(Debug, Deserialize)]
pub struct ContactForm {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub message: String,
    pub send: String,
    pub sending: String,
    pub success: String,
    pub error: String,
}

#[derive(Debug, Deserialize)]
pub struct Footer {
    pub impressum: String,
    pub privacy: String,
    pub copyright: String,
}

#[derive(Debug, Deserialize)]
pub struct Social {
    pub email: SocialLink,
    pub imessage: SocialLink,
    pub github: SocialLink,
    pub linkedin: SocialLink,
}

#[derive(Debug, Deserialize)]
pub struct SocialLink {
    pub href: String,
    pub label: String,
}

#[derive(Debug, Deserialize)]
pub struct Impressum {
    pub title: String,
    pub description: String,
    pub sections: Vec<ImpressumSection>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ImpressumSection {
    Contact { title: String, lines: Vec<String> },
    Text { title: String, content: String },
}

#[derive(Debug, Deserialize)]
pub struct Privacy {
    pub title: String,
    pub description: String,
    pub sections: Vec<PrivacySection>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PrivacySection {
    Subsection {
        title: String,
        subsections: Vec<PrivacySubsection>,
    },
    Text {
        title: String,
        content: String,
    },
    TextList {
        title: String,
        content: String,
        items: Vec<String>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PrivacySubsection {
    Text {
        title: String,
        content: String,
    },
    TextList {
        title: String,
        content: String,
        items: Vec<String>,
    },
}

#[derive(Debug, Deserialize)]
pub struct StructuredData {
    pub person: StructuredPerson,
    pub website: StructuredSite,
    pub portfolio: StructuredPortfolio,
}

#[derive(Debug, Deserialize)]
pub struct StructuredPerson {
    pub name: String,
    #[serde(rename = "jobTitle")]
    pub job_title: String,
    pub description: String,
    pub image: String,
    #[serde(rename = "sameAs", default)]
    pub same_as: Vec<String>,
    #[serde(rename = "knowsAbout")]
    pub knows_about: Vec<String>,
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct StructuredSite {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct StructuredPortfolio {
    pub name: String,
    pub description: String,
    #[serde(rename = "dateCreated")]
    pub date_created: String,
    pub genre: String,
    #[serde(default)]
    pub about: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct NotFound {
    pub eyebrow: String,
    pub title: String,
    pub message: String,
    pub back: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Basecamp {
    pub page_title: String,
    pub description: String,
    pub focus_title: String,
    pub focus: Vec<Principle>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub scene_label: String,
    pub intro: String,
    pub loading: String,
    pub dock_label: String,
    pub overview: String,
    pub land: String,
    pub close: String,
    pub collapse: String,
    pub expand: String,
    pub language_label: String,
    pub mood_label: String,
    pub moods: Moods,
    pub islands: Islands,
}

#[derive(Debug, Deserialize)]
pub struct Moods {
    pub dusk: String,
    pub night: String,
    pub aurora: String,
    pub peach: String,
    pub day: String,
}

impl Moods {
    pub fn label(&self, key: &str) -> Option<&str> {
        let label = match key {
            "dusk" => &self.dusk,
            "night" => &self.night,
            "aurora" => &self.aurora,
            "peach" => &self.peach,
            "day" => &self.day,
            _ => return None,
        };
        Some(label)
    }
}

#[derive(Debug, Deserialize)]
pub struct Islands {
    pub basecamp: IslandCopy,
    pub projects: IslandCopy,
    pub about: IslandCopy,
    pub experience: IslandCopy,
    pub contact: IslandCopy,
}

#[derive(Debug, Deserialize)]
pub struct IslandCopy {
    pub label: String,
    pub meta: String,
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use axum::http::Uri;
    use jiff::civil::Date;

    use super::*;

    impl I18n {
        pub(crate) fn from_messages(
            by_locale: HashMap<String, Arc<Messages>>,
            default_locale: &str,
        ) -> Self {
            Self {
                locales: by_locale.keys().cloned().collect(),
                by_locale,
                default_locale: default_locale.into(),
            }
        }
    }

    #[test]
    fn loads_all_configured_locales() {
        let i18n = I18n::load(&["en-US".to_string(), "de-DE".to_string()], "en-US")
            .expect("translations should load");
        assert_eq!(i18n.locales().len(), 2);
        assert!(i18n.has("en-US"));
        assert!(i18n.has("de-DE"));
    }

    #[test]
    fn unknown_locale_falls_back_to_default() {
        let i18n = I18n::load(&["en-US".to_string()], "en-US").unwrap();
        let m = i18n.get("xx-XX");
        assert!(!m.navigation.home.is_empty());
    }

    #[test]
    fn skill_groups_hold_distinct_skills() {
        let i18n = I18n::load(&["en-US".to_string()], "en-US").unwrap();
        let categories = &i18n.get("en-US").skills.categories;
        assert!(!categories.is_empty());
        assert!(categories.iter().all(|c| !c.skills.is_empty()));
        let skills: Vec<&String> = categories.iter().flat_map(|c| &c.skills).collect();
        let unique: HashSet<&String> = skills.iter().copied().collect();
        assert_eq!(unique.len(), skills.len(), "a skill appears in two groups");
    }

    #[test]
    fn og_locale_uses_underscore() {
        assert_eq!(I18n::og_locale("en-US"), "en_US");
        assert_eq!(I18n::og_locale("de-DE"), "de_DE");
    }

    #[test]
    fn missing_default_locale_is_rejected() {
        let result = I18n::load(&["en-US".to_string()], "fr-FR");
        assert!(result.is_err());
    }

    #[test]
    fn en_us_catalogue_has_all_pages() {
        let i18n = I18n::load(&["en-US".to_string()], "en-US").unwrap();
        let m = i18n.get("en-US");
        assert!(!m.hero.title.is_empty());
        assert!(!m.about.bio.content.is_empty());
        assert!(!m.projects.items.is_empty());
        assert!(!m.contact.form.send.is_empty());
        assert!(!m.privacy.sections.is_empty());
        assert!(!m.impressum.sections.is_empty());
    }

    fn load_both() -> Vec<Arc<Messages>> {
        let locales = ["en-US", "de-DE"].map(String::from);
        let i18n = I18n::load(&locales, "en-US").unwrap();
        locales.iter().map(|l| i18n.get(l)).collect()
    }

    #[test]
    fn catalogue_values_agree_across_locales() {
        let all = load_both();
        let project_key = |p: &ProjectItem| {
            let urls = (&p.live_url, &p.code_url, &p.docs_url);
            (
                p.id.clone(),
                p.date.clone(),
                p.image.clone(),
                format!("{urls:?}"),
            )
        };
        let projects: Vec<Vec<_>> = all
            .iter()
            .map(|m| m.projects.items.iter().map(project_key).collect())
            .collect();
        let starts: Vec<Vec<&str>> = all
            .iter()
            .map(|m| {
                m.experience
                    .items
                    .iter()
                    .map(|s| s.start.as_str())
                    .collect()
            })
            .collect();
        assert!(projects.windows(2).all(|w| w[0] == w[1]));
        assert!(starts.windows(2).all(|w| w[0] == w[1]));
    }

    #[test]
    fn catalogue_values_are_well_formed() {
        for m in load_both() {
            let mut seen = HashSet::new();
            for p in &m.projects.items {
                assert!(!p.id.is_empty());
                assert!(
                    p.id.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                    "{}",
                    p.id
                );
                assert!(seen.insert(p.id.as_str()), "duplicate {}", p.id);
                let remote_image = p.image.starts_with("http").then_some(&p.image);
                for url in [&p.live_url, &p.code_url, &p.docs_url]
                    .into_iter()
                    .flatten()
                    .chain(remote_image)
                {
                    let uri: Uri = url.parse().unwrap();
                    assert_eq!(uri.scheme_str(), Some("https"), "{url}");
                    assert!(uri.host().is_some_and(|host| !host.is_empty()), "{url}");
                }
                let date: Date = p.date.parse().unwrap();
                assert_eq!(date.to_string(), p.date, "{}", p.id);
                if remote_image.is_none() {
                    assert!(p.image.starts_with("/images/"), "{}", p.image);
                    let file = Path::new("public").join(p.image.trim_start_matches('/'));
                    assert!(file.is_file(), "{}", file.display());
                }
            }
            assert!(!m.experience.items.is_empty());
            for s in &m.experience.items {
                assert!(s.start.len() == 4 && s.start.bytes().all(|b| b.is_ascii_digit()));
                assert!(s.period.starts_with(&s.start), "{}", s.company);
            }
        }
    }

    const BANNED: [&str; 11] = [
        "\u{2013}",
        "\u{2014}",
        "ß",
        "zeitnah",
        "promptly",
        "shortly",
        "security by design",
        "pragmatisch und analytisch",
        "pragmatic and analytical",
        "remote-arbeit",
        "productive remote work",
    ];

    fn title_words(text: &str) -> String {
        text.replace("plattform", "platform")
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !matches!(*w, "" | "and" | "und" | "sowie"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn is_banned(text: &str) -> bool {
        let text = text.to_lowercase();
        let words = title_words(&text);
        let count = |needle: &str| text.matches(needle).count();
        BANNED.iter().any(|b| text.contains(b))
            || words.contains("backend platform engineer")
            || words.contains("platform backend engineering")
            || count("platform & backend engineer") > count("senior platform & backend engineer")
    }

    #[test]
    fn old_title_order_is_banned_with_any_separator() {
        for text in [
            "Senior Backend & Platform Engineer",
            "Backend and Platform Engineer",
            "Backend- und Plattform-Engineer",
            "Backend sowie Platform Engineer",
            "backend/platform engineer",
            "Backend+Platform Engineer",
            "Backend, Platform Engineer",
            "Backend\u{2010}Platform\u{a0}Engineer",
            "BACKEND & PLATFORM ENGINEERING",
            "Senior Platform & Backend Engineering",
            "Platform & Backend Engineer",
        ] {
            assert!(is_banned(text), "{text}");
        }
        for text in [
            "Senior Platform & Backend Engineer",
            "als Platform- und Backend Engineer",
            "as a platform and backend engineer",
        ] {
            assert!(!is_banned(text), "{text}");
        }
    }

    #[test]
    fn catalogue_texts_hold_no_banned_wording() {
        fn banned(value: &serde_json::Value, path: &str, found: &mut Vec<String>) {
            match value {
                serde_json::Value::String(s) if is_banned(s) => {
                    found.push(path.to_string());
                }
                serde_json::Value::Array(items) => {
                    for (i, item) in items.iter().enumerate() {
                        banned(item, &format!("{path}[{i}]"), found);
                    }
                }
                serde_json::Value::Object(map) => {
                    for (key, item) in map {
                        banned(item, &format!("{path}.{key}"), found);
                    }
                }
                _ => {}
            }
        }
        for locale in ["en-US", "de-DE"] {
            let raw = fs::read_to_string(Path::new(I18N_DIR).join(format!("{locale}.json")));
            let mut catalogue: serde_json::Value = serde_json::from_str(&raw.unwrap()).unwrap();
            let root = catalogue.as_object_mut().unwrap();
            root.remove("impressum");
            root.remove("privacy");
            let mut found = Vec::new();
            banned(&catalogue, locale, &mut found);
            assert!(found.is_empty(), "{found:?}");
        }
    }

    #[test]
    fn current_station_is_split_into_labelled_parts() {
        let expected = [
            (
                "de-DE",
                [
                    (
                        "Plattform",
                        &[
                            "Architektur, Skalierung und Betrieb",
                            "auf eigenen Servern",
                            "von GitLab zu GitHub, CI/CD mit GitHub Actions, Build- und Release-Automatisierung,",
                        ][..],
                    ),
                    (
                        "Backend",
                        &["Spring und Quarkus im Team", "hin zu Microservices."],
                    ),
                    (
                        "Security",
                        &["Schutz vor DDoS", "Härtung", "Identitäten und Zugriffe"],
                    ),
                    ("IT", &["Verantwortung für"]),
                ],
            ),
            (
                "en-US",
                [
                    (
                        "Platform",
                        &[
                            "Architecture, scaling and operation",
                            "on our own servers",
                            "from GitLab to GitHub, CI/CD with GitHub Actions, build and release automation,",
                        ][..],
                    ),
                    (
                        "Backend",
                        &[
                            "Spring and Quarkus as part of a team",
                            "towards microservices.",
                        ],
                    ),
                    (
                        "Security",
                        &[
                            "protecting against DDoS",
                            "hardening",
                            "identities and access",
                        ],
                    ),
                    ("IT", &["Responsible for"]),
                ],
            ),
        ];
        let i18n = I18n::load(&expected.map(|(l, _)| l.to_string()), "en-US").unwrap();
        for (locale, expected_parts) in expected {
            let items = &i18n.get(locale).experience.items;
            let StationText::Parts(parts) = &items[0].description else {
                panic!("{locale}: the current station has no parts");
            };
            assert_eq!(parts.len(), expected_parts.len(), "{locale}");
            for (part, (label, phrases)) in parts.iter().zip(expected_parts) {
                assert_eq!(part.label, label, "{locale}");
                for phrase in phrases {
                    assert!(part.text.contains(phrase), "{locale} {label}: {phrase}");
                }
                for dropped in ["Entra", "IAM", "onolith"] {
                    assert!(!part.text.contains(dropped), "{locale} {label}: {dropped}");
                }
            }
            for other in &items[1..] {
                assert!(matches!(&other.description, StationText::Text(t) if !t.is_empty()));
            }
        }
    }

    #[test]
    fn private_repository_has_no_code_link() {
        for m in load_both() {
            let p = m.projects.items.iter().find(|p| p.id == "lib-helm-charts");
            assert!(p.unwrap().code_url.is_none());
        }
    }
}
