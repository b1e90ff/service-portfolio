use serde::{Deserialize, Deserializer};

use crate::i18n::{ExperienceItem, ProjectItem};

pub trait Dated {
    fn date(&self) -> &str;
}

impl Dated for ProjectItem {
    fn date(&self) -> &str {
        &self.date
    }
}

impl Dated for ExperienceItem {
    fn date(&self) -> &str {
        &self.start
    }
}

pub fn sort_newest_first<T: Dated>(items: &mut [T]) {
    items.sort_by(|a, b| b.date().cmp(a.date()));
}

pub fn newest_first<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Dated + Deserialize<'de>,
{
    let mut items = Vec::deserialize(deserializer)?;
    sort_newest_first(&mut items);
    Ok(items)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use serde_json::Value;

    use crate::fixtures;
    use crate::i18n::{I18N_DIR, Messages};

    #[test]
    fn projects_sort_descending_and_keep_catalogue_order_on_ties() {
        let m = fixtures::messages("en-US");
        let ids: Vec<&str> = m.projects.items.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["fx-new-a", "fx-new-b", "fx-mid", "fx-old"]);
    }

    #[test]
    fn stations_sort_descending_by_start() {
        let m = fixtures::messages("en-US");
        let companies: Vec<&str> = m
            .experience
            .items
            .iter()
            .map(|s| s.company.as_str())
            .collect();
        assert_eq!(companies, ["Gamma Ltd", "Beta Corp", "Alpha GmbH"]);
    }

    #[test]
    fn parsed_catalogue_is_sorted_whatever_its_order() {
        let raw = fs::read_to_string(Path::new(I18N_DIR).join("en-US.json")).unwrap();
        for reversed in [false, true] {
            let mut catalogue: Value = serde_json::from_str(&raw).unwrap();
            for list in ["projects", "experience"] {
                let items = catalogue[list]["items"].as_array_mut().unwrap();
                assert!(items.len() > 1);
                if reversed {
                    items.reverse();
                }
            }
            let m: Messages = serde_json::from_value(catalogue).unwrap();
            assert!(m.projects.items.is_sorted_by(|a, b| a.date >= b.date));
            assert!(m.experience.items.is_sorted_by(|a, b| a.start >= b.start));
        }
    }
}
