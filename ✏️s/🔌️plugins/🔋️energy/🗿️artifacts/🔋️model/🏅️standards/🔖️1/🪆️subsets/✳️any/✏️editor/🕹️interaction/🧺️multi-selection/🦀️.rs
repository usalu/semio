//! 🧺️ The selected rows one edit reaches: those of one catalogue family, and the inspector heading that says so.

use crate::catalogue::{self, Family};
use crate::snapshot::state::EnergyModelView;
use semio_ui_locale::Locale;
use std::collections::HashSet;

/// 👯️ The ids of `selection` that address a row of `family`, in selection order and without repeats.
pub fn peers<'s>(view: &EnergyModelView<'_>, family: &Family, selection: &'s [String]) -> Vec<&'s str> {
    let prefix = match family.id_space.as_str() {
        "entity" => Some(""),
        "schedule" => Some("s"),
        _ => None,
    };
    let held: HashSet<u32> = prefix.map(|_| catalogue::ids(view, &family.family).collect()).unwrap_or_default();
    let mut seen = HashSet::new();
    selection
        .iter()
        .map(String::as_str)
        .filter(|id| match prefix {
            Some(prefix) => id.strip_prefix(prefix).and_then(|key| key.parse::<u32>().ok()).is_some_and(|key| held.contains(&key)),
            None => catalogue::resolve(view, id).is_some_and(|(other, _)| other.family == family.family),
        })
        .filter(|id| seen.insert(*id))
        .collect()
}

/// 🔡️ An English family label as it reads inside a sentence; an abbreviation keeps its capitals.
fn inside_sentence(label: &str) -> String {
    let mut letters = label.chars();
    match (letters.next(), letters.next()) {
        (Some(first), Some(second)) if second.is_lowercase() => format!("{}{}", first.to_lowercase(), &label[first.len_utf8()..]),
        _ => label.to_string(),
    }
}

/// 🏷️ What an edit in the inspector reaches when several rows are selected, `None` for a single row.
/// The family is that of the first selected id the model holds, the row the inspector shows.
pub fn heading(view: &EnergyModelView<'_>, selection: &[String], locale: Locale) -> Option<String> {
    let family = selection.iter().find_map(|id| catalogue::resolve(view, id)).map(|(family, _)| family)?;
    let same = peers(view, family, selection);
    let reached: HashSet<&str> = same.iter().copied().collect();
    if selection.iter().any(|id| !reached.contains(id.as_str()) && catalogue::resolve(view, id).is_some()) {
        return Some(match locale {
            Locale::De => format!("Nur Elemente vom Typ {} ändern sich", family.label.de),
            _ => format!("Only {} items change", inside_sentence(&family.label.en)),
        });
    }
    (same.len() > 1).then(|| match locale {
        Locale::De => format!("{} ausgewählt · Änderungen gelten für alle", same.len()),
        _ => format!("{} selected · edits apply to all", same.len()),
    })
}
