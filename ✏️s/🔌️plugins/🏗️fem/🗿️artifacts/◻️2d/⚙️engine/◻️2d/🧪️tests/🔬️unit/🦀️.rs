use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::{drain, with};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_fem_model::Dof;
use semio_s_fem_model::ElementResult;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemAnalysisSettings;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemCombination;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemCombinationTerm;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoadCase;
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_node::planar::FemNodeValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSection;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupport;

// #region 🔖️Fixtures
fn simply_supported_beam_doc() -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n1".into(), x: 0.0, y: 0.0 }, FemNodeValue { id: "n2".into(), x: 6.0, y: 0.0 }],
        elements: vec![FemElement::Beam { id: "e1".into(), start: "n1".into(), end: "n2".into(), material_id: "steel".into(), section_id: "ipe300".into() }],
        regions: vec![],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "steel".into(), e: 210e9, nu: 0.3, rho: 7850.0, alpha: 0.0 }],
        sections: vec![FemSection { id: "ipe300".into(), name: "ipe300".into(), area: 0.005381, iy: 8.356e-5 }],
        supports: vec![FemSupport { id: "s1".into(), node_id: "n1".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: Default::default() }, FemSupport { id: "s2".into(), node_id: "n2".into(), fixed: vec![FemDof::Ty], spring: Default::default(), edge: Default::default() }],
        load_cases: vec![FemLoadCase { id: "dead".into(), name: "dead".into(), loads: vec![FemLoad::MemberUdl { id: "l1".into(), element_id: "e1".into(), wx: 0.0, wy: -10000.0 }], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    }
}

fn simply_supported_beam_two_span_doc() -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n1".into(), x: 0.0, y: 0.0 }, FemNodeValue { id: "n2".into(), x: 3.0, y: 0.0 }, FemNodeValue { id: "n3".into(), x: 6.0, y: 0.0 }],
        elements: vec![
            FemElement::Beam { id: "e1".into(), start: "n1".into(), end: "n2".into(), material_id: "steel".into(), section_id: "ipe300".into() },
            FemElement::Beam { id: "e2".into(), start: "n2".into(), end: "n3".into(), material_id: "steel".into(), section_id: "ipe300".into() },
        ],
        regions: vec![],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "steel".into(), e: 210e9, nu: 0.3, rho: 7850.0, alpha: 0.0 }],
        sections: vec![FemSection { id: "ipe300".into(), name: "ipe300".into(), area: 0.005381, iy: 8.356e-5 }],
        supports: vec![FemSupport { id: "s1".into(), node_id: "n1".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: Default::default() }, FemSupport { id: "s2".into(), node_id: "n3".into(), fixed: vec![FemDof::Ty], spring: Default::default(), edge: Default::default() }],
        load_cases: vec![FemLoadCase {
            id: "dead".into(),
            name: "dead".into(),
            loads: vec![FemLoad::MemberUdl { id: "l1".into(), element_id: "e1".into(), wx: 0.0, wy: -10000.0 }, FemLoad::MemberUdl { id: "l2".into(), element_id: "e2".into(), wx: 0.0, wy: -10000.0 }],
            self_weight: false,
        }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    }
}

fn truss_doc() -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n1".into(), x: 0.0, y: 0.0 }, FemNodeValue { id: "n2".into(), x: 4.0, y: 0.0 }, FemNodeValue { id: "n3".into(), x: 4.0, y: 3.0 }],
        elements: vec![
            FemElement::Bar { id: "e1".into(), start: "n1".into(), end: "n3".into(), material_id: "steel".into(), section_id: "rod".into() },
            FemElement::Bar { id: "e2".into(), start: "n2".into(), end: "n3".into(), material_id: "steel".into(), section_id: "rod".into() },
        ],
        regions: vec![],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "steel".into(), e: 210e9, nu: 0.3, rho: 7850.0, alpha: 0.0 }],
        sections: vec![FemSection { id: "rod".into(), name: "rod".into(), area: 0.001, iy: 0.0 }],
        supports: vec![FemSupport { id: "s1".into(), node_id: "n1".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: Default::default() }, FemSupport { id: "s2".into(), node_id: "n2".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: Default::default() }],
        load_cases: vec![FemLoadCase {
            id: "dead".into(),
            name: "dead".into(),
            loads: vec![FemLoad::Nodal { id: "l1".into(), node_id: "n3".into(), dof: FemDof::Ty, value: -1000.0 }, FemLoad::Nodal { id: "l2".into(), node_id: "n3".into(), dof: FemDof::Tx, value: -500.0 }],
            self_weight: false,
        }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    }
}

