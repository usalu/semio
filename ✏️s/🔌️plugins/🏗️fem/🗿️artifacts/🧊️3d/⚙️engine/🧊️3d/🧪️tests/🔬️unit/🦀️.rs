use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::{persist, Persisted};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMaterialValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemNodeValue;
use crate::fem3d_engine::modal_buckling;
use semio_s_fem_model::Dof;
use semio_s_fem_model::ElementResult;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemAnalysisSettings;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemCombination;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoadCase;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSection;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use std::collections::BTreeMap;

// #region 🔖️Fixtures
fn cantilever_fixture() -> (Persisted, f64, f64, f64, f64, f64) {
    let e = 210e9;
    let g = 80.77e9;
    let a = 0.00538;
    let iy = 0.0000369;
    let iz = 0.0000133;
    let j = 0.00000060;
    let l = 3.0;
    let p = 5000.0;
    let doc = persist(Fem3dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n1".into(), x: 0.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n2".into(), x: l, y: 0.0, z: 0.0 }],
        elements: vec![FemElement::Frame { id: "e1".into(), start: "n1".into(), end: "n2".into(), material_id: "steel".into(), section_id: "hea200".into(), roll: 0.0 }],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "Steel".into(), e, g, nu: 0.3, rho: 7850.0 , alpha: 0.0}],
        sections: vec![FemSection { id: "hea200".into(), name: "HEA200".into(), area: a, iy, iz, j }],
        solids: vec![],
        supports: vec![FemSupport { id: "s1".into(), node_id: "n1".into(), fixed: FemDof::ALL.to_vec(), spring: Default::default(), face: Default::default() }],
        load_cases: vec![FemLoadCase { id: "point".into(), name: "Point Load".into(), loads: vec![semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad::Nodal { id: "l1".into(), node_id: "n2".into(), dof: FemDof::Tz, value: -p }], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(), mesh: None,
    });
    (doc, e, iy, l, p, iz)
}

/// 🔺️ A free 3D joint needs at least 3 non-coplanar bars to be kinematically determinate — two
/// bars only span a plane, leaving one direction with zero stiffness (a mechanism). Hence n4/b3.
fn truss_fixture() -> Persisted {
    persist(Fem3dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n1".into(), x: 0.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n2".into(), x: 2.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n3".into(), x: 1.0, y: 1.0, z: 2.0 }, FemNodeValue { id: "n4".into(), x: 1.0, y: -1.0, z: 0.0 }],
        elements: vec![
            FemElement::Bar { id: "b1".into(), start: "n1".into(), end: "n3".into(), material_id: "steel".into(), section_id: "rod".into() },
            FemElement::Bar { id: "b2".into(), start: "n2".into(), end: "n3".into(), material_id: "steel".into(), section_id: "rod".into() },
            FemElement::Bar { id: "b3".into(), start: "n4".into(), end: "n3".into(), material_id: "steel".into(), section_id: "rod".into() },
        ],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "Steel".into(), e: 210e9, g: 80.77e9, nu: 0.3, rho: 7850.0 , alpha: 0.0}],
        sections: vec![FemSection { id: "rod".into(), name: "Rod".into(), area: 0.001, iy: 1e-6, iz: 1e-6, j: 1e-6 }],
        solids: vec![],
        supports: vec![
            FemSupport { id: "s1".into(), node_id: "n1".into(), fixed: FemDof::ALL.to_vec(), spring: Default::default(), face: Default::default() },
            FemSupport { id: "s2".into(), node_id: "n2".into(), fixed: FemDof::ALL.to_vec(), spring: Default::default(), face: Default::default() },
            FemSupport { id: "s3".into(), node_id: "n4".into(), fixed: FemDof::ALL.to_vec(), spring: Default::default(), face: Default::default() },
        ],
        load_cases: vec![FemLoadCase { id: "drop".into(), name: "Drop".into(), loads: vec![semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad::Nodal { id: "l1".into(), node_id: "n3".into(), dof: FemDof::Tz, value: -1000.0 }], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(), mesh: None,
    })
}

