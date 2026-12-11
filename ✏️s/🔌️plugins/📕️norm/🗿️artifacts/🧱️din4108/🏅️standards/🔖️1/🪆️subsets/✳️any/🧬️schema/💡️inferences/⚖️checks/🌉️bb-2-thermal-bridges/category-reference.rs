//! 📐️ Category B detail references from questions 4–5 of the DIN committee interpretation.
//! @see https://www.din.de/resource/blob/826378/6be20ce57388ecde92be89c15b6e746e/auslegung-zu-din-4108-beiblatt-2-data.pdf#page=4

pub(super) enum Reference {
    Candidates(&'static str),
    Fallback(f64),
}

pub(super) fn reference(figure: &str, category_a_evidence: &str, no_correspondence: &str) -> Option<Reference> {
    if category_a_evidence.trim().is_empty() {
        return None;
    }
    let figure = figure.trim();
    let lookup = |rows: &'static str| {
        rows.lines().skip(1).filter_map(|row| row.split_once('\t')).find_map(|(id, value)| (id == figure).then_some(value))
    };
    if let Some(figures) = lookup(include_str!("category-b-correspondence.tsv")) {
        return Some(Reference::Candidates(figures));
    }
    if no_correspondence.trim().is_empty() {
        return None;
    }
    lookup(include_str!("category-b-fallback.tsv"))?.parse().ok().map(Reference::Fallback)
}