/// 🟩️ A 4x2m rectangular region (steel, 0.02m thick, 1m mesh) whose 4 corners are pre-placed as
/// document nodes (so `build_nodes_and_elements`'s exact-position reuse binds the mesh boundary
/// to them) — 2 adjacent corners fully pinned, enough to remove all 3 in-plane rigid-body modes.
fn rectangle_region_doc() -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![FemNodeValue { id: "c0".into(), x: 0.0, y: 0.0 }, FemNodeValue { id: "c1".into(), x: 4.0, y: 0.0 }, FemNodeValue { id: "c2".into(), x: 4.0, y: 2.0 }, FemNodeValue { id: "c3".into(), x: 0.0, y: 2.0 }],
        elements: vec![],
        regions: vec![FemRegion { id: "r1".into(), name: "slab".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]], holes: vec![], thickness: 0.02, material_id: "steel".into(), mesh_size: 1.0 }],
        materials: vec![FemMaterialValue { id: "steel".into(), name: "steel".into(), e: 210e9, nu: 0.3, rho: 7850.0, alpha: 0.0 }],
        sections: vec![],
        supports: vec![FemSupport { id: "s1".into(), node_id: "c0".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: Default::default() }, FemSupport { id: "s2".into(), node_id: "c1".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: Default::default() }],
        load_cases: vec![FemLoadCase { id: "self".into(), name: "self weight".into(), loads: vec![], self_weight: true }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    }
}

/// 🕳️ Same rectangle as `rectangle_region_doc` but with a small square hole near the center.
fn rectangle_with_hole_region_doc() -> Fem2dSnapshotValue {
    let mut doc = rectangle_region_doc();
    doc.regions[0].holes = vec![vec![[1.5, 0.75], [2.5, 0.75], [2.5, 1.25], [1.5, 1.25]]];
    doc
}
// #endregion 🔖️Fixtures

// #region 🔖️BuildModel
#[test]
fn build_model_reports_dangling_material() {
    let mut doc = persisted::persist(&simply_supported_beam_doc());
    let mut empty = Fem2dSnapshot::default();
    std::mem::swap(&mut doc.materials, &mut empty.materials);
    let result = build_model(&doc, "dead");
    drain(doc);
    drain(empty);
    let err = result.unwrap_err();
    assert!(err.to_string().contains("material"), "unexpected error: {err}");
}

#[test]
fn build_model_reports_dangling_section() {
    let mut doc = persisted::persist(&simply_supported_beam_doc());
    doc.sections.clear();
    let err = build_model(&doc, "dead").unwrap_err();
    drain(doc);
    assert!(err.to_string().contains("section"), "unexpected error: {err}");
}

#[test]
fn build_model_reports_dangling_node() {
    let mut doc = persisted::persist(&simply_supported_beam_doc());
    let mut empty = Fem2dSnapshot::default();
    std::mem::swap(&mut doc.nodes, &mut empty.nodes);
    let result = build_model(&doc, "dead");
    drain(doc);
    drain(empty);
    let err = result.unwrap_err();
    assert!(err.to_string().contains("node"), "unexpected error: {err}");
}
// #endregion 🔖️BuildModel

// #region 🔖️Regions
#[test]
fn build_model_meshes_region_and_solves() {
    let doc = rectangle_region_doc();
    let result = with(&doc, |d| fem2d_solve(d, "self")).expect("region solves");
    assert!(result.checks.residual_norm < 1e-6, "residual {}", result.checks.residual_norm);
}

/// 🌀️ LAW (F2): a region turned about its centre by ANY whole degree still builds its model — the gumball ring turn of a
/// region can never leave it unmeshable (the lattice once stranded a boundary edge at about 45°).
#[test]
fn a_turned_region_always_meshes() {
    let mut failures = Vec::new();
    for degrees in 0..=360 {
        let (sin, cos) = (degrees as f64).to_radians().sin_cos();
        let mut doc = rectangle_region_doc();
        doc.regions[0].outline = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]].iter().map(|p| [2.0 + (p[0] - 2.0) * cos - (p[1] - 1.0) * sin, 1.0 + (p[0] - 2.0) * sin + (p[1] - 1.0) * cos]).collect();
        if let Err(error) = with(&doc, |d| build_model(d, "self").map(|model| model.nodes.len())) {
            failures.push(format!("{degrees} deg: {error:?}"));
        }
    }
    assert!(failures.is_empty(), "{} of 361 turns failed: {failures:?}", failures.len());
}