/// 🧱️ A 2m x 1m x 0.5m slab footprint at the origin, meshed at `mesh_size`, with all 4 footprint
/// corners as pre-placed document nodes fully fixed in translation (`Tet4` has no rotational DOF) —
/// mirrors `fem_2d`'s `rectangle_region_doc` fixture pattern for `FemSolid`.
fn solid_slab_doc() -> Persisted {
    persist(Fem3dSnapshotValue {
        nodes: vec![FemNodeValue { id: "sc0".into(), x: 0.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "sc1".into(), x: 2.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "sc2".into(), x: 2.0, y: 1.0, z: 0.0 }, FemNodeValue { id: "sc3".into(), x: 0.0, y: 1.0, z: 0.0 }],
        elements: vec![],
        materials: vec![FemMaterialValue { id: "concrete".into(), name: "Concrete".into(), e: 30e9, g: 12.5e9, nu: 0.2, rho: 2400.0 , alpha: 0.0}],
        sections: vec![],
        solids: vec![FemSolid { id: "sol1".into(), name: "Slab".into(), outline: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 0.5, layers: 1, mesh_size: 1.0, material_id: "concrete".into(), axis: semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis::Z }],
        supports: vec![
            FemSupport { id: "s1".into(), node_id: "sc0".into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() },
            FemSupport { id: "s2".into(), node_id: "sc1".into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() },
            FemSupport { id: "s3".into(), node_id: "sc2".into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() },
            FemSupport { id: "s4".into(), node_id: "sc3".into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() },
        ],
        load_cases: vec![FemLoadCase { id: "self".into(), name: "Self Weight".into(), loads: vec![], self_weight: true }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(), mesh: None,
    })
}

fn source(kind: &str, id: &str) -> String {
    semio_s_fem_analyses_model::encode_result_source_parts(kind, id).unwrap()
}
// #endregion 🔖️Fixtures

// #region 🔖️BuildModel
#[test]
fn build_model_rejects_dangling_material() {
    let (mut doc, ..) = cantilever_fixture();
    if let FemElement::Frame { material_id, .. } = &mut doc.elements[0] {
        *material_id = "missing".into();
    }
    let err = build_model(&doc, "point").unwrap_err();
    assert!(err.to_string().contains("missing"), "error should name the dangling id: {err}");
}

#[test]
fn build_model_rejects_dangling_section() {
    let (mut doc, ..) = cantilever_fixture();
    if let FemElement::Frame { section_id, .. } = &mut doc.elements[0] {
        *section_id = "missing".into();
    }
    let err = build_model(&doc, "point").unwrap_err();
    assert!(err.to_string().contains("missing"), "error should name the dangling id: {err}");
}

#[test]
fn build_model_rejects_dangling_node() {
    let (mut doc, ..) = cantilever_fixture();
    if let FemElement::Frame { end, .. } = &mut doc.elements[0] {
        *end = "missing".into();
    }
    let err = build_model(&doc, "point").unwrap_err();
    assert!(err.to_string().contains("missing"), "error should name the dangling id: {err}");
}
// #endregion 🔖️BuildModel

// #region 🔖️CantileverBenchmark
#[test]
fn cantilever_tip_load_matches_analytical_solution() {
    let (doc, e, iy, l, p, _iz) = cantilever_fixture();
    let result = fem3d_solve(&doc, "point").expect("solves");

    let expected_deflection = p * l.powi(3) / (3.0 * e * iy);
    let expected_rotation = p * l.powi(2) / (2.0 * e * iy);
    let expected_base_moment = p * l;

    let n2 = result.displacements.iter().find(|d| d.node_id == "n2").unwrap();
    let deflection = n2.values[Dof::Tz.index()].abs();
    let rotation = n2.values[Dof::Ry.index()].abs();
    assert!((deflection - expected_deflection).abs() / expected_deflection < 0.01, "deflection {deflection} vs {expected_deflection}");
    assert!((rotation - expected_rotation).abs() / expected_rotation < 0.01, "rotation {rotation} vs {expected_rotation}");

    let reaction_tz = result.reactions.iter().find(|r| r.node_id == "n1" && r.dof == Dof::Tz).unwrap();
    assert!((reaction_tz.value - p).abs() < p * 0.01 || (reaction_tz.value + p).abs() < p * 0.01, "reaction {}", reaction_tz.value);
    assert!((reaction_tz.value + (-p)).abs() < p * 0.01, "reaction + applied load should be ~0: {}", reaction_tz.value);

    let reaction_ry = result.reactions.iter().find(|r| r.node_id == "n1" && r.dof == Dof::Ry).unwrap();
    assert!((reaction_ry.value.abs() - expected_base_moment).abs() / expected_base_moment < 0.01, "base moment {} vs {}", reaction_ry.value, expected_base_moment);

    let (_, element_result) = result.elements.iter().find(|(id, _)| id == "e1").unwrap();
    match element_result {
        ElementResult::Beam { stations } => {
            let base = stations.first().unwrap();
            let tip = stations.last().unwrap();
            let base_tol = (expected_base_moment * 0.01).max(1.0);
            assert!((base.m.abs() - expected_base_moment).abs() < base_tol, "base moment {} vs {}", base.m, expected_base_moment);
            assert!(tip.m.abs() < base_tol, "tip moment should be ~0: {}", tip.m);
        }
        _ => panic!("expected beam result"),
    }
}

#[test]
fn truss_3d_solve_is_finite_and_balanced() {
    let doc = truss_fixture();
    let result = fem3d_solve(&doc, "drop").expect("solves");
    for &v in &result.checks.reaction_sum {
        assert!(v.abs() < 1e-6, "reaction_sum should balance the applied load: {:?}", result.checks.reaction_sum);
    }
    for (_, element_result) in &result.elements {
        match element_result {
            ElementResult::Bar { n } => {
                assert!(n.is_finite());
                assert!(n.abs() > 1e-6, "bar force should be nonzero under load");
            }
            _ => panic!("expected bar result"),
        }
    }
}

#[test]
fn fem3d_solve_unknown_case_id_errors() {
    let (doc, ..) = cantilever_fixture();
    let err = fem3d_solve(&doc, "missing-case").unwrap_err();
    assert!(err.contains("load case not found"), "error was: {err}");
}
// #endregion 🔖️CantileverBenchmark

// #region 🔖️SolveAll
#[test]
fn fem3d_solve_all_returns_case_and_combination_results() {
    let (mut doc, ..) = cantilever_fixture();
    doc.load_cases.push(FemLoadCase { id: "point2".into(), name: "Point Load 2".into(), loads: vec![semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad::Nodal { id: "l2".into(), node_id: "n2".into(), dof: FemDof::Tz, value: -2000.0 }], self_weight: false });
    doc.combinations = vec![FemCombination { id: "uls".into(), name: "ULS".into(), terms: BTreeMap::from([("point".into(), 1.35), ("point2".into(), 1.0)]) }];

    let results = fem3d_solve_all(&doc).expect("solves");
    let mut keys: Vec<&String> = results.keys().collect();
    keys.sort();
    let mut expected_keys = vec![source("loadCase", "point"), source("loadCase", "point2"), source("combination", "uls")];
    expected_keys.sort();
    assert_eq!(keys, expected_keys.iter().collect::<Vec<_>>(), "expected exactly the case and combination ids");

    let point = results.get(&source("loadCase", "point")).unwrap();
    let point2 = results.get(&source("loadCase", "point2")).unwrap();
    let uls = results.get(&source("combination", "uls")).unwrap();
    for pd in &point.displacements {
        let p2d = point2.displacements.iter().find(|d| d.node_id == pd.node_id).unwrap();
        let ud = uls.displacements.iter().find(|d| d.node_id == pd.node_id).unwrap();
        for k in 0..6 {
            let expected = 1.35 * pd.values[k] + 1.0 * p2d.values[k];
            assert!((ud.values[k] - expected).abs() < 1e-8, "combo displacement mismatch at {} dof {k}: {} vs {}", pd.node_id, ud.values[k], expected);
        }
    }
}

#[test]
fn self_weight_case_produces_nonzero_reactions() {
    let (mut doc, _e, _iy, l, _p, _iz) = cantilever_fixture();
    let (area, rho) = (doc.sections[0].area, doc.materials.get().get(0).expect("material").rho);
    doc.load_cases = vec![FemLoadCase { id: "self".into(), name: "Self Weight".into(), loads: vec![], self_weight: true }];

    let results = fem3d_solve_all(&doc).expect("solves");
    let result = results.get(&source("loadCase", "self")).unwrap();

    let total_tz_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Tz).map(|r| r.value).sum();
    let expected = rho * area * l * 9.81;
    assert!(total_tz_reaction.abs() > 1e-6, "self-weight reaction should be nonzero");
    assert!((total_tz_reaction - expected).abs() / expected < 0.02, "reaction sum {total_tz_reaction} vs expected {expected}");
}

