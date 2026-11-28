//! 🏊️ Sourcing viewer — the pool window: a read-only table of the full stock catalogue, built on the
//! framework `TableWindowKit` (contract §2.6) rather than a bespoke render — a plain flat catalogue
//! table is exactly what the kit's `TableView { columns, rows }` shape already covers, unlike the
//! sibling editor pool window's richer `TableCell`/filter-chrome/drag-source rendering, which is
//! editor-only interaction, not something a read-only viewer needs. MUST NOT import anything from the
//! sibling `editor` module (`policyViewerPurityBreaches`).

use crate::schema::domain::{SOURCING_OBJECT_GRANULARITY, SOURCING_ROWS_DOMAIN};
use crate::schema::{catalog_kind_name, catalog_module_label, catalog_typology_path, curated_count};
use crate::{stock_of, CurationSnapshot};
use semio_plugin::app::{TableView, TableWindowKit, WindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, WindowKindDefinition};

pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;

//#region 🔖️Definition
/// 🕹️ The framework table kit scoped to the `rows` interaction domain, so the pool's row picks, hover and the framework `copy` act on the same selection the editor's tables do.
pub fn definition() -> WindowKindDefinition {
    TableWindowKit::selectable_window_kind(SOURCING_ROWS_DOMAIN)
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🧱️ Every stock object kind as one flat row — name, module, typology, availability and the curated count read from the same document, localized in `locale`, string cells only (the framework `TableView` view-model has no typed-cell concept, a viewer renders nothing interactive per cell).
pub fn view_model(document: &CurationSnapshot, locale: semio_plugin::Locale) -> TableView {
    use semio_plugin::surface_name as pick;
    let rows = stock_of(document).iter().map(|kind| vec![catalog_kind_name(kind, locale), catalog_module_label(&kind.module_id, &kind.module_id, locale), catalog_typology_path(kind, locale), kind.availability.to_string(), curated_count(document, &kind.id).to_string()]).collect();
    TableView { columns: ["Name", "Module", "Typology", "Availability", "Curated"].iter().zip(["Name", "Modul", "Typologie", "Verfügbarkeit", "Kuratiert"]).map(|(en, de)| pick(locale, en, de).to_string()).collect(), rows }
}

/// 🎯️ The pool table with one row id per stock kind — the id the interaction selection and the clipboard address — and the rows of `selected_ids` painted selected.
pub fn render(document: &CurationSnapshot, selected_ids: &[String], locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let row_ids: Vec<String> = stock_of(document).into_iter().map(|kind| kind.id).collect();
    TableWindowKit::render_selectable(&view_model(document, locale), &row_ids, selected_ids, SOURCING_ROWS_DOMAIN, SOURCING_OBJECT_GRANULARITY, locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