#[test]
fn region_with_hole_meshes_and_solves() {
    let doc = rectangle_with_hole_region_doc();
    let result = with(&doc, |d| fem2d_solve(d, "self")).expect("region with hole solves");
    assert!(result.checks.residual_norm < 1e-6, "residual {}", result.checks.residual_norm);
}

#[test]
fn area_load_on_region_produces_reactions() {
    let mut doc = rectangle_region_doc();
    doc.load_cases = vec![FemLoadCase { id: "pressure".into(), name: "pressure".into(), loads: vec![FemLoad::Area { id: "a1".into(), region_id: "r1".into(), pressure: 5000.0 }], self_weight: false }];
    let result = with(&doc, |d| fem2d_solve(d, "pressure")).expect("area load solves");
    assert!(result.checks.residual_norm < 1e-6, "residual {}", result.checks.residual_norm);

    let total_ty_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Ty).map(|r| r.value).sum();
    let region_area = 4.0 * 2.0;
    let expected = 5000.0 * region_area;
    assert!((total_ty_reaction - expected).abs() / expected < 0.02, "reaction sum {total_ty_reaction} vs expected {expected}");
}

/// ⚖️ The statics report of a self-weight document balances the weight ρ·t·A·g of the slab.
#[test]
fn self_weight_statics_report_balances_the_weight() {
    let cases = with(&rectangle_region_doc(), |d| semio_s_fem_model::StaticCaseReport::ordered(fem2d_solve_all(d).expect("self-weight solves")));
    assert_eq!(cases.len(), 1);
    let vertical: f64 = cases[0].reactions.iter().filter(|reaction| reaction.dof == Dof::Ty).map(|reaction| reaction.value).sum();
    let weight = 7850.0 * 0.02 * (4.0 * 2.0) * 9.81;
    assert!((vertical - weight).abs() / weight < 0.02, "reaction sum {vertical} vs weight {weight}");
}
// #endregion 🔖️Regions

// #region 🔖️SelfWeight
#[test]
fn self_weight_case_produces_nonzero_reactions() {
    let mut doc = simply_supported_beam_doc();
    doc.load_cases = vec![FemLoadCase { id: "self".into(), name: "self weight".into(), loads: vec![], self_weight: true }];
    let result = with(&doc, |d| fem2d_solve(d, "self")).expect("self-weight solves");

    let total_ty_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Ty).map(|r| r.value).sum();
    let (area, length) = (0.005381, 6.0);
    let expected = 7850.0 * area * length * 9.81;
    assert!(total_ty_reaction.abs() > 1e-3, "expected nonzero reactions from self-weight, got {total_ty_reaction}");
    assert!((total_ty_reaction - expected).abs() / expected < 0.01, "reaction sum {total_ty_reaction} vs expected {expected}");
}

/// ⚖️ Region self-weight through the NATIVE `fem2d_solve_all` path (now possible since `Tri3Cst`
/// gained `mass()`): total vertical reaction must equal `ρ·thickness·Area·g` — exercised on the SAME
/// `rectangle_region_doc` fixture `build_model_meshes_region_and_solves` only checks for a small
/// residual on, now checked for the exact expected total instead. This also guards against
/// double-counting: `fem2d_solve_all` must NOT also apply the lumped `self_weight_nodal_loads`
/// translation (that helper is exclusive to `build_model`/`fem2d_solve` — see its doc comment).
#[test]
fn region_self_weight_via_solve_all_matches_total_mass_times_gravity() {
    let doc = rectangle_region_doc();
    let results = with(&doc, |d| fem2d_solve_all(d)).expect("region self-weight solves via solve_all");
    let source = semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "self").unwrap();
    let result = &results[&source];
    let total_ty_reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Ty).map(|r| r.value).sum();
    let (thickness, area, rho) = (0.02, 4.0 * 2.0, 7850.0);
    let expected = rho * thickness * area * GRAVITY_G;
    assert!((total_ty_reaction - expected).abs() / expected < 0.01, "reaction sum {total_ty_reaction} vs expected {expected}");
}
// #endregion 🔖️SelfWeight

