//! 🧽 Retained SpreadsheetML numeric removal preparation.

pub use semio_s_artifact_stdio_xlsx_base_retained_inverse::{ReplacementDiffParts, StoreCellSource};

#[path = "../../remove-numeric.rs"] mod remove_numeric;
pub use remove_numeric::*;
#[path = "../../remove-frame.rs"] mod remove_frame;
pub use remove_frame::*;
#[path = "../../remove-revision.rs"] mod remove_revision;
pub use remove_revision::*;
#[path = "../../remove-inverse.rs"] mod remove_inverse;
pub use remove_inverse::*;
#[path = "../../remove-decision.rs"] mod remove_decision;
pub use remove_decision::*;

#[path = "../../remove-inverse-preparation.rs"] mod remove_inverse_preparation;
pub use remove_inverse_preparation::*;

#[path = "../../remove-source.rs"] mod remove_source;
pub use remove_source::*;

#[path = "../../remove-preparation.rs"] mod remove_preparation;
pub use remove_preparation::*;

#[path = "../../formula-guard.rs"] mod formula_guard;
pub use formula_guard::*;

use semio_s_artifact_stdio_xlsx_base_retained_insert::{SuccessorPatchDraft, SuccessorReferenceEdit};
