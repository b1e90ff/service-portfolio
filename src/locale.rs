use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};

use crate::i18n::Messages;
use crate::state::AppState;

#[derive(Clone)]
pub struct LocaleCtx {
    pub locale: String,
    pub messages: Arc<Messages>,
}

pub struct LocaleNotSupported;

impl IntoResponse for LocaleNotSupported {
    fn into_response(self) -> Response {
        axum::http::StatusCode::NOT_FOUND.into_response()
    }
}

impl FromRequestParts<AppState> for LocaleCtx {
    type Rejection = LocaleNotSupported;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let locale = parts
            .uri
            .path()
            .trim_start_matches('/')
            .split('/')
            .next()
            .unwrap_or("");

        if !state.i18n.has(locale) {
            return Err(LocaleNotSupported);
        }

        Ok(Self {
            locale: locale.to_string(),
            messages: state.i18n.get(locale),
        })
    }
}

pub fn alternate_links(state: &AppState, path: &str) -> Vec<(String, String)> {
    let base = &state.settings.base_url;
    let mut out = Vec::with_capacity(state.i18n.locales().len() + 1);
    for locale in state.i18n.locales() {
        out.push((locale.clone(), format!("{base}/{locale}{path}")));
    }
    out.push((
        "x-default".to_string(),
        format!("{base}/{}{path}", state.i18n.default_locale()),
    ));
    out
}

fn negotiate<'a>(locales: &'a [String], accept_language: &str) -> Option<&'a str> {
    let mut best: Option<(u16, &str)> = None;
    for entry in accept_language.split(',') {
        let Some((tag, weight)) = parse_entry(entry) else {
            continue;
        };
        if weight == 0 || best.is_some_and(|(top, _)| weight <= top) {
            continue;
        }
        if let Some(locale) = locales
            .iter()
            .find(|l| primary(l).eq_ignore_ascii_case(primary(tag)))
        {
            best = Some((weight, locale));
        }
    }
    best.map(|(_, locale)| locale)
}

fn primary(tag: &str) -> &str {
    tag.split('-').next().unwrap_or("")
}

fn parse_entry(entry: &str) -> Option<(&str, u16)> {
    let Some((tag, parameter)) = entry.split_once(';') else {
        return Some((entry.trim(), 1000));
    };
    let value = parameter
        .trim()
        .strip_prefix(['q', 'Q'])?
        .strip_prefix('=')?;
    Some((tag.trim(), parse_weight(value)?))
}

fn parse_weight(value: &str) -> Option<u16> {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > 3 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let thousandths: u16 = format!("{fraction:0<3}").parse().ok()?;
    match whole {
        "0" => Some(thousandths),
        "1" if thousandths == 0 => Some(1000),
        _ => None,
    }
}

