use super::*;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAdaptiveSettings, FemAnalysisSettings, FemDof, FemLoadCase, FemMeshSize, FemRegion, FemSingularitySettings, FemSupport};
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_node::planar::FemNodeValue;

fn node(id: &str, x: f64, y: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y }
}

fn size(id: &str, target: FemMeshTarget, size: f64, radius: Option<f64>) -> FemMeshSize {
    FemMeshSize { id: id.into(), target: Box::new(target), size, radius }
}

fn document(mesh: Option<FemMeshSettings>) -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![node("a", 0.0, 0.0), node("b", 4.0, 0.0), node("c", 4.0, 2.0)],
        elements: vec![FemElement::Beam { id: "e1".into(), start: "a".into(), end: "b".into(), material_id: "steel".into(), section_id: "s".into() }],
        regions: vec![FemRegion { id: "r1".into(), name: "slab".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 2.0]], holes: vec![], thickness: 0.1, material_id: "steel".into(), mesh_size: 1.0 }],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "steel".into(), e: 210e9, nu: 0.3, rho: 7850.0 }],
        sections: vec![],
        supports: vec![FemSupport { id: "s1".into(), node_id: "a".into(), fixed: vec![FemDof::Tx, FemDof::Ty] }, FemSupport { id: "s2".into(), node_id: "a".into(), fixed: vec![FemDof::Rz] }, FemSupport { id: "s3".into(), node_id: "ghost".into(), fixed: vec![FemDof::Tx] }],
        load_cases: vec![
            FemLoadCase { id: "dead".into(), name: "dead".into(), loads: vec![FemLoad::Nodal { id: "l1".into(), node_id: "c".into(), dof: FemDof::Ty, value: -1.0 }, FemLoad::MemberUdl { id: "l2".into(), element_id: "e1".into(), wx: 0.0, wy: -1.0 }], self_weight: false },
            FemLoadCase { id: "live".into(), name: "live".into(), loads: vec![FemLoad::Nodal { id: "l1".into(), node_id: "c".into(), dof: FemDof::Tx, value: 1.0 }, FemLoad::Nodal { id: "l3".into(), node_id: "b".into(), dof: FemDof::Ty, value: 1.0 }], self_weight: false },
        ],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh,
    }
}

#[test]
fn a_document_without_mesh_settings_converts_to_the_schema_defaults_and_collects_the_singularity_candidates() {
    let controls = mesh_controls(&document(None));
    assert_eq!((controls.order, controls.size, controls.min_size, controls.max_size), (FemElementOrder::Linear, None, 0.001, 10.0));
    assert_eq!((controls.growth_rate, controls.min_angle_deg, controls.max_elements, controls.smoothing_iterations), (1.3, 25.0, 50000, 3));
    assert_eq!(controls.singularities, SingularityControlsInput { mode: FemSingularityMode::Refine, corner_angle_deg: 200.0, size_ratio: 0.2, radius: None, point_loads: true, point_supports: true });
    assert!(controls.sources.is_empty());
    assert_eq!(controls.load_points, vec![[4.0, 2.0], [4.0, 0.0]], "nodal loads only, each node once");
    assert_eq!(controls.support_points, vec![[0.0, 0.0]], "each supported node once, a dangling support is dropped");
}

#[test]
fn node_element_region_and_point_targets_resolve_into_point_and_segment_sources() {
    let mesh = FemMeshSettings {
        order: FemElementOrder::Quadratic,
        size: Some(0.5),
        singularities: FemSingularitySettings { radius: Some(0.8), ..FemSingularitySettings::default() },
        adaptive: FemAdaptiveSettings::default(),
        sizes: vec![
            size("n", FemMeshTarget::Node { id: "c".into() }, 0.1, Some(0.4)),
            size("e", FemMeshTarget::Element { id: "e1".into() }, 0.2, None),
            size("r", FemMeshTarget::Region { id: "r1".into() }, 0.3, None),
            size("p", FemMeshTarget::Point { at: [1.0, 1.0] }, 0.05, None),
        ],
        ..FemMeshSettings::default()
    };
    let controls = mesh_controls(&document(Some(mesh)));
    assert_eq!((controls.order, controls.size, controls.singularities.radius), (FemElementOrder::Quadratic, Some(0.5), Some(0.8)));
    assert_eq!(controls.sources, vec![
        SizeSourceInput::Point { at: [4.0, 2.0], size: 0.1, radius: Some(0.4) },
        SizeSourceInput::Segment { a: [0.0, 0.0], b: [4.0, 0.0], size: 0.2, radius: None },
        SizeSourceInput::Segment { a: [0.0, 0.0], b: [4.0, 0.0], size: 0.3, radius: None },
        SizeSourceInput::Segment { a: [4.0, 0.0], b: [4.0, 2.0], size: 0.3, radius: None },
        SizeSourceInput::Segment { a: [4.0, 2.0], b: [0.0, 0.0], size: 0.3, radius: None },
        SizeSourceInput::Point { at: [1.0, 1.0], size: 0.05, radius: None },
    ]);
}

#[test]
fn a_size_whose_target_the_document_no_longer_has_contributes_no_source() {
    let mesh = FemMeshSettings { sizes: vec![size("n", FemMeshTarget::Node { id: "gone".into() }, 0.1, None), size("e", FemMeshTarget::Element { id: "gone".into() }, 0.1, None), size("r", FemMeshTarget::Region { id: "gone".into() }, 0.1, None)], ..FemMeshSettings::default() };
    assert!(mesh_controls(&document(Some(mesh))).sources.is_empty());
}