// #region 🔖️SolveAll
#[test]
fn fem2d_solve_all_returns_case_and_combination_results() {
    let mut doc = simply_supported_beam_doc();
    doc.load_cases.push(FemLoadCase { id: "live".into(), name: "live".into(), loads: vec![FemLoad::Nodal { id: "l2".into(), node_id: "n1".into(), dof: FemDof::Ty, value: -2000.0 }], self_weight: false });
    doc.combinations.push(FemCombination { id: "uls".into(), name: "ULS".into(), terms: vec![FemCombinationTerm { case_id: "dead".into(), factor: 1.35 }, FemCombinationTerm { case_id: "live".into(), factor: 1.5 }] });

    let results = with(&doc, |d| fem2d_solve_all(d)).expect("solves all");
    assert_eq!(results.len(), 3, "expected 2 cases + 1 combination, got keys {:?}", results.keys().collect::<Vec<_>>());
    let source = |kind, id| semio_s_fem_analyses_model::encode_result_source_parts(kind, id).unwrap();
    let dead = &results[&source("loadCase", "dead")];
    let live = &results[&source("loadCase", "live")];
    let combo = &results[&source("combination", "uls")];

    for cd in &combo.displacements {
        let dd = dead.displacements.iter().find(|d| d.node_id == cd.node_id).unwrap();
        let ld = live.displacements.iter().find(|d| d.node_id == cd.node_id).unwrap();
        for k in 0..6 {
            let expected = 1.35 * dd.values[k] + 1.5 * ld.values[k];
            assert!((cd.values[k] - expected).abs() < 1e-8, "combo displacement mismatch at {} dof {k}", cd.node_id);
        }
    }
}
// #endregion 🔖️SolveAll

// #region 🔖️AnalyticalBenchmark
#[test]
fn simply_supported_beam_matches_analytical_udl_solution() {
    let doc = simply_supported_beam_doc();
    let result = with(&doc, |d| fem2d_solve(d, "dead")).expect("solves");

    for reaction in result.reactions.iter().filter(|r| r.dof == Dof::Tx) {
        assert!(reaction.value.abs() < 1e-6, "horizontal reaction {reaction:?} should be ~0 (no horizontal load)");
    }
    for reaction in result.reactions.iter().filter(|r| r.dof == Dof::Ty) {
        assert!((reaction.value - 30000.0).abs() < 1.0, "vertical reaction {reaction:?} not near 30000N");
    }

    let (_, ElementResult::Beam { stations }) = &result.elements[0] else { panic!("expected beam result") };
    let midspan = stations.iter().min_by(|a, b| (a.x - 3.0).abs().partial_cmp(&(b.x - 3.0).abs()).unwrap()).unwrap();
    assert!((midspan.m - 45000.0).abs() / 45000.0 < 0.01, "midspan moment {} not near 45000", midspan.m);
}

#[test]
fn two_span_beam_matches_analytical_midspan_deflection_and_moment() {
    let doc = simply_supported_beam_two_span_doc();
    let result = with(&doc, |d| fem2d_solve(d, "dead")).expect("solves");

    for reaction in result.reactions.iter().filter(|r| r.dof == Dof::Tx) {
        assert!(reaction.value.abs() < 1e-6, "horizontal reaction {reaction:?} should be ~0 (no horizontal load)");
    }
    for reaction in result.reactions.iter().filter(|r| r.dof == Dof::Ty) {
        assert!((reaction.value - 30000.0).abs() < 1.0, "vertical reaction {reaction:?} not near 30000N");
    }

    let midspan_disp = result.displacements.iter().find(|d| d.node_id == "n2").unwrap();
    let expected = -0.009617;
    assert!((midspan_disp.values[Dof::Ty.index()] - expected).abs() / expected.abs() < 0.02, "midspan deflection {} not near {expected}", midspan_disp.values[Dof::Ty.index()]);

    let (_, ElementResult::Beam { stations }) = &result.elements[0] else { panic!("expected beam result") };
    let end_moment = stations.last().unwrap();
    assert!((end_moment.m - 45000.0).abs() / 45000.0 < 0.01, "end moment at midspan node {} not near 45000", end_moment.m);
}
// #endregion 🔖️AnalyticalBenchmark

// #region 🔖️Truss
#[test]
fn truss_is_in_equilibrium_with_finite_bar_forces() {
    let doc = truss_doc();
    let result = with(&doc, |d| fem2d_solve(d, "dead")).expect("solves");

    assert!(result.checks.reaction_sum[Dof::Tx.index()].abs() < 1e-6);
    assert!((result.checks.reaction_sum[Dof::Ty.index()]).abs() < 1e-6);

    for (_, element_result) in &result.elements {
        let ElementResult::Bar { n } = element_result else { panic!("expected bar result") };
        assert!(n.is_finite() && *n != 0.0, "bar force {n} should be finite and nonzero");
    }
}
// #endregion 🔖️Truss

// #region 🔖️UnknownCase
#[test]
fn unknown_load_case_returns_descriptive_error() {
    let doc = simply_supported_beam_doc();
    let err = with(&doc, |d| fem2d_solve(d, "missing")).unwrap_err();
    assert!(err.contains("load case not found"), "unexpected error: {err}");
}
// #endregion 🔖️UnknownCase