fn accepted_languages(headers: &HeaderMap) -> String {
    headers
        .get_all(ACCEPT_LANGUAGE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn preferred_locale<'a>(state: &'a AppState, headers: &HeaderMap) -> &'a str {
    negotiate(state.i18n.locales(), &accepted_languages(headers))
        .unwrap_or_else(|| state.i18n.default_locale())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn locales() -> Vec<String> {
        ["en-US", "de-DE"].map(String::from).to_vec()
    }

    fn pick(header: &str) -> Option<String> {
        negotiate(&locales(), header).map(String::from)
    }

    #[test]
    fn picks_by_primary_subtag() {
        for (header, want) in [
            ("", None),
            ("de", Some("de-DE")),
            ("de-CH", Some("de-DE")),
            ("DE-ch", Some("de-DE")),
            ("en-GB", Some("en-US")),
            ("fr", None),
            ("den", None),
            ("*", None),
        ] {
            assert_eq!(pick(header).as_deref(), want, "{header:?}");
        }
    }

    #[test]
    fn weights_decide_and_ties_go_to_the_first() {
        for (header, want) in [
            ("fr, de;q=0.5", Some("de-DE")),
            ("en;q=0.5, de;q=0.9", Some("de-DE")),
            ("de, en", Some("de-DE")),
            ("en, de", Some("en-US")),
            ("de;q=0.9, en;q=0.5", Some("de-DE")),
            ("de, en;q=0.5", Some("de-DE")),
            ("en;q=0.9, de;q=1", Some("de-DE")),
            ("en;q=0.9, de;q=1.0", Some("de-DE")),
            ("de;q=0.5, en;q=0.45", Some("de-DE")),
            ("de;q=0.05, en;q=0.1", Some("en-US")),
            ("de;q=0", None),
            ("de;q=0.000, fr", None),
            (", ,de,", Some("de-DE")),
        ] {
            assert_eq!(pick(header).as_deref(), want, "{header:?}");
        }
    }

    #[test]
    fn whitespace_around_separators_is_ignored() {
        for header in [
            "de , en;q=0.5",
            "de ;q=0.5, en;q=0.1",
            "de; q=0.5, en;q=0.1",
            "de;q=0.5 , en;q=0.1",
            "\tde\t;\tq=0.5\t,en;q=0.1",
            " fr ,\tde ; q=0.5 ,\ten;q=0.4",
        ] {
            assert_eq!(pick(header).as_deref(), Some("de-DE"), "{header:?}");
        }
    }

    #[test]
    fn the_weight_parameter_is_case_insensitive() {
        assert_eq!(pick("de;Q=0.5, en;q=0.1").as_deref(), Some("de-DE"));
    }

    #[test]
    fn entries_outside_the_grammar_are_dropped() {
        for header in [
            "de;q=0.1;q=1, en;q=0.9",
            "de;q = 0.9, en;q=0.1",
            "de;q= 0.9, en;q=0.1",
            "de;level=1, en;q=0.5",
            "de;q=0.5;level=1, en;q=0.1",
            "de;q0.5, en;q=0.1",
        ] {
            assert_eq!(pick(header).as_deref(), Some("en-US"), "{header:?}");
        }
    }

    #[test]
    fn negotiation_follows_the_given_locale_list() {
        let french = ["fr-FR", "de-DE"].map(String::from);
        assert_eq!(negotiate(&french, "fr;q=0.9, de"), Some("de-DE"));
        assert_eq!(negotiate(&french, "fr-CH, de;q=0.5"), Some("fr-FR"));
        assert_eq!(negotiate(&french, "en"), None);
        let upper = ["FR-fr"].map(String::from);
        assert_eq!(negotiate(&upper, "fr"), Some("FR-fr"));
    }

    #[test]
    fn malformed_or_out_of_range_weights_drop_the_entry() {
        for header in [
            "de;q=abc, fr",
            "de;q=1.5",
            "de;q=2",
            "de;q=-1",
            "de;q=0.1234",
            "de;q=",
            "de;q=1.0001",
            "de;q=.5",
            "de;q=1.1",
            "de;q=1.001",
            "de;q=01",
            "de;q=0.+1",
            "de;x",
        ] {
            assert_eq!(pick(header), None, "{header:?}");
        }
        assert_eq!(pick("de;q=x, en;q=0.1"), Some("en-US".to_string()));
        assert_eq!(pick("de;q=1.000"), Some("de-DE".to_string()));
        assert_eq!(pick("de;q=0.5;q=x, en"), Some("en-US".to_string()));
    }

    #[test]
    fn a_long_header_is_read_to_its_end() {
        let header = format!("{}de;q=0.1", "fr;q=0.9, ".repeat(100_000));
        assert_eq!(pick(&header), Some("de-DE".to_string()));
    }

    #[test]
    fn header_lines_are_read_as_one_list_and_non_ascii_lines_are_skipped() {
        let mut headers = HeaderMap::new();
        headers.append("accept-language", "fr".parse().unwrap());
        headers.append("accept-language", "de;q=0.5".parse().unwrap());
        assert_eq!(accepted_languages(&headers), "fr,de;q=0.5");
        headers.append(
            "accept-language",
            HeaderValue::from_bytes(b"en;q=0.9\xff").unwrap(),
        );
        assert_eq!(accepted_languages(&headers), "fr,de;q=0.5");
    }
}
