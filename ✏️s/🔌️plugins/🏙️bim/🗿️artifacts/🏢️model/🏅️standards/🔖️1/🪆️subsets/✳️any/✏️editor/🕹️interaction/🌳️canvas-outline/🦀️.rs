use std::collections::{BTreeSet, HashSet};
use std::fmt::Write;
use std::ops::Range;
use std::sync::Arc;

use semio_plugin::{DslValue, Locale, surface_name};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;

const PAGE_ROWS: usize = 64;
const ACTION: &str = "bimOutlinePage";

/// ♿️ Retains the unique selectable element identities for one drawn view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutlineIndex {
    ids: Arc<[String]>,
}

fn page_bounds(total: usize, offset: usize) -> Range<usize> {
    let start = if offset < total { offset / PAGE_ROWS * PAGE_ROWS } else { 0 };
    start..start.saturating_add(PAGE_ROWS).min(total)
}

fn text(value: impl Into<String>) -> DslValue { DslValue::String(value.into()) }

impl OutlineIndex {
    /// 🔎️ Retains authored scene elements and omits decoration, unknown IDs, and library entities.
    pub fn of<'a>(snapshot: &ModelSnapshot, ids: impl IntoIterator<Item = &'a str>) -> Self {
        let unique: BTreeSet<_> = ids.into_iter().filter(|id| !id.is_empty()).collect();
        Self { ids: unique.into_iter().filter(|id| kind_holding(snapshot, id).is_some_and(|entity| !entity.library)).map(str::to_owned).collect() }
    }

    /// 📄️ Serializes one page of current names and selections with the actual granularity of each target.
    pub fn page(&self, snapshot: &ModelSnapshot, labels: &BimLabels, label: &str, locale: Locale, anchor: &str, offset: usize, selected: &[String]) -> Option<DslValue> {
        let total = self.ids.len();
        if total == 0 { return None; }
        let range = page_bounds(total, offset);
        let visible = &self.ids[range.clone()];
        let selected: HashSet<_> = selected.iter().filter(|id| visible.binary_search(id).is_ok()).map(String::as_str).collect();
        let rows = visible.iter().map(|id| {
            let entity = kind_holding(snapshot, id).filter(|entity| !entity.library)?;
            let name = (entity.name)(snapshot, id).filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| format!("{} · {id}", (entity.label)(labels).as_str()));
            Some(DslValue::object([
                ("id".to_string(), text(id.as_str())),
                ("label".to_string(), text(name.chars().take(240).collect::<String>())),
                ("selected".to_string(), DslValue::Bool(selected.contains(id.as_str()))),
                ("granularity".to_string(), text(entity.kind)),
            ]))
        }).collect::<Option<Vec<_>>>()?;
        let edge = |at: Option<usize>| at.and_then(|index| self.ids.get(index)).map_or(DslValue::Null, |id| text(id.as_str()));
        let start = range.start + 1;
        let end = range.end;
        let summary = match locale {
            Locale::En => format!("{start}–{end} of {total}"),
            Locale::De => format!("{start}–{end} von {total}"),
        };
        let page = DslValue::object([
            ("action".to_string(), text(ACTION)),
            ("anchor".to_string(), text(anchor)),
            ("step".to_string(), DslValue::float(PAGE_ROWS as f64)),
            ("earlier".to_string(), text(surface_name(locale, "Previous page", "Vorherige Seite"))),
            ("later".to_string(), text(surface_name(locale, "Next page", "Nächste Seite"))),
        ]);
        Some(DslValue::object([
            ("mode".to_string(), text("mixed")),
            ("label".to_string(), text(label)),
            ("hint".to_string(), text(surface_name(locale, "Use arrow keys to browse and Enter to select", "Mit den Pfeiltasten navigieren und mit Eingabe auswählen"))),
            ("domainId".to_string(), text(super::BIM_ELEMENT_DOMAIN)),
            ("total".to_string(), DslValue::float(total as f64)),
            ("offset".to_string(), DslValue::float(range.start as f64)),
            ("rows".to_string(), DslValue::Array(rows)),
            ("before".to_string(), edge(range.start.checked_sub(1))),
            ("after".to_string(), edge(Some(range.end))),
            ("summary".to_string(), text(summary)),
            ("page".to_string(), page),
        ]))
    }
}

/// 🔖️ Identifies the current surface, authored view and full committed revision for a local cursor.
pub fn outline_anchor(surface: &str, view: &str, revision: Option<[u8; 32]>) -> String {
    let mut anchor = format!("{surface}:{view}:");
    if let Some(revision) = revision {
        for byte in revision { write!(&mut anchor, "{byte:02x}").expect("writing to a String is infallible"); }
    }
    anchor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_bounds_keep_exact_edges() {
        assert_eq!(page_bounds(0, 0), 0..0);
        assert_eq!(page_bounds(130, 64), 64..128);
        assert_eq!(page_bounds(130, 128), 128..130);
        assert_eq!(page_bounds(130, usize::MAX), 0..64);
    }

    #[test]
    fn cursor_anchor_uses_the_entire_revision() {
        let mut next = [0; 32];
        next[31] = 1;
        assert_ne!(outline_anchor("plan", "view", Some([0; 32])), outline_anchor("plan", "view", Some(next)));
        assert_ne!(outline_anchor("plan", "view", Some(next)), outline_anchor("section", "view", Some(next)));
    }
}
