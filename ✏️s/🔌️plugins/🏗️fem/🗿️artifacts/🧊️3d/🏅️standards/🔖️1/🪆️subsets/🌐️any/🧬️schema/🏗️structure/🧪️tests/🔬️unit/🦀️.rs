//! 🧪️ The fem 3d mesh and analysis settings laws as an integration target: defaults, ranges, the wire shape and the refusal of quadratic order, run against the public model API.

extern crate semio_s_artifact_fem_3d_model as model;

use model::standards::v1::subsets::any::schema::structure::{FemElementOrder, FemMeshSettings, FemMeshSize, FemMeshTarget, FemPreconditioner, FemSingularityMode, FemSolver};
use model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
use model::standards::v1::subsets::any::schema::FemAnalysisSettings;

fn mesh(json: &str) -> Result<FemMeshSettings, semio_framework_value::ValueError> {
    semio_framework_pack_json::from_json_str::<FemMeshSettings>(json, semio_framework_pack_json::JsonMemberPolicy::Reject)
}

#[test]
fn the_mesh_settings_default_to_the_contract_values() {
    let defaults = FemMeshSettings::default();
    assert_eq!((defaults.order, defaults.size, defaults.min_size, defaults.max_size), (FemElementOrder::Linear, None, 0.001, 10.0));
    assert_eq!((defaults.growth_rate, defaults.min_angle, defaults.max_elements, defaults.smoothing_iterations), (1.3, 25.0, 50000, 3));
    assert_eq!((defaults.singularities.mode, defaults.singularities.corner_angle, defaults.singularities.size_ratio, defaults.singularities.radius), (FemSingularityMode::Refine, 200.0, 0.2, None));
    assert!(defaults.singularities.point_loads && defaults.singularities.point_supports);
    assert_eq!((defaults.adaptive.enabled, defaults.adaptive.target_error, defaults.adaptive.max_iterations), (false, 5.0, 3));
    assert!(defaults.sizes.is_empty() && defaults.violation().is_none());
    let analysis = FemAnalysisSettings::default();
    assert_eq!((analysis.solver(), analysis.tolerance(), analysis.max_iterations(), analysis.preconditioner()), (FemSolver::Direct, 1e-8, 10000, FemPreconditioner::Ssor));
    assert_eq!((analysis.residual_limit(), analysis.eigen_tolerance(), analysis.eigen_max_iterations()), (1e-6, 1e-6, 30));
}

