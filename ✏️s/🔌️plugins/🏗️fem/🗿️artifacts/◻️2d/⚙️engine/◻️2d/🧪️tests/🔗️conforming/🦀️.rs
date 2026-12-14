use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use crate::fem2d_engine::mesh_preview::fem2d_mesh_preview;
use crate::fem2d_engine::meshing::NodeRegistry;
use persisted::with;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof, FemElement, FemLoad, FemLoadCase, FemMeshSettings, FemRegion, FemSection, FemSingularityMode, FemSingularitySettings, FemSupport};
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_model::Dof;
use semio_s_fem_node::planar::FemNodeValue;
use semio_s_fem_static::Elements;
use std::collections::{HashMap, HashSet};

const E: f64 = 1000.0;
const THICKNESS: f64 = 0.1;
const SIZE: f64 = 0.125;

fn region(id: &str, outline: Vec<[f64; 2]>) -> FemRegion {
    FemRegion { id: id.into(), name: id.into(), outline, holes: vec![], thickness: THICKNESS, material_id: "m".into(), mesh_size: Some(SIZE) }
}

fn rectangle(id: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> FemRegion {
    region(id, vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

fn document(regions: Vec<FemRegion>) -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![],
        elements: vec![],
        regions,
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, nu: 0.3, rho: 1.0, alpha: 0.0 }],
        sections: vec![FemSection { id: "rod".into(), name: "rod".into(), area: 0.01, iy: 0.0 }],
        supports: vec![],
        load_cases: vec![FemLoadCase { id: "pull".into(), name: "pull".into(), loads: vec![], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn add_node(doc: &mut Fem2dSnapshotValue, id: &str, x: f64, y: f64) {
    doc.nodes.push(FemNodeValue { id: id.into(), x, y });
}

fn clamp_left_and_pull_right(doc: &mut Fem2dSnapshotValue, length: f64, height: f64, total_force: f64) {
    let steps = 8;
    for k in 0..=steps {
        let y = height * k as f64 / steps as f64;
        let weight = if k == 0 || k == steps { 0.5 } else { 1.0 } / steps as f64;
        add_node(doc, &format!("l{k}"), 0.0, y);
        add_node(doc, &format!("r{k}"), length, y);
        let fixed = if k == 0 { vec![FemDof::Tx, FemDof::Ty] } else { vec![FemDof::Tx] };
        doc.supports.push(FemSupport { id: format!("s{k}"), node_id: format!("l{k}"), fixed, spring: Default::default() });
        doc.load_cases[0].loads.push(FemLoad::Nodal { id: format!("p{k}"), node_id: format!("r{k}"), dof: FemDof::Tx, value: total_force * weight });
    }
}

fn displacement(doc: &Fem2dSnapshotValue, node_id: &str, dof: Dof) -> f64 {
    let result = with(doc, |d| fem2d_solve(d, "pull")).expect("the structure solves");
    assert!(result.checks.residual_norm < 1e-6, "residual {}", result.checks.residual_norm);
    result.displacements.iter().find(|d| d.node_id == node_id).map(|d| d.values[dof.index()]).expect("the node is in the model")
}

fn without_refinement(mut doc: Fem2dSnapshotValue) -> Fem2dSnapshotValue {
    doc.mesh = Some(FemMeshSettings { min_angle: 0.0, singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() });
    for region in &mut doc.regions {
        region.mesh_size = Some(10.0);
    }
    doc
}

#[test]
fn two_adjacent_rectangles_under_tension_stretch_exactly_like_the_rectangle_of_their_union() {
    let force = 10.0;
    let analytic = force * 2.0 / (E * THICKNESS * 1.0);
    let mut union = document(vec![rectangle("whole", 0.0, 0.0, 2.0, 1.0)]);
    clamp_left_and_pull_right(&mut union, 2.0, 1.0, force);
    let mut halves = document(vec![rectangle("left", 0.0, 0.0, 1.0, 1.0), rectangle("right", 1.0, 0.0, 2.0, 1.0)]);
    clamp_left_and_pull_right(&mut halves, 2.0, 1.0, force);
    let (union, halves) = (without_refinement(union), without_refinement(halves));
    for k in [0, 4, 8] {
        let (whole, split) = (displacement(&union, &format!("r{k}"), Dof::Tx), displacement(&halves, &format!("r{k}"), Dof::Tx));
        assert!((whole - analytic).abs() < 1e-9 && (split - analytic).abs() < 1e-9, "r{k}: whole {whole} split {split} analytic {analytic}");
    }
}

#[test]
fn refined_halves_stretch_like_the_refined_union_within_the_discretisation_error() {
    let force = 10.0;
    let mut union = document(vec![rectangle("whole", 0.0, 0.0, 2.0, 1.0)]);
    clamp_left_and_pull_right(&mut union, 2.0, 1.0, force);
    let mut halves = document(vec![rectangle("left", 0.0, 0.0, 1.0, 1.0), rectangle("right", 1.0, 0.0, 2.0, 1.0)]);
    clamp_left_and_pull_right(&mut halves, 2.0, 1.0, force);
    let (whole, split) = (displacement(&union, "r4", Dof::Tx), displacement(&halves, "r4", Dof::Tx));
    assert!((split - whole).abs() < 0.02 * whole, "split {split} whole {whole}");
}

#[test]
fn a_t_junction_joins_the_stem_to_the_flange() {
    let stem_force = 10.0;
    let tee = region("tee", vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.5, 1.0], [1.5, 2.0], [0.5, 2.0], [0.5, 1.0], [0.0, 1.0]]);
    let mut single = document(vec![tee]);
    let mut joined = document(vec![rectangle("flange", 0.0, 0.0, 2.0, 1.0), rectangle("stem", 0.5, 1.0, 1.5, 2.0)]);
    for doc in [&mut single, &mut joined] {
        for k in 0..=4 {
            add_node(doc, &format!("b{k}"), 0.5 * k as f64, 0.0);
            doc.supports.push(FemSupport { id: format!("sb{k}"), node_id: format!("b{k}"), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default() });
        }
        for k in 0..=4 {
            let (x, weight) = (0.5 + 0.25 * k as f64, if k == 0 || k == 4 { 0.5 } else { 1.0 } / 4.0);
            add_node(doc, &format!("t{k}"), x, 2.0);
            doc.load_cases[0].loads.push(FemLoad::Nodal { id: format!("p{k}"), node_id: format!("t{k}"), dof: FemDof::Ty, value: stem_force * weight });
        }
    }
    let (whole, split) = (displacement(&single, "t2", Dof::Ty), displacement(&joined, "t2", Dof::Ty));
    assert!(whole > 0.0 && (split - whole).abs() < 0.02 * whole, "the stem pulls {split} through the T-junction against {whole} for the one-piece tee");
    let (nodes, _, regions) = with(&joined, |d| build_nodes_and_elements(d)).unwrap();
    let flange: HashSet<&String> = regions[0].node_ids.iter().collect();
    let on_junction: Vec<&String> = regions[1].node_ids.iter().zip(&regions[1].points).filter(|(_, p)| p[1] == 1.0).map(|(id, _)| id).collect();
    assert!(on_junction.len() >= 8 && on_junction.iter().all(|id| flange.contains(id)), "every stem node on the junction is a flange node");
    let unique: HashSet<(u64, u64)> = nodes.iter().map(|n| (n.pos[0].to_bits(), n.pos[1].to_bits())).collect();
    assert_eq!(unique.len(), nodes.len(), "no two nodes sit at one position");
}

#[test]
fn a_bar_attached_to_a_node_on_a_region_edge_is_tied_to_the_continuum() {
    let mut doc = document(vec![rectangle("slab", 0.0, 0.0, 2.0, 1.0)]);
    add_node(&mut doc, "clamp", 0.0, 0.5);
    add_node(&mut doc, "clamp_top", 0.0, 1.0);
    add_node(&mut doc, "foot", 1.0, 0.0);
    add_node(&mut doc, "tip", 1.0, -1.0);
    doc.elements.push(FemElement::Bar { id: "hanger".into(), start: "foot".into(), end: "tip".into(), material_id: "m".into(), section_id: "rod".into() });
    doc.supports.push(FemSupport { id: "s".into(), node_id: "clamp".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default() });
    doc.supports.push(FemSupport { id: "s_tip".into(), node_id: "tip".into(), fixed: vec![FemDof::Tx], spring: Default::default() });
    doc.supports.push(FemSupport { id: "s_top".into(), node_id: "clamp_top".into(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default() });
    doc.load_cases[0].loads.push(FemLoad::Nodal { id: "p".into(), node_id: "tip".into(), dof: FemDof::Ty, value: -1.0 });
    let (nodes, elements, regions) = with(&doc, |d| build_nodes_and_elements(d)).unwrap();
    let triangle_nodes: HashSet<&String> = elements.iter().filter_map(|element| if let Elements::Tri3Cst(tri) = element { Some(tri.nodes.iter()) } else { None }).flatten().collect();
    assert!(triangle_nodes.contains(&"foot".to_string()), "the bar's node on the slab edge is a node of the slab");
    assert!(triangle_nodes.contains(&"clamp".to_string()));
    assert_eq!(nodes.iter().filter(|n| (n.pos[0] - 1.0).abs() < 1e-9 && n.pos[1].abs() < 1e-9).count(), 1);
    assert!(regions[0].node_ids.contains(&"foot".to_string()));
    let deflection = displacement(&doc, "tip", Dof::Ty);
    assert!(deflection < 0.0 && deflection.is_finite());
}

#[test]
fn the_preview_resolves_shared_nodes_exactly_like_the_model() {
    let doc = document(vec![rectangle("a", 0.0, 0.0, 1.0, 1.0), rectangle("b", 1.0, 0.0, 2.0, 1.0)]);
    let preview = with(&doc, |d| fem2d_mesh_preview(d)).unwrap();
    let (_, _, regions) = with(&doc, |d| build_nodes_and_elements(d)).unwrap();
    for (shown, built) in preview.iter().zip(&regions) {
        assert_eq!(shown.node_ids, built.node_ids);
    }
    let first: HashMap<(u64, u64), &String> = preview[0].points.iter().zip(&preview[0].node_ids).map(|(p, id)| ((p[0].to_bits(), p[1].to_bits()), id)).collect();
    let shared: Vec<_> = preview[1].points.iter().zip(&preview[1].node_ids).filter(|(p, _)| p[0] == 1.0).collect();
    assert!(shared.len() >= 8 && shared.iter().all(|(p, id)| first.get(&(p[0].to_bits(), p[1].to_bits())) == Some(id)), "the interface nodes carry the first region's ids");
}

#[test]
fn the_registry_merges_within_the_tolerance_and_keeps_distinct_points_apart() {
    let mut registry = with(&document(vec![]), NodeRegistry::new);
    let first = registry.resolve([1.0, 2.0], "a", 0);
    assert_eq!(registry.resolve([1.0 + 5e-7, 2.0 - 5e-7], "b", 3), first);
    assert_ne!(registry.resolve([1.0 + 2e-6, 2.0], "b", 4), first);
}
