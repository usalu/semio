//! 🗃️ The native B-Rep session: the registry owner with its reads, queries, publications and direct constructors. The operation
//! jobs, the boolean, the placements and the `BrepKernel` implementation live above in `semio-framework-3d-brep-engine`, whose
//! `Brep` dereferences to [`BrepSession`].

use std::collections::HashMap;

use semio_framework_3d_brep_representation::contract::*;
use semio_framework_3d_brep_representation::contract::Vec3 as EVec3;
use semio_framework_3d_brep_representation::arena::{ArenaId, EdgeId, FaceId, SolidId};
use semio_framework_3d_brep_representation::error::{KernelError, ValidationIssue};
use semio_framework_3d_brep_representation::topology::history::{OpRecorder, PersistentLabel};
use semio_framework_3d_brep_representation::topology::{Body, EntityRef, Wire};
use semio_framework_3d_brep_kernel_contract::{map_err, BrepError, BrepTopology, GeometryHandle, GeometryKind, SolidFaceLoops};
use semio_framework_3d_brep_shape_value::{ImportedShape, ShapeValue};
use semio_framework_3d_brep_mesh_io::{export_solid_glb, export_solid_mesh, export_solid_obj, export_solid_stl, import_glb_to_body, import_mesh_to_body, import_obj_to_body, import_stl_to_body, MeshDecode, MeshImportCursor, MeshImportStep};
use semio_framework_3d_brep_native_registry::{analytic_arc_recipe, entity_roots, entity_tag, evec, label_of_entity, pnt, vec3, AnalyticCurveParameters, AnalyticPublication, AnalyticTransform, BooleanOperand, BooleanPreparation, BorePreviewSource, BoxFinish, BrepRegistry, CertifiedBooleanResult, CompoundPublication, Entity, HullDraft, LoftDraft, LoftPlan, PlanarExtrusion, PolygonWirePublication, PolygonWireRecipe, PrismDraft, ShellDraft, SolidExchangeBoundary, SolidGroupPublication, SolidProvenance, SolidPublication, TopologyAlias, TopologyList, TopologySelection, VertexPublication};
use semio_framework_3d_brep_native_face_publication::{ConicFacePublication, ConicFacePublishing, MappedPolygonFacePublishing, PolygonFacePublication, PolygonFacePublishing, SectionPlan};
use semio_framework_3d_brep_construction::euler::make_vertex;
use semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_cylinder, make_planar_face_from_points_fit, make_polyline_wire, make_rectangle_wire, make_regular_polygon_wire, make_sphere, make_torus, PrimitiveAdjustment, SolidPrimitive};
use semio_framework_3d_brep_construction::sew::convert_to_nurbs;
use semio_framework_3d_brep_boolean::BooleanOp;
use semio_framework_3d_brep_intersect::{intersect_curve_curve, intersect_curve_surface};
use semio_framework_3d_brep_queries::classification::point_in_solid;
use semio_framework_3d_brep_queries::mass_properties::{distance_solid_solid, face_area, solid_center_of_mass, solid_surface_area, solid_volume};
use semio_framework_3d_brep_tessellation::TessellationJob;
use semio_framework_3d_brep_validation::{issue_reaches, validate_body, SolidHealing};
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_curve::curve_ops::{approximate_curve_with_count, closest_parameter as curve_closest_parameter_fn, interpolate_curve, ParamMethod};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_surface::surface_ops::{closest_uv as surface_closest_uv_fn, coons_patch_nurbs, interpolate_surface_grid};
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3 as NativeVec3};

#[path = "🚚️stepped-mesh-exchange/🦀️.rs"]
mod stepped_mesh_exchange;
pub use stepped_mesh_exchange::{SteppedMeshExport, SteppedMeshImport};

#[path = "📥️mesh-publication/🦀️.rs"]
mod mesh_publication;
pub use mesh_publication::MeshPublication;

#[path = "🚚️shape-exchange/🦀️.rs"]
mod shape_exchange;

#[path = "📮️native-publication/🦀️.rs"]
mod native_publication;

#[path = "🧱️primitive-and-curve-constructors/🦀️.rs"]
mod primitive_and_curve_constructors;

#[path = "📦️planar-volume/🦀️.rs"]
mod planar_volume;
pub use planar_volume::{PlanarMeasureJob, WireLengthJob};

#[path = "🔍️intersection-evaluation-and-measure/🦀️.rs"]
mod intersection_evaluation_and_measure;
pub use intersection_evaluation_and_measure::PlanarClosestJob;

#[path = "🧵️wire-topology/🦀️.rs"]
mod wire_topology;
pub use wire_topology::{enclosed_area, CurvePiece};

#[path = "📐️solid-pattern/🦀️.rs"]
mod solid_pattern;
pub use solid_pattern::{SolidPatternPublication, SolidPatternRecipe};

#[path = "🩺️healing-exchange-and-tessellation/🦀️.rs"]
mod healing_exchange_and_tessellation;

#[path = "🏷️validation-gate-and-labels/🦀️.rs"]
mod validation_gate_and_labels;
pub use validation_gate_and_labels::all_edges;

#[path = "🔎️analysis-session/🦀️.rs"]
mod analysis_session;

// #region 🔖️Session
/// 🗃️ The registry of a native B-Rep session and everything that needs nothing but it.
#[repr(transparent)]
pub struct BrepSession {
    pub native: BrepRegistry,
}

impl Default for BrepSession {
    fn default() -> Self {
        Self::new()
    }
}

impl BrepSession {
    /// 🏗️ Empty native kernel session.
    pub fn new() -> Self {
        Self { native: BrepRegistry::new() }
    }

    /// 🛡️ Checks strict separation using only live original native solid provenance.
    pub fn exact_solids_disjoint(&self, a: &str, b: &str) -> bool {
        self.native.disjoint_solid_proof(a, b).is_some()
    }

    /// 🧭️ The native registry behind this session, read by the resumable cursors that live above the engine.
    pub fn native(&self) -> &BrepRegistry {
        &self.native
    }

    /// 🧭️ The native registry behind this session, settled by the resumable cursors that live above the engine.
    pub fn native_mut(&mut self) -> &mut BrepRegistry {
        &mut self.native
    }
}
// #endregion 🔖️Session
