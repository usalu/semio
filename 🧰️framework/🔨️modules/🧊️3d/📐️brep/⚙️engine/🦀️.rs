//! ⚙️ First-party boundary-representation engine of the 3D kernel: the arena-backed `Brep` API over the representation,
//! query and operation crates, with bounded operation jobs, shape values, mesh import, retention and retirement.
//!
//! Crate cut of `semio-framework-3d` (wave E4, `📓️2026-10-13-wave-e4-3d-architect-bim.md`). The handle and error vocabulary with the
//! `BrepKernel` trait, the mesh exchange and the standalone shape value live in `semio-framework-3d-brep-kernel-contract`,
//! `-mesh-io` and `-shape-value`; this crate re-exports exactly the items its clients name.
//!
//! The session itself (the registry with its reads, publications and direct constructors) is `semio-framework-3d-brep-engine-session`
//! below; `Brep` dereferences to its `BrepSession` and adds the operation jobs, the booleans, the placements, the one-shot solves and
//! the `BrepKernel` implementation.

use std::collections::HashMap;
#[cfg(test)] use std::collections::BTreeMap;

pub use semio_framework_3d_brep_mesh_io::{export_glb_via_tessellation, import_glb_via_obj, mesh_data_from_mesh_transfer, mesh_transfer_buffer_bytes, mesh_transfer_output_bytes, GlbBridgeError, MeshImportCursor, MeshImportStep, PendingMutations, WeldReport, AUTOMATIC_WELD};
pub use semio_framework_3d_brep_mesh_io::{MeshDecode, ObjDecode, StlDecode};
pub use semio_framework_3d_brep_mesh_io::{MeshTextExport, MeshTextFormat};
pub use semio_framework_3d_brep_engine_session::{BrepSession, CurvePiece, MeshPublication, PlanarClosestJob, PlanarMeasureJob, SolidPatternPublication, SolidPatternRecipe, SteppedMeshExport, SteppedMeshImport, WireLengthJob, enclosed_area};
use semio_framework_3d_brep_engine_session::all_edges;

use semio_framework_3d_brep_representation::contract::*;
pub use semio_framework_3d_brep_representation::contract::{PointClassification, CurveContactNotice, CurveCurveReport, CurveStretch, EvaluationAdjustment};

pub use semio_framework_3d_brep_shape_value::{ImportedShape, ShapeComponent, ShapeRoot, ShapeTessellationJob, ShapeValue, ShapeWire, TessellationAdjustment, TessellationProgress, TessellationReport};
pub use semio_framework_3d_brep_kernel_contract::{BrepError, BrepKernel, BrepOperation, HoleHead, BrepTopology, ClosestPoint, GeometryHandle, GeometryKind, SolidFaceLoops, SolidMassProperties};
use semio_framework_3d_brep_kernel_contract::map_err;

pub use semio_framework_3d_brep_solid_boundaries::prism_boundary::PrismBoundary;
pub use semio_framework_3d_brep_construction::primitives::{fit_helix_turns, fit_polygon_sides, flat_helix_circle, BoxSectionDraft, PointRun, PrimitiveAdjustment, SectionPolygon, SolidPrimitive};
pub use semio_framework_3d_brep_native_registry::{SphereCutOwnership, SphereCutEdge, ShellDraft, HullDraft, LoftDraft, LoftPlan, PlanarExtrusion};
pub use semio_framework_3d_brep_boolean::BooleanOp as BooleanOperation;
pub use semio_framework_3d_brep_boolean::BooleanAdjustment;
pub use semio_framework_3d_brep_boolean::certified_boundaries::OrthogonalFaceRole;
pub use semio_framework_3d_brep_offset::{blend::BlendAdjustment, OffsetAdjustment};
pub use semio_framework_3d_brep_queries::mass_properties::INSIDE_OUT;
use semio_framework_3d_brep_boolean::{boolean_job, boolean_solid, BooleanAdmission, BooleanJob, BooleanOp, BooleanProgress, BooleanStep};
use semio_framework_3d_brep_intersect::intersect_surface_surface;
use {semio_framework_3d_brep_construction::primitives::make_planar_face_from_wire, semio_framework_3d_brep_representation::topology::Wire};
use semio_framework_3d_brep_construction::sew::{heal_solid, sew_faces};
use semio_framework_3d_brep_construction::transform::{copy_solid, transform_face, transform_shell, transform_solid, transform_wire};
use semio_framework_3d_brep_queries::classification::point_in_solid;
use semio_framework_3d_brep_queries::mass_properties::{closest_point_on_face, closest_point_on_solid, edge_length, solid_bounding_box};
#[cfg(test)] use semio_framework_3d_brep_queries::mass_properties::solid_surface_area;
#[cfg(test)] use semio_framework_3d_brep_tessellation::tessellate_solid;
pub use semio_framework_3d_brep_validation::SolidHealing;
use semio_framework_3d_brep_representation::arena::{ArenaId, EdgeId, FaceId, SolidId};
use {semio_framework_3d_brep_curve::curve_ops::closest_parameter as curve_closest_parameter_fn, semio_framework_3d_brep_surface::surface_ops::closest_uv as surface_closest_uv_fn};
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3 as NativeVec3};
use semio_framework_3d_brep_representation::contract::Vec3 as EVec3;

