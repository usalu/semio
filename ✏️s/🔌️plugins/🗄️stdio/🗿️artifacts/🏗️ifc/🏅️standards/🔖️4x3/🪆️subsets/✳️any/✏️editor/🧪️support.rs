pub use semio_s_artifact_stdio_ifc_4x3::{catalog, io, templates, validation};
use crate::templates::application::APPLY_TEMPLATE_ACTION;

#[path = "tree-probe-tests.rs"]
mod tree_probe;
mod editor {
    pub use semio_s_artifact_stdio_ifc_4x3::editor::*;
    pub(crate) use crate::tree_probe;
}
mod details {
    pub use semio_s_artifact_stdio_ifc_4x3::details::*;
    pub use semio_s_artifact_stdio_ifc_details::IfcDetailsWork;
}
use editor::*;
use semio_os_kernel as protocol;
use semio_plugin::app::InteractionView;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_2d_compute::EngineHandles;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, DraftView, Emit, Fault, MeshWindowKit, NoConfig, NoConfigMutation, NoDraft, NoDraftMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, WindowKit};
use semio_s_artifact_stdio_contract::editing;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcSnapshot, IfcValue};
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::{edit_rules, IfcMutation};
use semio_s_artifact_stdio_ifc_details::{encode_global_id, fresh_global_id, next_entity_id};
use semio_ui_locale::{Label, LocalizedLabel};
