//! 🥣️ Companion tests of `semio-framework-3d-brep-engine`: companion tests of the brep engine: retention, operation jobs, shape exchange and analysis session laws.
#![cfg(test)]

pub use semio_framework_3d_brep_engine::*;

mod w_tests {
    use std::collections::HashMap;
    use semio_framework_3d_brep_mesh_io::{export_glb_via_tessellation, import_glb_via_obj, mesh_data_from_mesh_transfer, mesh_transfer_buffer_bytes, mesh_transfer_output_bytes, GlbBridgeError, MeshImportCursor, MeshImportStep, PendingMutations};
    use semio_framework_3d_brep_mesh_io::{MeshDecode, ObjDecode, StlDecode};
    use semio_framework_3d_brep_mesh_io::{MeshTextExport, MeshTextFormat};
    use mesh_publication::MeshPublication;
    use semio_framework_3d_brep_representation::contract::*;
    use semio_framework_3d_brep_shape_value::{ImportedShape, ShapeComponent, ShapeRoot, ShapeTessellationJob, ShapeValue, ShapeWire};
    use semio_framework_3d_brep_kernel_contract::{BrepError, BrepKernel, BrepOperation, BrepTopology, ClosestPoint, GeometryHandle, GeometryKind, SolidFaceLoops};
    use semio_framework_3d_brep_kernel_contract::map_err;
    use semio_framework_3d_brep_solid_boundaries::prism_boundary::PrismBoundary;
    use semio_framework_3d_brep_construction::primitives::{BoxSectionDraft, SectionPolygon};
    use semio_framework_3d_brep_native_registry::{ShellDraft, HullDraft, LoftDraft, LoftPlan, PlanarExtrusion};
    use semio_framework_3d_brep_boolean::BooleanOp as BooleanOperation;
    use semio_framework_3d_brep_boolean::{boolean_job, boolean_solid, BooleanAdmission, BooleanJob, BooleanOp, BooleanProgress, BooleanStep};
    use semio_framework_3d_brep_construction::euler::make_vertex;
    use semio_framework_3d_brep_intersect::intersect_curve_curve;
    use semio_framework_3d_brep_intersect::intersect_curve_surface;
    use semio_framework_3d_brep_intersect::intersect_surface_surface;
    use {semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_cylinder, make_planar_face_from_points, make_planar_face_from_wire, make_polyline_wire, make_rectangle_wire, make_regular_polygon_wire, make_sphere, make_torus}, semio_framework_3d_brep_representation::topology::Wire};
    use semio_framework_3d_brep_construction::sew::{convert_to_nurbs, heal_solid, sew_faces};
    use semio_framework_3d_brep_construction::transform::{copy_solid, transform_face, transform_shell, transform_solid, transform_wire};
    use semio_framework_3d_brep_queries::classification::point_in_solid;
    use semio_framework_3d_brep_queries::mass_properties::{closest_point_on_face, closest_point_on_solid, distance_solid_solid, edge_length, face_area, solid_bounding_box, solid_center_of_mass, solid_surface_area, solid_volume};
    use semio_framework_3d_brep_tessellation::TessellationJob;
    use semio_framework_3d_brep_validation::{issue_reaches, validate_body};
    use semio_framework_3d_brep_validation::SolidHealing;
    use semio_framework_3d_brep_representation::arena::{ArenaId, EdgeId, FaceId, SolidId};
    use {semio_framework_3d_brep_curve::curve_ops::{approximate_curve_with_count, closest_parameter as curve_closest_parameter_fn, interpolate_curve, ParamMethod}, semio_framework_3d_brep_surface::surface_ops::{coons_patch_nurbs, interpolate_surface_grid}};
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::{KernelError, ValidationIssue};
    use semio_framework_3d_brep_surface::surface_ops::closest_uv as surface_closest_uv_fn;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_tolerance::Tol;
    use semio_framework_3d_brep_representation::topology::history::OpRecorder;
    use semio_framework_3d_brep_representation::topology::Body;
    use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3};
    use semio_framework_3d_brep_vector::{Pnt3, Vec3 as NativeVec3};
    use semio_framework_3d_brep_representation::contract::Vec3 as EVec3;
    use semio_framework_3d_brep_mesh_io::{export_solid_glb, export_solid_mesh, export_solid_obj, export_solid_stl, import_glb_to_body, import_mesh_to_body, import_obj_to_body, import_stl_to_body};
    use semio_framework_3d_brep_representation::topology::history::PersistentLabel;
    use semio_framework_3d_brep_representation::topology::EntityRef;
    use brep_session_state::{Brep, BrepBooleanAdmission, BrepBooleanJob, BrepBooleanStep};
    use semio_framework_3d_brep_native_registry::{analytic_arc_recipe, BrepRegistry, Entity, SolidProvenance, entity_roots, entity_tag, evec, label_of_entity, pnt, require_direction, require_finite_scalar, require_finite_vector, require_positive_size, require_scale_factor, vec3};
    use semio_framework_3d_brep_native_registry::{AnalyticCurveParameters, AnalyticPublication, AnalyticTransform, BooleanOperand, BooleanPreparation, CertifiedBooleanResult, BorePreviewSource, BoxFinish, HelixWireRecipe, PolygonWirePublication, PolygonWireRecipe, CuboidSew, PrismDraft, SolidExchangeBoundary, SolidPublication, VertexPublication};
    use semio_framework_3d_brep_native_face_publication::{ConicFacePublication, PolygonFacePublication, PolygonSectionSet, SECTION_FACE_LIMIT, SectionPlan};
    use semio_framework_3d_brep_native_face_publication::{ConicFacePublishing, MappedPolygonFacePublishing, PolygonFacePublishing};
    use primitive_preview::PrimitivePreviewJob;
    use planar_volume::{PlanarMeasureJob, WireLengthJob};
    use semio_framework_3d_brep_construction::primitives::SolidPrimitive;
    use semio_framework_3d_brep_native_registry::OwnedSolidPublication;
    use intersection_evaluation_and_measure::PlanarClosestJob;
    use semio_framework_3d_brep_analysis::PlanarClosestOutput;
    use solid_pattern::{SolidPatternPublication, SolidPatternRecipe};
    use validation_gate_and_labels::all_edges;
    use solid_exchange_codecs::{GlbSolidExporter, GlbSolidImporter, ObjSolidExporter, ObjSolidImporter, SolidExporter, SolidImporter, StlSolidExporter, StlSolidImporter};
    use retention::BrepRetentionJob;
    use operation_jobs::{BrepOperationAdmission, BrepOperationJob, BrepOperationProgress, BrepOperationStep};
    use semio_framework_3d_testing_support as test_support;
    use semio_framework_3d_brep_native_registry::{CompoundPublication, TopologyAlias, TopologyList, TopologySelection};
    use topology_reach::{NativeTopologyReach, PreviewReach, ReachedTopology};
    use validation_report::NativeValidationReport;
    #[path = "../../🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_retention_tests {
    use std::collections::HashMap;
    use semio_framework_3d_brep_mesh_io::{export_glb_via_tessellation, import_glb_via_obj, mesh_data_from_mesh_transfer, mesh_transfer_buffer_bytes, mesh_transfer_output_bytes, GlbBridgeError, MeshImportCursor, MeshImportStep, PendingMutations};
    use semio_framework_3d_brep_mesh_io::{MeshDecode, ObjDecode, StlDecode};
    use semio_framework_3d_brep_mesh_io::{MeshTextExport, MeshTextFormat};
    use mesh_publication::MeshPublication;
    use semio_framework_3d_brep_representation::contract::*;
    use semio_framework_3d_brep_shape_value::{ImportedShape, ShapeComponent, ShapeRoot, ShapeTessellationJob, ShapeValue, ShapeWire};
    use semio_framework_3d_brep_kernel_contract::{BrepError, BrepKernel, BrepOperation, BrepTopology, ClosestPoint, GeometryHandle, GeometryKind, SolidFaceLoops};
    use semio_framework_3d_brep_kernel_contract::map_err;
    use semio_framework_3d_brep_solid_boundaries::prism_boundary::PrismBoundary;
    use semio_framework_3d_brep_construction::primitives::{BoxSectionDraft, SectionPolygon};
    use semio_framework_3d_brep_native_registry::{ShellDraft, HullDraft, LoftDraft, LoftPlan, PlanarExtrusion};
    use semio_framework_3d_brep_boolean::BooleanOp as BooleanOperation;
    use semio_framework_3d_brep_boolean::{boolean_job, boolean_solid, BooleanAdmission, BooleanJob, BooleanOp, BooleanProgress, BooleanStep};
    use semio_framework_3d_brep_construction::euler::make_vertex;
    use semio_framework_3d_brep_intersect::intersect_curve_curve;
    use semio_framework_3d_brep_intersect::intersect_curve_surface;
    use semio_framework_3d_brep_intersect::intersect_surface_surface;
    use {semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_cylinder, make_planar_face_from_points, make_planar_face_from_wire, make_polyline_wire, make_rectangle_wire, make_regular_polygon_wire, make_sphere, make_torus}, semio_framework_3d_brep_representation::topology::Wire};
    use semio_framework_3d_brep_construction::sew::{convert_to_nurbs, heal_solid, sew_faces};
    use semio_framework_3d_brep_construction::transform::{copy_solid, transform_face, transform_shell, transform_solid, transform_wire};
    use semio_framework_3d_brep_queries::classification::point_in_solid;
    use semio_framework_3d_brep_queries::mass_properties::{closest_point_on_face, closest_point_on_solid, distance_solid_solid, edge_length, face_area, solid_bounding_box, solid_center_of_mass, solid_surface_area, solid_volume};
    use semio_framework_3d_brep_tessellation::TessellationJob;
    use semio_framework_3d_brep_validation::{issue_reaches, validate_body};
    use semio_framework_3d_brep_validation::SolidHealing;
    use semio_framework_3d_brep_representation::arena::{ArenaId, EdgeId, FaceId, SolidId};
    use {semio_framework_3d_brep_curve::curve_ops::{approximate_curve_with_count, closest_parameter as curve_closest_parameter_fn, interpolate_curve, ParamMethod}, semio_framework_3d_brep_surface::surface_ops::{coons_patch_nurbs, interpolate_surface_grid}};
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::{KernelError, ValidationIssue};
    use semio_framework_3d_brep_surface::surface_ops::closest_uv as surface_closest_uv_fn;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_tolerance::Tol;
    use semio_framework_3d_brep_representation::topology::history::OpRecorder;
    use semio_framework_3d_brep_representation::topology::Body;
    use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3};
    use semio_framework_3d_brep_vector::{Pnt3, Vec3 as NativeVec3};
    use semio_framework_3d_brep_representation::contract::Vec3 as EVec3;
    use semio_framework_3d_brep_mesh_io::{export_solid_glb, export_solid_mesh, export_solid_obj, export_solid_stl, import_glb_to_body, import_mesh_to_body, import_obj_to_body, import_stl_to_body};
    use semio_framework_3d_brep_representation::topology::history::PersistentLabel;
    use semio_framework_3d_brep_representation::topology::EntityRef;
    use brep_session_state::{Brep, BrepBooleanAdmission, BrepBooleanJob, BrepBooleanStep};
    use semio_framework_3d_brep_native_registry::{analytic_arc_recipe, BrepRegistry, Entity, SolidProvenance, entity_roots, entity_tag, evec, label_of_entity, pnt, require_direction, require_finite_scalar, require_finite_vector, require_positive_size, require_scale_factor, vec3};
    use semio_framework_3d_brep_native_registry::{AnalyticCurveParameters, AnalyticPublication, AnalyticTransform, BooleanOperand, BooleanPreparation, CertifiedBooleanResult, BorePreviewSource, BoxFinish, HelixWireRecipe, PolygonWirePublication, PolygonWireRecipe, CuboidSew, PrismDraft, SolidExchangeBoundary, SolidPublication, VertexPublication};
    use semio_framework_3d_brep_native_face_publication::{ConicFacePublication, PolygonFacePublication, PolygonSectionSet, SECTION_FACE_LIMIT, SectionPlan};
    use semio_framework_3d_brep_native_face_publication::{ConicFacePublishing, MappedPolygonFacePublishing, PolygonFacePublishing};
    use primitive_preview::PrimitivePreviewJob;
    use planar_volume::{PlanarMeasureJob, WireLengthJob};
    use semio_framework_3d_brep_construction::primitives::SolidPrimitive;
    use semio_framework_3d_brep_native_registry::OwnedSolidPublication;
    use intersection_evaluation_and_measure::PlanarClosestJob;
    use semio_framework_3d_brep_analysis::PlanarClosestOutput;
    use solid_pattern::{SolidPatternPublication, SolidPatternRecipe};
    use validation_gate_and_labels::all_edges;
    use solid_exchange_codecs::{GlbSolidExporter, GlbSolidImporter, ObjSolidExporter, ObjSolidImporter, SolidExporter, SolidImporter, StlSolidExporter, StlSolidImporter};
    use retention::BrepRetentionJob;
    use operation_jobs::{BrepOperationAdmission, BrepOperationJob, BrepOperationProgress, BrepOperationStep};
    use semio_framework_3d_testing_support as test_support;
    use semio_framework_3d_brep_native_registry::{CompoundPublication, TopologyAlias, TopologyList, TopologySelection};
    use topology_reach::{NativeTopologyReach, PreviewReach, ReachedTopology};
    use validation_report::NativeValidationReport;
    #[path = "../../♻️retention/🦀️.rs"]
    mod retention_tests;
}
mod w_operation_jobs_tests {
    pub use semio_framework_3d_brep_engine::operation_jobs::*;
    use semio_framework_3d_brep_offset::blend::BlendJob;
    use semio_framework_3d_brep_boolean::{BooleanFoldJob, SectionJob, SplitJob};
    use semio_framework_3d_brep_offset::{DraftJob, OffsetFaceJob, OffsetSolidJob, ShellJob, ThickenJob};
    use semio_framework_3d_brep_construction::primitives::{make_curve_wire, planar_wire_support, ConvexHullJob};
    use semio_framework_3d_brep_construction::sew::DefeatureJob;
    use semio_framework_3d_brep_construction::staged::{StageOutput, StageProgress, StageStep, StagedOperation};
    use semio_framework_3d_brep_sweep::{ExtrudeJob, ExtrudeWireJob, LoftJob, RevolveJob, SweepJob};
    use semio_framework_3d_brep_representation::topology::{EntityRef, MergeMap};
    #[path = "../../../⏱️operation-jobs/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_shape_exchange_tests {
    pub use semio_framework_3d_brep_engine::shape_exchange::*;
    use semio_framework_3d_brep_shape_value::registry_exchange;
    #[path = "../../../🚚️shape-exchange/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_analysis_session_tests {
    pub use semio_framework_3d_brep_engine::analysis_session::*;
    use semio_framework_3d_brep_analysis::{self as analysis, ClosestPair, ManifoldReport, PointDistance, ShapeAnalysis, ShapeBounds, ShapeKind, ShapeMassProperties, ShapeScope, SurfaceDifferential, TopologyCounts, ValidityReport};
    use semio_framework_3d_brep_vector::Pnt3;
    #[path = "../../../🔎️analysis-session/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
