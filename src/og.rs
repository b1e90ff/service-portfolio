use std::sync::Arc;

use anyhow::{Context, Result};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::fontdb;
use resvg::usvg::{Options, Tree};

use crate::i18n::Messages;

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 630;

const INTER_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

const DESCRIPTION_WIDTH: f32 = 1072.0;
const DESCRIPTION_SIZE: u32 = 26;
const DESCRIPTION_LINES: usize = 3;
const DESCRIPTION_TOP: u32 = 468;
const DESCRIPTION_STEP: u32 = 36;

pub fn render_png(locale: &str, m: &Messages) -> Result<Vec<u8>> {
    let options = options();
    let svg = build_svg(locale, m, &options)?;
    let tree = Tree::from_str(&svg, &options).context("parse generated svg")?;
    let mut pixmap = Pixmap::new(WIDTH, HEIGHT).context("allocate pixmap")?;
    resvg::render(&tree, Transform::default(), &mut pixmap.as_mut());
    pixmap.encode_png().context("encode png")
}

fn options() -> Options<'static> {
    let mut db = fontdb::Database::new();
    db.load_font_data(INTER_BOLD.to_vec());
    db.load_font_data(INTER_REGULAR.to_vec());
    Options {
        fontdb: Arc::new(db),
        font_family: "Inter".to_string(),
        ..Default::default()
    }
}

fn build_svg(locale: &str, m: &Messages, options: &Options) -> Result<String> {
    let job_title = xml_escape(&m.structured_data.person.job_title);
    let name = xml_escape(&m.structured_data.person.name);
    let fits = |line: &str| Ok(text_width(line, options)? <= DESCRIPTION_WIDTH);
    let description: String = wrap(&m.metadata.description, DESCRIPTION_LINES, fits)?
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let y = DESCRIPTION_TOP + i as u32 * DESCRIPTION_STEP;
            format!(
                r#"<text x="64" y="{y}" font-size="{DESCRIPTION_SIZE}" font-weight="400" fill="rgba(245,245,247,0.74)">{}</text>"#,
                xml_escape(line)
            )
        })
        .collect();
    let host = xml_escape(domain_from_email(&m.structured_data.person.email));
    let locale_label = xml_escape(locale);

    Ok(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630" width="1200" height="630">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0a0a0f"/>
      <stop offset="50%" stop-color="#14141d"/>
      <stop offset="100%" stop-color="#1a1625"/>
    </linearGradient>
    <linearGradient id="accent" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#d4a44a"/>
      <stop offset="50%" stop-color="#e9c46a"/>
      <stop offset="100%" stop-color="#fcefc8"/>
    </linearGradient>
  </defs>

  <rect width="1200" height="630" fill="url(#bg)"/>

  <g opacity="0.05" fill="#e9c46a">
    <circle cx="0" cy="0" r="320"/>
    <circle cx="1200" cy="630" r="280"/>
  </g>

  <g font-family="Inter, sans-serif" fill="#fafafa">
    <text x="64" y="92" font-size="22" font-weight="700" letter-spacing="0.5">tat.systems</text>

    <text x="64" y="280" font-size="22" font-weight="600" letter-spacing="3" fill="#e9c46a" text-transform="uppercase">{job_title}</text>

    <text x="60" y="400" font-size="92" font-weight="700" letter-spacing="-3" fill="url(#accent)">{name}</text>

    {description}

    <text x="1136" y="572" font-size="18" font-weight="500" fill="rgba(245,245,247,0.50)" text-anchor="end" letter-spacing="0.5">{host} · {locale_label}</text>
  </g>
</svg>"##
    ))
}

fn text_width(text: &str, options: &Options) -> Result<f32> {
    let text = xml_escape(text);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><text font-family="Inter" font-size="{DESCRIPTION_SIZE}" font-weight="400">{text}</text></svg>"#
    );
    let tree = Tree::from_str(&svg, options).context("measure description")?;
    let bounds = tree.root().abs_bounding_box();
    Ok(bounds.map_or(0.0, |b| b.right()))
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

fn wrap(text: &str, max_lines: usize, fits: impl Fn(&str) -> Result<bool>) -> Result<Vec<String>> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(line) = lines.last_mut() {
            let longer = format!("{line} {word}");
            if fits(&longer)? {
                *line = longer;
                continue;
            }
        }
        if lines.len() == max_lines {
            shorten(&mut lines[max_lines - 1], fits)?;
            break;
        }
        lines.push(word.to_string());
    }
    Ok(lines)
}

fn shorten(line: &mut String, fits: impl Fn(&str) -> Result<bool>) -> Result<()> {
    while !fits(&format!("{line}…"))? {
        match line.rfind(' ') {
            Some(at) => line.truncate(at),
            None => break,
        }
    }
    line.push('…');
    Ok(())
}