/// 🌬️ A `FemLoad::MemberUdl` on the cantilever fixture's `Frame3`: base shear must equal the
/// classical `wL` total, same benchmark `elements3d::tests::frame3_udl_cantilever_matches_hand_calc`
/// checks headlessly, now exercised through the document bridge's load translation.
#[test]
fn member_udl_load_matches_total_wl() {
    let (mut doc, _e, _iy, l, _p, _iz) = cantilever_fixture();
    let w = 800.0;
    doc.load_cases = vec![FemLoadCase { id: "udl".into(), name: "UDL".into(), loads: vec![semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad::MemberUdl { id: "u1".into(), element_id: "e1".into(), wx: 0.0, wy: 0.0, wz: -w }], self_weight: false }];
    let results = fem3d_solve_all(&doc).expect("solves");
    let result = results.get(&source("loadCase", "udl")).unwrap();
    let total_tz_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Tz).map(|r| r.value).sum();
    let expected = w * l;
    assert!((total_tz_reaction - expected).abs() / expected < 1e-6, "reaction sum {total_tz_reaction} vs expected {expected}");
}
// #endregion 🔖️SolveAll

// #region 🔖️Solids
#[test]
fn solid_self_weight_matches_total_mass_times_gravity() {
    let doc = solid_slab_doc();
    let results = fem3d_solve_all(&doc).expect("solid self-weight solves");
    let result = results.get(&source("loadCase", "self")).unwrap();
    let total_tz_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Tz).map(|r| r.value).sum();
    let (footprint_area, height, rho, g) = (2.0 * 1.0, 0.5, 2400.0, 9.81);
    let expected = rho * footprint_area * height * g;
    assert!((total_tz_reaction - expected).abs() / expected < 1e-6, "reaction sum {total_tz_reaction} vs expected {expected}");
}