#[test]
fn an_empty_or_partial_mesh_object_decodes_to_the_defaults_and_a_full_one_round_trips() {
    assert_eq!(mesh("{}").unwrap(), FemMeshSettings::default());
    let partial = mesh(r#"{"size":0.2,"singularities":{"mode":"detect"},"sizes":[{"id":"s1","target":{"kind":"point","at":[1.0,2.0,3.0]},"size":0.05}]}"#).unwrap();
    assert_eq!((partial.order, partial.size, partial.growth_rate, partial.singularities.mode, partial.singularities.corner_angle), (FemElementOrder::Linear, Some(0.2), 1.3, FemSingularityMode::Detect, 200.0));
    assert_eq!(partial.sizes, vec![FemMeshSize { id: "s1".into(), target: Box::new(FemMeshTarget::Point { at: [1.0, 2.0, 3.0] }), size: 0.05, radius: None }]);
    let full = FemMeshSettings { sizes: vec![
        FemMeshSize { id: "a".into(), target: Box::new(FemMeshTarget::Node { id: "n1".into() }), size: 0.1, radius: Some(0.5) },
        FemMeshSize { id: "b".into(), target: Box::new(FemMeshTarget::Element { id: "e1".into() }), size: 0.2, radius: None },
        FemMeshSize { id: "c".into(), target: Box::new(FemMeshTarget::Solid { id: "s1".into() }), size: 0.3, radius: None },
        FemMeshSize { id: "d".into(), target: Box::new(FemMeshTarget::Point { at: [0.0, 1.0, 2.0] }), size: 0.4, radius: None },
    ], size: Some(0.4), ..FemMeshSettings::default() };
    let wire = semio_framework_pack_json::to_json_string(&full);
    assert!(wire.contains(r#""target":{"kind":"solid","id":"s1"}"#), "{wire}");
    assert!(wire.contains(r#""target":{"kind":"point","at":[0.0,1.0,2.0]}"#) || wire.contains(r#""kind":"point""#), "{wire}");
    assert_eq!(mesh(&wire).unwrap(), full);
    assert!(mesh(r#"{"order":"cubic"}"#).is_err());
    assert!(mesh(r#"{"unknown":1}"#).is_err());
    assert!(mesh(r#"{"sizes":[{"id":"r","target":{"kind":"region","id":"r1"},"size":0.1}]}"#).is_err());
    assert!(mesh(r#"{"sizes":[{"id":"p","target":{"kind":"point","at":[1.0,2.0]},"size":0.1}]}"#).is_err());
}

#[test]
fn quadratic_order_is_refused_until_the_tet10_exists() {
    let quadratic = mesh(r#"{"order":"quadratic"}"#).unwrap();
    assert!(quadratic.violation().is_some());
    assert!(FemMeshSettings { order: FemElementOrder::Linear, ..FemMeshSettings::default() }.violation().is_none());
}

#[test]
fn the_mesh_ranges_are_enforced_at_their_boundaries() {
    let violation = |edit: &dyn Fn(&mut FemMeshSettings)| { let mut settings = FemMeshSettings::default(); edit(&mut settings); settings.violation() };
    assert!(violation(&|s| s.size = Some(0.0)).is_some() && violation(&|s| s.size = Some(1e-9)).is_none());
    assert!(violation(&|s| s.min_size = 0.0).is_some());
    assert!(violation(&|s| { s.min_size = 2.0; s.max_size = 1.0 }).is_some() && violation(&|s| { s.min_size = 1.0; s.max_size = 1.0 }).is_none());
    assert!(violation(&|s| s.growth_rate = 0.99).is_some() && violation(&|s| s.growth_rate = 1.0).is_none());
    assert!(violation(&|s| s.min_angle = 33.1).is_some() && violation(&|s| s.min_angle = 33.0).is_none() && violation(&|s| s.min_angle = -1.0).is_some());
    assert!(violation(&|s| s.max_elements = 0).is_some() && violation(&|s| s.max_elements = 1).is_none());
    assert!(violation(&|s| s.smoothing_iterations = 21).is_some() && violation(&|s| s.smoothing_iterations = 20).is_none());
    assert!(violation(&|s| s.singularities.corner_angle = 180.0).is_some() && violation(&|s| s.singularities.corner_angle = 360.0).is_some() && violation(&|s| s.singularities.corner_angle = 180.5).is_none());
    assert!(violation(&|s| s.singularities.size_ratio = 0.0).is_some() && violation(&|s| s.singularities.size_ratio = 1.0).is_none());
    assert!(violation(&|s| s.singularities.radius = Some(0.0)).is_some());
    assert!(violation(&|s| s.adaptive.target_error = 100.0).is_some() && violation(&|s| s.adaptive.target_error = 99.0).is_none());
    assert!(violation(&|s| s.adaptive.max_iterations = 0).is_some() && violation(&|s| s.adaptive.max_iterations = 11).is_some() && violation(&|s| s.adaptive.max_iterations = 10).is_none());
    let size = |id: &str, size: f64| FemMeshSize { id: id.into(), target: Box::new(FemMeshTarget::Node { id: "n".into() }), size, radius: None };
    assert!(violation(&|s| s.sizes = vec![size("a", 0.0)]).is_some());
    assert!(violation(&|s| s.sizes = vec![size("a", 0.1), size("a", 0.2)]).is_some());
    assert!(violation(&|s| s.sizes = vec![size("", 0.1)]).is_some());
    assert!(violation(&|s| s.sizes = vec![FemMeshSize { target: Box::new(FemMeshTarget::Point { at: [0.0, f64::NAN, 0.0] }), ..size("p", 0.1) }]).is_some());
    assert!(violation(&|s| s.sizes = vec![FemMeshSize { target: Box::new(FemMeshTarget::Solid { id: String::new() }), ..size("q", 0.1) }]).is_some());
}

#[test]
fn the_analysis_solver_fields_are_ranged_defaulted_and_omitted_from_the_wire_when_absent() {
    let defaulted = semio_framework_pack_json::to_json_string(&FemAnalysisSettings::default());
    assert!(defaulted.contains("modalCount") && !defaulted.contains("solver") && !defaulted.contains("tolerance") && !defaulted.contains("formulation"), "{defaulted}");
    assert!(FemAnalysisSettings { tolerance: Some(0.0), ..FemAnalysisSettings::default() }.violation().is_some());
    assert!(FemAnalysisSettings { max_iterations: Some(0), ..FemAnalysisSettings::default() }.violation().is_some());
    assert!(FemAnalysisSettings { residual_limit: Some(-1.0), ..FemAnalysisSettings::default() }.violation().is_some());
    assert!(FemAnalysisSettings { eigen_tolerance: Some(f64::NAN), ..FemAnalysisSettings::default() }.violation().is_some());
    assert!(FemAnalysisSettings { eigen_max_iterations: Some(0), ..FemAnalysisSettings::default() }.violation().is_some());
    let wire = r#"{"modalCount":2,"bucklingCount":2,"deformationScale":10.0,"solver":"iterative","preconditioner":"jacobi"}"#;
    let settings = semio_framework_pack_json::from_json_str::<FemAnalysisSettings>(wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!((settings.solver(), settings.preconditioner(), settings.tolerance()), (FemSolver::Iterative, FemPreconditioner::Jacobi, 1e-8));
    assert!(settings.violation().is_none());
}

#[test]
fn the_physics_fingerprint_follows_the_effective_mesh_and_ignores_an_absent_one() {
    let fingerprint = |mesh: Option<FemMeshSettings>| {
        let snapshot = Fem3dSnapshot::from_reference(Fem3dSnapshotValue { mesh, ..Default::default() }).unwrap();
        let digest = snapshot.physics_fingerprint();
        semio_s_fem_receiving::cold::retire(snapshot);
        digest
    };
    assert_eq!(fingerprint(None), fingerprint(Some(FemMeshSettings::default())));
    assert_ne!(fingerprint(None), fingerprint(Some(FemMeshSettings { size: Some(0.25), ..FemMeshSettings::default() })));
}

#[test]
fn the_document_schema_declares_the_mesh_property_and_the_linear_only_order() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../🔣️.json")).unwrap();
    assert_eq!(schema["properties"]["mesh"]["$ref"], "#/$defs/FemMeshSettings");
    let settings = &schema["$defs"]["FemMeshSettings"]["properties"];
    assert_eq!(settings["order"]["enum"], serde_json::json!(["linear"]));
    let kinds: Vec<&str> = schema["$defs"]["FemMeshTarget"]["oneOf"].as_array().unwrap().iter().map(|variant| variant["properties"]["kind"]["const"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["node", "element", "solid", "point"]);
    let analysis = schema["$defs"]["FemAnalysisSettings"]["properties"].as_object().unwrap();
    assert!(!analysis.contains_key("formulation"));
    for field in FemAnalysisSettings::ANALYSIS_FIELDS.iter().filter(|field| field.name != "formulation") {
        assert!(analysis.contains_key(field.name), "{}", field.name);
    }
    assert_eq!(analysis.len(), FemAnalysisSettings::ANALYSIS_FIELDS.len() - 1);
}
