//! 🧳️ Retained SpreadsheetML scalar insertion source proofs.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use xlsx_inferences::cell_address;

#[path = "../../🦀️.rs"]
mod component;
pub use component::*;

#[path = "../../🧩️typed-diff/🦀️.rs"]
mod typed_diff;
pub use typed_diff::*;

#[path = "../../💾️diff-backing/🦀️.rs"]
mod diff_backing;
pub use diff_backing::*;

#[path = "../../🧵️path-source/🦀️.rs"]
mod path_source;
pub use path_source::*;

#[path = "../../🧵️node-source/🦀️.rs"]
mod node_source;
pub use node_source::*;

#[path = "../../🔢️numeric-text/🦀️.rs"]
mod numeric_text;
pub use numeric_text::*;

#[path = "../../🧭️scalar-address/🦀️.rs"]
mod scalar_address;
pub use scalar_address::*;

#[path = "../../🔢️numeric-cell/🦀️.rs"]
mod numeric_cell;
pub use numeric_cell::*;

#[path = "../../💾️cell-backing/🦀️.rs"]
mod cell_backing;
pub use cell_backing::*;

#[path = "../../🔤️cell-lexeme/🦀️.rs"]
mod cell_lexeme;
pub use cell_lexeme::*;

#[path = "../../🧱️row-source/🦀️.rs"]
mod row_source;
pub use row_source::*;

#[path = "../../🛡️worksheet-authority/🦀️.rs"]
mod worksheet_authority;
pub use worksheet_authority::*;

#[path = "../../↩️inverse-revision/🦀️.rs"]
mod inverse_revision;
pub use inverse_revision::*;

#[path = "../../💾️inverse-backing/🦀️.rs"]
mod inverse_backing;
pub use inverse_backing::*;

#[path = "../../🔢️numeric-stage/🦀️.rs"]
mod numeric_stage;
pub use numeric_stage::*;

#[path = "../../📤️numeric-decision/🦀️.rs"]
mod numeric_decision;
pub use numeric_decision::*;

#[path = "../../🪪️numeric-selection/🦀️.rs"]
mod numeric_selection;
pub use numeric_selection::*;




#[path = "../../♻️numeric-close.rs"]
mod numeric_close;
pub use numeric_close::*;


#[path = "../../🧳️numeric-preparation.rs"]
mod numeric_preparation;
pub use numeric_preparation::*;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_authority::*;

#[path = "../../🧷️successor-patch.rs"] mod successor_patch;
pub use successor_patch::{SuccessorPatchDraft, SuccessorReferenceEdit};