#[path = "🧹️retirement/🦀️.rs"]
pub mod retirement;

// #region 🔖️Types

use semio_framework_3d_brep_representation::topology::EntityRef;

#[path = "🧠️brep-session-state/🦀️.rs"]
mod brep_session_state;
pub use brep_session_state::{Brep, BrepBooleanAdmission, BrepBooleanJob, BrepBooleanStep};

use semio_framework_3d_brep_native_registry::{BrepRegistry, Entity, entity_roots, evec, pnt, require_direction, require_finite_scalar, require_finite_vector, require_scale_factor, vec3};
pub use semio_framework_3d_brep_native_registry::{AnalyticCurveParameters, AnalyticPublication, AnalyticTransform, BooleanOperand, BooleanPreparation, CertifiedBooleanResult, BorePreviewSource, BoxFinish, HelixWireRecipe, PolygonWirePublication, PolygonWireRecipe, CuboidSew, PrismDraft, SolidExchangeBoundary, SolidPublication, VertexPublication};
pub use semio_framework_3d_brep_native_face_publication::{ConicFacePublication, PolygonFacePublication, PolygonSectionSet, SECTION_FACE_LIMIT, SectionPlan};

#[path = "🖼️primitive-preview/🦀️.rs"]
mod primitive_preview;
pub use primitive_preview::PrimitivePreviewJob;
pub use semio_framework_3d_brep_native_registry::OwnedSolidPublication;

/// 🪅️ Plans an analytic solid directly into its own funded shape body.
pub fn plan_owned_analytic_solid(owner: usize, primitive: SolidPrimitive) -> Result<OwnedSolidPublication, semio_framework_value::ValueError> {
    OwnedSolidPublication::new(owner, primitive, |label| semio_framework_3d_brep_native_registry::primitive_handle(b"Solid:", label))
}

#[path = "🔀️boolean-transform-and-copy/🦀️.rs"]
mod boolean_transform_and_copy;

#[path = "🎯️one-shot-solving/🦀️.rs"]
mod one_shot_solving;
pub use semio_framework_3d_brep_queries::mass_properties::{Separation, SeparationJob};
pub use semio_framework_3d_brep_analysis::PlanarClosestOutput;

#[path = "🔌️brep-kernel-implementation/🦀️.rs"]
mod brep_kernel_implementation;

// #endregion 🔖️Types

// #region 🔖️OperationJobs
#[path = "⏱️operation-jobs/🦀️.rs"]
mod operation_jobs;
pub use operation_jobs::{BrepOperationAdmission, BrepOperationJob, BrepOperationProgress, BrepOperationStep, BrepStagedOperation, BrepStagedStep};
// #endregion 🔖️OperationJobs

// #region 🔖️SolidEdges
#[path = "🎨️solid-edges/🦀️.rs"]
mod solid_edges;
pub use solid_edges::{BlendReason, BlendShape, EdgeBlendAnalysis, EdgeBlendPoint, EdgeBlendRefusal};
// #endregion 🔖️SolidEdges

#[cfg(test)]
#[path = "🧪️tests/🧱️primitive-and-curve-constructors/🔬️unit/🦀️.rs"]
mod primitive_and_curve_constructor_tests;

pub use semio_framework_3d_brep_native_registry::{CompoundPublication, SolidGroupPublication, TopologyAlias, TopologyList, TopologySelection};
