//! 📍️ Sparse worksheet patches and their exact inverses.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlDiff, XmlPatchView}, snapshot::XmlNode};
use xlsx_model::snapshot::XlsxSnapshot;

#[path = "pane.rs"]
mod pane;
pub use pane::{PaneEdit, PanePatch, PaneRestore, pane_view_revision, worksheet_pane_patch, worksheet_pane_restore};

#[cfg(test)]
#[path = "pane-test.rs"]
mod pane_test;
