use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum_client_ip::ClientIpSource;

use crate::config::Settings;
use crate::i18n::{ExperienceItem, I18N_DIR, I18n, Messages, ProjectItem, StationText};
use crate::ordering::sort_newest_first;
use crate::state::AppState;

const LOCALES: [&str; 2] = ["en-US", "de-DE"];

fn project(id: &str, date: &str, code_url: Option<&str>) -> ProjectItem {
    ProjectItem {
        id: id.into(),
        title: format!("Title {id}"),
        description: "Short".into(),
        extended_description: "Long".into(),
        technologies: Vec::new(),
        image: "/images/projects/fixture.webp".into(),
        live_url: None,
        code_url: code_url.map(Into::into),
        docs_url: None,
        status_label: "Live".into(),
        date: date.into(),
    }
}

fn station(company: &str, start: &str, period: &str) -> ExperienceItem {
    ExperienceItem {
        title: "Engineer".into(),
        company: company.into(),
        start: start.into(),
        period: period.into(),
        description: StationText::Text("Work".into()),
    }
}

pub fn messages(locale: &str) -> Messages {
    let raw = fs::read_to_string(Path::new(I18N_DIR).join(format!("{locale}.json"))).unwrap();
    let mut messages: Messages = serde_json::from_str(&raw).unwrap();
    let code = Some("https://example.test/code");
    messages.projects.items = vec![
        project("fx-mid", "2024-05-01", code),
        project("fx-new-a", "2026-01-10", code),
        project("fx-old", "2020-03-03", None),
        project("fx-new-b", "2026-01-10", code),
    ];
    messages.experience.items = vec![
        station("Beta Corp", "2018", "2018 - 2020"),
        station("Gamma Ltd", "2022", "2022 - Present"),
        station("Alpha GmbH", "2014", "from 2014 to 2017"),
    ];
    sort_newest_first(&mut messages.projects.items);
    sort_newest_first(&mut messages.experience.items);
    messages
}

pub fn settings() -> Settings {
    Settings {
        bind: "0.0.0.0:0".into(),
        base_url: "https://example.test".into(),
        default_locale: "en-US".into(),
        locales: LOCALES.map(String::from).to_vec(),
        client_ip_source: ClientIpSource::ConnectInfo,
        smtp: None,
    }
}

pub fn live_state() -> AppState {
    let settings = settings();
    let i18n = I18n::load(&settings.locales, &settings.default_locale).unwrap();
    AppState::new(settings, i18n)
}

pub fn state() -> AppState {
    let by_locale: HashMap<String, Arc<Messages>> = LOCALES
        .iter()
        .map(|locale| (locale.to_string(), Arc::new(messages(locale))))
        .collect();
    let i18n = I18n::from_messages(by_locale, "en-US");
    AppState::new(settings(), i18n)
}
