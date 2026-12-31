//! 🌐️ First-party Semio geometry session with explicit instance ownership.
use semio_os_flow_mesh::*;
use neural_engine::{Dictionary, EvalError};
use semio_framework_value::{ValueError,ValueRefusalKind,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkPoll};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
use semio_framework_value::retirement::controlled::{ControlledRetirement,RetainedOwnerGate};
use semio_framework_mesh_engine::HistoryFoldIndex;
use {semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, GeometryKind}, semio_framework_3d_brep_representation::contract::{PointClassification, Vec3}};
use semio_framework_3d_brep_tessellation::{TessellationJob, TessellationStep};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::mem::ManuallyDrop;
use std::sync::{Arc,Weak};

pub use semio_s_spatial_kernel_semio_operator_registration::{
    brep_schema, classify_number, domain_span, empty_list_value, geometry_channel, geometry_dict, geometry_list, geometry_schema, kind_label, list_channel, list_indices, map_kernel_error, number_channel, number_dictionary, operator_info_with_outputs, out_area,
    out_box, out_center, out_classification, out_compound, out_curvature, out_curve, out_distance, out_face, out_face_result, out_geometry, out_geometry_result, out_length, out_normal, out_obj, out_point, out_point_result, out_report, out_solid,
    out_span, out_stl, out_surface, out_vertex, out_volume, out_wire, point_channel, point_dictionary, points_to_grid, read_channel_number, read_geometry, read_geometry_list, read_geometry_list_or_empty, read_list, read_nested_point_lists, read_number_list_or_empty,
    read_optional_geometry, read_point_list, read_text, read_xyz, read_xyz_dict, reg_geo, register_typed, register_untyped, text_dictionary, text_schema, topology_element_schema, topology_list, topology_output, vector_channel, vector_dictionary,
    wire_from_points,
};

/// 🔓️ Deconstructs geometry through the capture's exclusive kernel loan.
pub fn deconstruct_geometry(capture: &SessionCapture, input: &Dictionary) -> Result<Dictionary, EvalError> {
    capture.with_kernel(|kernel| semio_s_spatial_kernel_semio_operator_registration::deconstruct_geometry_with_kernel(kernel, input))
}
pub use semio_s_spatial_kernel_semio_invoke::BrepModuleError;
#[path = "🧊️tessellation/🦀️.rs"]
mod tessellation;
use tessellation::{AuthorityClaims, CachedMesh, FamilyClaims, FamilyRetirement, MeshCache, RetainedTessellation, TessellationCancellation, TessellationJobKey, TessellationJobRegistry, TESSELLATION_JOB_CAPACITY};
pub use tessellation::{PreviewDiagnostic, TessellationStepOutcome};
#[path="🏗️construction/🦀️.rs"]
mod construction;
pub use construction::{SessionConstructionCursor,SessionConstructionStep};
#[path="🏗️box-session/🦀️.rs"]
mod box_session;
pub use box_session::{BoxSessionSource,BoxSessionTopology};
#[path="🏗️box-publication/🦀️.rs"]
mod box_publication;
pub use box_publication::BoxSessionPublication;
#[path="🔀️exact-difference/🦀️.rs"]
mod exact_difference;
pub use exact_difference::{ExactSolidJob, ExactSolidJobStep};
#[path="🖼️exact-preview/🦀️.rs"]
mod exact_preview;
pub use exact_preview::{ExactPreview,ExactPreviewFloatBuffer,ExactPreviewIndexBuffer,ExactPreviewStep};
pub use semio_framework_3d_brep_representation::contract::BoreFaceRole;
#[path="♻️retention/🦀️.rs"]
mod retained_membership;
use retained_membership::SessionRetention;
#[path="🧭️admission/🦀️.rs"]
mod tessellation_admission;
use tessellation_admission::TessellationAdmission;
use semio_s_spatial_kernel_semio_invoke::{arg_handle, arg_handles, invoke_args, invoke_kernel, unit_result};
#[path = "🧠️session-core/🦀️.rs"]
mod session_core;
use session_core::{controlled, ownership_advance, ownership_busy, ownership_progress, record_shell, settled_poll, settled_step, shell_bytes, spend_event, SessionRetirement, SessionState, ShellAllocator, ShellArc};
pub use session_core::{created_since, mesh_payload_bytes, recording_created, GeometryOperations, Session, SessionCapture};
pub use semio_s_spatial_kernel_semio_mesh_export::{CertifiedBrepPayload, NativeGlbExport, NativeMeshExport};

/// 📤️ Exports tessellated shapes as one GLB mesh.
pub fn export_glb_via_tessellation(kernel: &Brep, shapes: &[GeometryHandle], deflection: f64) -> Result<Vec<u8>, BrepModuleError> {
    semio_framework_3d_brep_engine::export_glb_via_tessellation(kernel, shapes, deflection).map_err(BrepModuleError::from)
}

/// 📥️ Imports a GLB mesh and returns its session handle.
pub fn import_glb_via_tessellation(kernel: &mut Brep, bytes: &[u8], tolerance: f64) -> Result<Vec<String>, BrepModuleError> {
    semio_framework_3d_brep_engine::import_glb_via_obj(kernel, bytes, tolerance).map(|handle| vec![handle.0]).map_err(BrepModuleError::from)
}

#[cfg(test)]
#[path = "🧪️tests/🛂️physical-custody/🦀️.rs"]
mod physical_session_custody;

#[cfg(test)]
#[path="🧪️tests/⏱️tessellation/🦀️.rs"]
mod original_tessellation_authority_tests;

#[path="🩺️validation-report/🦀️.rs"]
mod validation_report;
pub use semio_framework_3d_brep_engine::{BoxFinish, SolidHealing, SolidPrimitive, SolidPublication};
pub use semio_framework_3d_brep_engine_session_cursors::NativeValidationReport;

#[path = "🧾️topology-reach/🦀️.rs"]
mod topology_reach;
pub use semio_framework_3d_brep_engine_session_cursors::{NativeTopologyReach, ReachedTopology};
