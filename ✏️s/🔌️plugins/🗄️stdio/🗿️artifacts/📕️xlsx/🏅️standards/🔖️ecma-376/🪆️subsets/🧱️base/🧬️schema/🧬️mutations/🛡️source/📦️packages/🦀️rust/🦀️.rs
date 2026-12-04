//! 🛡 Store worksheet location, revision and admitted scratch custody.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;

#[path = "../../../🧳️retained-insert/🛡️worksheet-authority/source-location.rs"]
mod source_location;
pub use source_location::*;

#[path = "../../../🧳️retained-insert/🛡️worksheet-authority/source-revision.rs"]
mod source_revision;
pub use source_revision::*;

#[path = "../../../🧳️retained-insert/🛡️worksheet-authority/source-revision-scratch.rs"]
mod source_revision_scratch;
pub(crate) use source_revision_scratch::*;

#[path = "../../../🧳️retained-insert/🛡️worksheet-authority/source-revision-controller.rs"]
mod source_revision_controller;
pub use source_revision_controller::*;
