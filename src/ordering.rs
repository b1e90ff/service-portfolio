use crate::i18n::{Experience, ExperienceItem, ProjectItem, Projects};

impl Experience {
    pub fn newest_first(&self) -> Vec<&ExperienceItem> {
        newest_first(&self.items, |item| &item.start)
    }
}

impl Projects {
    pub fn newest_first(&self) -> Vec<&ProjectItem> {
        newest_first(&self.items, |item| &item.date)
    }
}

fn newest_first<T>(items: &[T], date: impl Fn(&T) -> &str) -> Vec<&T> {
    let mut ordered: Vec<&T> = items.iter().collect();
    ordered.sort_by(|a, b| date(b).cmp(date(a)));
    ordered
}

#[cfg(test)]
mod tests {
    use crate::fixtures;

    #[test]
    fn projects_sort_descending_and_keep_catalogue_order_on_ties() {
        let m = fixtures::messages("en-US");
        let ids: Vec<&str> = m
            .projects
            .newest_first()
            .iter()
            .map(|p| p.id.as_str())
            .collect();
        assert_eq!(ids, ["fx-new-a", "fx-new-b", "fx-mid", "fx-old"]);
    }

    #[test]
    fn stations_sort_descending_by_start() {
        let m = fixtures::messages("en-US");
        let companies: Vec<&str> = m
            .experience
            .newest_first()
            .iter()
            .map(|s| s.company.as_str())
            .collect();
        assert_eq!(companies, ["Gamma Ltd", "Beta Corp", "Alpha GmbH"]);
    }
}