/// ⚖️ A uniform pressure over the solid's top face must balance EXACTLY (mesh-independent, since
/// tributary-area nodal loads sum to `pressure * footprintArea` regardless of triangulation) —
/// possible only now that `fem_3d` meshes solids at all.
#[test]
fn solid_area_load_matches_pressure_times_footprint_area() {
    let mut doc = solid_slab_doc();
    doc.load_cases = vec![FemLoadCase { id: "pressure".into(), name: "Pressure".into(), loads: vec![semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad::Area { id: "a1".into(), solid_id: "sol1".into(), pressure: 8000.0 }], self_weight: false }];
    let results = fem3d_solve_all(&doc).expect("solid pressure load solves");
    let result = results.get(&source("loadCase", "pressure")).unwrap();
    let total_tz_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Tz).map(|r| r.value).sum();
    let expected = 8000.0 * 2.0 * 1.0;
    assert!((total_tz_reaction - expected).abs() / expected < 1e-6, "reaction sum {total_tz_reaction} vs expected {expected}");
}

/// 🌀️ LAW (F2): a slab of the demo's size (`10..12 x 0..2`, mesh size 1) turned about its own centroid by ANY angle still
/// meshes — the previews and the solver mesh it into the same positive-area tets — and keeps its area and volume, so a
/// ring turn can never void the model view or fail the analysis.
#[test]
fn a_turned_slab_always_meshes_with_its_area_and_volume() {
    let (area, height) = (4.0, 0.5);
    let mut doc = solid_slab_doc();
    let mut failures = Vec::new();
    for step in 0..=360 {
        let angle = step as f64 * std::f64::consts::TAU / 360.0;
        let (sin, cos) = angle.sin_cos();
        doc.solids[0].outline = [[10.0, 0.0], [12.0, 0.0], [12.0, 2.0], [10.0, 2.0]].iter().map(|p| [11.0 + (p[0] - 11.0) * cos - (p[1] - 1.0) * sin, 1.0 + (p[0] - 11.0) * sin + (p[1] - 1.0) * cos]).collect();
        doc.solids[0].height = height;
        match meshing::mesh_solids(&doc) {
            Err(error) => failures.push(format!("{step} deg: {error:?}")),
            Ok((_, meshes)) => {
                let volume: f64 = meshes[0].tets.iter().map(|tet| {
                    let p = |index: u32| meshes[0].points[tet[index as usize] as usize];
                    let (a, b, c, d) = (p(0), p(1), p(2), p(3));
                    let (u, v, w) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]], [d[0] - a[0], d[1] - a[1], d[2] - a[2]]);
                    ((u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0]) + u[2] * (v[0] * w[1] - v[1] * w[0])) / 6.0).abs()
                }).sum();
                if (volume - area * height).abs() > 1e-6 {
                    failures.push(format!("{step} deg: volume {volume}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} of 361 turns failed: {failures:?}", failures.len());
}
// #endregion 🔖️Solids

// #region 🔖️ExampleFixture
/// 🧾️ Cross-cutting within the module engine: solves + meshes + nodal-stresses + buckles the
/// bundled default example fixture in one pass — kept here (rather than split per sub-module) since
/// it exercises `build_model`/`fem3d_solve_all` (this file), `fem3d_mesh_preview`/
/// `fem3d_nodal_von_mises` (`mesh_preview.rs`) and `fem3d_buckling` (`modal_buckling.rs`) together.
#[test]
fn example_fixture_parses() {
    let doc = Persisted::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::FEM3D_EXAMPLE_TEXT).expect("example fixture parses"));
    assert_eq!(doc.nodes.len(), 16);
    assert_eq!(doc.elements.len(), 16);
    assert_eq!(doc.solids.len(), 1);
    let result = fem3d_solve(&doc, "dead").expect("example fixture solves");
    assert!(result.checks.residual_norm < 1e-6);

    let all_results = fem3d_solve_all(&doc).expect("example fixture solves all");
    assert!(all_results.contains_key(&source("loadCase", "dead")), "expected dead case result");
    assert!(all_results.contains_key(&source("loadCase", "live")), "expected live case result");
    assert!(all_results.contains_key(&source("combination", "uls")), "expected uls combination result");
    let dead = all_results.get(&source("loadCase", "dead")).expect("expected dead case result (solid area load + member UDL + self-weight)");
    assert!(dead.checks.residual_norm < 1e-6, "residual {}", dead.checks.residual_norm);

    let previews = crate::fem3d_engine::mesh_preview::fem3d_mesh_preview(&doc).expect("mesh preview succeeds");
    assert_eq!(previews.len(), 1);
    assert!(!previews[0].tets.is_empty(), "expected at least one tet");
    assert!(!previews[0].boundary_tris.is_empty(), "expected boundary triangles");

    let averaged = crate::fem3d_engine::mesh_preview::fem3d_nodal_von_mises(&doc, "dead").expect("nodal von mises solves");
    assert!(!averaged.is_empty(), "expected at least one averaged nodal value");
    for v in averaged.values() {
        assert!(v.is_finite() && *v >= 0.0, "von mises {v} should be finite and non-negative");
    }

    let buckling = modal_buckling::fem3d_buckling(&doc, "dead").expect("buckling resolves for the dead case's compressed column");
    assert!(buckling.factors.iter().all(|factor| factor.is_finite() && *factor > 1.0), "expected finite positive load factors: {:?}", buckling.factors);
    assert!(buckling.factors.windows(2).all(|pair| pair[0] <= pair[1]), "expected ordered load factors: {:?}", buckling.factors);
}
// #endregion 🔖️ExampleFixture