fn domain_from_email(email: &str) -> &str {
    email.rsplit_once('@').map(|(_, d)| d).unwrap_or(email)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::I18n;

    fn fixture_messages() -> Arc<Messages> {
        let i18n = I18n::load(&["en-US".to_string()], "en-US").unwrap();
        i18n.get("en-US")
    }

    fn card(locale: &str, m: &Messages) -> String {
        build_svg(locale, m, &options()).unwrap()
    }

    fn wrap_at(text: &str, width: usize, max_lines: usize) -> Vec<String> {
        wrap(text, max_lines, |line| Ok(line.chars().count() <= width)).unwrap()
    }

    #[test]
    fn renders_png_with_expected_dimensions() {
        let m = fixture_messages();
        let bytes = render_png("en-US", &m).expect("render must succeed");
        assert!(bytes.starts_with(b"\x89PNG"));
        let png = image_dimensions_from_png(&bytes);
        assert_eq!(png, (WIDTH, HEIGHT));
    }

    fn image_dimensions_from_png(bytes: &[u8]) -> (u32, u32) {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        (w, h)
    }

    #[test]
    fn xml_escape_handles_specials() {
        assert_eq!(xml_escape("a & b <c>"), "a &amp; b &lt;c&gt;");
    }

    #[test]
    fn wrap_breaks_at_word_boundaries() {
        let lines = wrap_at("hello world how are you", 11, 3);
        assert_eq!(lines, ["hello world", "how are you"]);
    }

    #[test]
    fn wrap_cuts_the_last_line_with_an_ellipsis() {
        let lines = wrap_at("one two three four five six", 9, 2);
        assert_eq!(lines, ["one two", "three…"]);
        let full = wrap_at("one two three six seven", 9, 2);
        assert_eq!(full, ["one two", "three…"]);
    }

    #[test]
    fn wrap_splits_a_line_one_character_too_long() {
        assert_eq!(wrap_at("hello world", 10, 3), ["hello", "world"]);
    }

    #[test]
    fn wrap_keeps_text_that_fills_every_line() {
        let lines = wrap_at("hello world how are you", 11, 2);
        assert_eq!(lines, ["hello world", "how are you"]);
    }

    #[test]
    fn description_lines_follow_each_other() {
        let m = fixture_messages();
        let svg = card("en-US", &m);
        assert!(svg.contains(r#"<text x="64" y="468""#));
        assert!(svg.contains(r#"<text x="64" y="504""#));
    }

    #[test]
    fn wrap_keeps_a_single_word_wider_than_the_line() {
        let lines = wrap_at("abcdefghijkl mnopqrstuvwx yz", 5, 2);
        assert_eq!(lines, ["abcdefghijkl", "mnopqrstuvwx…"]);
    }

    #[test]
    fn site_descriptions_fill_two_lines_unshortened() {
        for locale in ["en-US", "de-DE"] {
            let m = crate::fixtures::messages(locale);
            let svg = card(locale, &m);
            let lines: Vec<&str> = svg
                .split(r#"font-size="26""#)
                .skip(1)
                .map(|part| part.split(['>', '<']).nth(1).unwrap())
                .collect();
            assert_eq!(lines.len(), 2, "{locale}");
            assert_eq!(lines.join(" "), xml_escape(&m.metadata.description));
        }
    }

    #[test]
    fn a_long_description_takes_three_lines_of_the_card() {
        let mut m = crate::fixtures::messages("en-US");
        m.metadata.description = "word ".repeat(200);
        let svg = card("en-US", &m);
        assert_eq!(svg.matches(r#"font-size="26""#).count(), 3);
        assert_eq!(svg.matches('…').count(), 1);
    }

    #[test]
    fn card_text_stays_inside_the_card() {
        for locale in ["en-US", "de-DE"] {
            assert_text_inside_the_card(locale, &crate::fixtures::messages(locale));
        }
    }

    #[test]
    fn long_descriptions_stay_inside_the_card() {
        for words in [
            "Wartungsmanagement Wirkungsmessung Weiterentwicklung Wissensmanagement ",
            "GOOGLE CLOUD & KUBERNETES WORKLOADS ",
            "WWW MMM ",
            "i ",
        ] {
            let mut m = crate::fixtures::messages("de-DE");
            m.metadata.description = words.repeat(400);
            assert_text_inside_the_card("de-DE", &m);
        }
    }

    fn assert_text_inside_the_card(locale: &str, m: &Messages) {
        let svg = card(locale, m);
        let tree = Tree::from_str(&svg, &options()).unwrap();
        let mut texts = Vec::new();
        collect_text_boxes(tree.root(), &mut texts);
        assert!(texts.len() >= 5, "{locale}: {} text nodes", texts.len());
        for b in texts {
            assert!(
                b.left() >= 0.0 && b.right() <= WIDTH as f32 - 64.0,
                "{locale}: {b:?}"
            );
            assert!(
                b.top() >= 0.0 && b.bottom() <= HEIGHT as f32 - 24.0,
                "{locale}: {b:?}"
            );
        }
    }

    fn collect_text_boxes(group: &resvg::usvg::Group, out: &mut Vec<resvg::usvg::Rect>) {
        for node in group.children() {
            match node {
                resvg::usvg::Node::Group(g) => collect_text_boxes(g, out),
                resvg::usvg::Node::Text(t) => out.push(t.abs_bounding_box()),
                _ => {}
            }
        }
    }

    #[test]
    fn card_does_not_name_a_page() {
        let m = fixture_messages();
        let svg = card("en-US", &m);
        assert!(!svg.contains(&m.hero.page_title));
    }

    #[test]
    fn domain_extracted() {
        assert_eq!(domain_from_email("a@example.com"), "example.com");
        assert_eq!(domain_from_email("invalid"), "invalid");
    }
}
