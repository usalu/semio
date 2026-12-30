//! ✍️ Native retained execution for a released IFC property or quantity template.

pub use semio_s_artifact_stdio_ifc4x3_templates::application::{APPLY_TEMPLATE_ACTION, APPLICATION_SCHEMA, COMMAND_SCHEMA, IfcTemplateApplication, IfcTemplateError, IfcTemplateForm, IfcTemplateIdentity, IfcTemplatePerformance, IfcTemplateQuantityKind, IfcTemplateSelection, MAXIMUM_ENTRIES, MAXIMUM_IDENTITIES, TemplateResult};
use semio_s_artifact_stdio_ifc4x3_templates::{IfcTemplateEntryKind as Kind, application::{check_inverse_preimages, key_matches}};
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcSnapshot, IfcValue};
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation;

pub use semio_s_artifact_stdio_ifc4x3_templates::receive;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "work.rs"]
pub mod work;
