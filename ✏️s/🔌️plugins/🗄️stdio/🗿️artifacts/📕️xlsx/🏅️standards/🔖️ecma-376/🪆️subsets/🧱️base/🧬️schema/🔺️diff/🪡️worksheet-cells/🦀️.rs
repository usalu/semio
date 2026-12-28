//! 📍️ Sparse worksheet cell patches and exact reverse placement.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

#[path = "../../🧬️mutations/🔁️replace-cells/🦀️.rs"]
mod replace_cells;
pub use replace_cells::ReplaceCells;

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlDiff, XmlPatchView}, snapshot::XmlNode};
use xlsx_inferences::cell_address::{XlsxWorksheetAddress, worksheet_address_in_view};
use xlsx_model::snapshot::XlsxSnapshot;

#[path = "vacant.rs"]
mod vacant;
pub use vacant::{MAX_INSERTED_CELLS, VacantCellPatch, vacant_cell_patch};

#[path = "numeric.rs"]
mod numeric;
pub use numeric::{NumericCellPatch, NumericReplacement, numeric_cell_patch};

#[path = "replacement.rs"]
mod replacement;
pub use replacement::{ReplacementCellPatch, replacement_cell_patch};

#[path = "../../🧬️mutations/🧽️clear-cells/🦀️.rs"]
mod clear_mutation;
pub use clear_mutation::{ClearCell, ClearCells, ClearedCellsRestore};

#[path = "clear.rs"]
mod clear;
pub use clear::{ClearCellPatch, clear_cell_patch};

#[path = "rich-text.rs"]
mod rich_text;
pub use rich_text::replace_shared_string_text;

#[path = "pane.rs"]
mod pane;
pub use pane::{PaneEdit, PanePatch, PaneRestore, pane_view_revision, worksheet_pane_patch, worksheet_pane_restore};

fn after_address(snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, root: &XmlNode, patch: &XmlDiff) -> Result<XlsxWorksheetAddress, String> {
    let patch = patch.root.as_ref().ok_or("worksheet cell patch has no root")?;
    let view = XmlPatchView::new(root, patch).map_err(|error| error.to_string())?;
    worksheet_address_in_view(snapshot, &worksheet.part_path, &view, worksheet.node_path.clone())
}

#[cfg(test)]
#[path = "clear-test.rs"]
mod clear_test;
#[cfg(test)]
#[path = "pane-test.rs"]
mod pane_test;
