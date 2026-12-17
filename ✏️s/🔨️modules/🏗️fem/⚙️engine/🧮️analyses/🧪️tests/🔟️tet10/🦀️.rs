//! 🔟️ The ten-node quadratic tetrahedron end to end: its element matrices and equivalent loads against the NumPy/SciPy oracle `🐍️.py`, patch tests on a distorted block, thermal and self-weight identities, and cantilever, modal and buckling convergence against SciPy and Euler-Bernoulli/Timoshenko beam theory.

use super::*;
use semio_s_fem_elements3d::Tet10;
use semio_s_fem_elements3d::Tet4;
use semio_s_fem_elements3d::TET10_EDGES;
use semio_s_fem_model::PrescribedDisplacement;
use semio_s_fem_model::ThermalStrain;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

fn oracle() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔟️tet10/🔣️.json")).expect("tet10 fixture")
}

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|entry| entry.as_f64().unwrap()).collect()
}

fn near(actual: f64, expected: f64, scale: f64, label: &str) {
    assert!((actual - expected).abs() <= 1e-10 * scale.max(1.0), "{label}: {actual} != {expected}");
}

fn rows(value: &serde_json::Value) -> Vec<[f64; 3]> {
    value.as_array().unwrap().iter().map(|row| numbers(row).try_into().unwrap()).collect()
}

fn oracle_element(case: &serde_json::Value) -> (Tet10, Vec<[f64; 3]>) {
    let nodes: Vec<String> = "abcdefghij".chars().map(String::from).collect();
    let element = Tet10 { id: "t".into(), nodes: nodes.try_into().unwrap(), e: case["e"].as_f64().unwrap(), nu: case["nu"].as_f64().unwrap(), density: case["density"].as_f64().unwrap() };
    (element, rows(&case["positions"]))
}

fn matrix_matches(label: &str, expected: &[f64], cell: impl Fn(usize, usize) -> f64) {
    let scale = expected.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for row in 0..30 {
        for column in 0..30 {
            near(cell(row, column), expected[row * 30 + column], scale, &format!("{label} ({row}, {column})"));
        }
    }
}

#[test]
fn tet10_rules_are_exact_and_positive_in_the_oracle() {
    let rules = &oracle()["rules"];
    assert!(rules["four"]["residual"].as_f64().unwrap() < 1e-15 && rules["four"]["degree"] == 2);
    assert!(rules["fourteen"]["residual"].as_f64().unwrap() < 1e-15 && rules["fourteen"]["degree"] == 5 && rules["fourteen"]["negativeWeights"] == 0);
    assert!(rules["fourIsInexactAtDegree3"].as_f64().unwrap() > 1e-4, "the 4-point rule cannot integrate the degree-4 mass");
}

#[test]
fn tet10_element_matrices_and_loads_match_numpy() {
    for case in oracle()["elements"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (element, positions) = oracle_element(case);
        let context = ElementContext { positions: positions.clone() };
        let displacement = numbers(&case["displacement"]);
        let u = VecD::from_vec(displacement.clone());
        let (stiffness, mass, geometric) = (element.stiffness_global(&context), element.mass(&context).unwrap(), element.geometric_stiffness(&context, &u).unwrap());
        matrix_matches(&format!("{id} stiffness"), &numbers(&case["stiffness"]), |r, c| stiffness.get(r, c));
        matrix_matches(&format!("{id} mounted stiffness"), &numbers(&case["stiffness"]), |r, c| element.mounted_stiffness_cell(&context, r, c).unwrap());
        matrix_matches(&format!("{id} mass"), &numbers(&case["mass"]), |r, c| mass.get(r, c));
        matrix_matches(&format!("{id} mounted mass"), &numbers(&case["mass"]), |r, c| element.mounted_mass_cell(&positions, r, c).unwrap());
        matrix_matches(&format!("{id} geometric"), &numbers(&case["geometric"]), |r, c| geometric.get(r, c));
        matrix_matches(&format!("{id} mounted geometric"), &numbers(&case["geometric"]), |r, c| element.mounted_geometric_stiffness_cell(&context, &displacement, r, c).unwrap());
        let strain = case["strain"].as_f64().unwrap();
        let thermal = element.thermal_nodal_loads(&context, strain).unwrap();
        for (row, want) in numbers(&case["thermalLoad"]).iter().enumerate() {
            near(thermal.get(row), *want, 1.0, &format!("{id} thermal {row}"));
            near(element.mounted_thermal_load_row(&positions, row, strain).unwrap(), *want, 1.0, &format!("{id} mounted thermal {row}"));
        }
        let traction: [f64; 3] = numbers(&case["faceTraction"]).try_into().unwrap();
        for face in case["faces"].as_array().unwrap() {
            let corners: Vec<usize> = numbers(&face["face"]).iter().map(|v| *v as usize).collect();
            let actual = Tet10::face_load(&positions, corners.clone().try_into().unwrap(), traction).unwrap();
            for (row, want) in numbers(&face["load"]).iter().enumerate() {
                near(actual.get(row), *want, 1.0, &format!("{id} face {corners:?} load {row}"));
            }
        }
        let point = &case["point"];
        let (at, force): ([f64; 3], [f64; 3]) = (numbers(&point["at"]).try_into().unwrap(), numbers(&point["force"]).try_into().unwrap());
        let actual = Tet10::point_load(&positions, at, force).unwrap();
        for (row, want) in numbers(&case["pointLoad"]).iter().enumerate() {
            near(actual.get(row), *want, 1.0, &format!("{id} point load {row}"));
        }
        assert!(Tet10::point_load(&positions, [50.0, 50.0, 50.0], force).is_none());
        let ElementResult::Solid { gauss } = element.recover(&context, &u, None) else { panic!("solid result") };
        assert_eq!(gauss.len(), 4);
        for (stress, want) in gauss.iter().zip(case["gaussStress"].as_array().unwrap()) {
            let want = numbers(want);
            for (actual, expected) in [stress.sxx, stress.syy, stress.szz, stress.sxy, stress.syz, stress.sxz].into_iter().zip(want) {
                near(actual, expected, 1.0, &format!("{id} gauss stress"));
            }
        }
        let array: [f64; 30] = displacement.clone().try_into().unwrap();
        assert_eq!(element.mounted_recover_stress(&positions, &array).unwrap().map(|s| s.sxx), std::array::from_fn(|k| gauss[k].sxx));
        near(Tet10::volume(&positions).unwrap(), case["volume"].as_f64().unwrap(), 1.0, &format!("{id} volume"));
    }
}

#[test]
fn tet10_has_six_rigid_modes_exact_total_mass_and_statically_equivalent_loads() {
    for case in oracle()["elements"].as_array().unwrap() {
        let (element, positions) = oracle_element(case);
        let context = ElementContext { positions: positions.clone() };
        let k = element.stiffness_global(&context);
        let rigid: Vec<Vec<f64>> = vec![
            positions.iter().flat_map(|_| [1.0, 0.0, 0.0]).collect(),
            positions.iter().flat_map(|_| [0.0, 1.0, 0.0]).collect(),
            positions.iter().flat_map(|_| [0.0, 0.0, 1.0]).collect(),
            positions.iter().flat_map(|p| [0.0, -p[2], p[1]]).collect(),
            positions.iter().flat_map(|p| [p[2], 0.0, -p[0]]).collect(),
            positions.iter().flat_map(|p| [-p[1], p[0], 0.0]).collect(),
        ];
        let scale = (0..30).map(|r| k.get(r, r)).fold(0.0f64, f64::max);
        for mode in &rigid {
            let force = k.mul_vec(&VecD::from_vec(mode.clone()));
            assert!((0..30).all(|row| force.get(row).abs() < 1e-10 * scale), "rigid mode carries force");
        }
        let volume = case["volume"].as_f64().unwrap();
        let mass = element.mass(&context).unwrap();
        let total: f64 = (0..10).map(|node| (0..10).map(|other| mass.get(3 * node, 3 * other)).sum::<f64>()).sum();
        near(total, element.density * volume, 1.0, "total mass");
        for node in 0..10 {
            let row: f64 = (0..10).map(|other| mass.get(3 * node, 3 * other)).sum();
            near(row, element.density * volume * if node < 4 { -1.0 / 20.0 } else { 1.0 / 5.0 }, 1.0, "consistent mass row");
            near(element.mounted_load_row(&positions, 3 * node + 1, [0.0, -9.81, 0.0]).unwrap(), -9.81 * row, 1.0, "body load row");
        }
        let traction = [0.0, 0.0, -2.0];
        let load = Tet10::face_load(&positions, [0, 1, 2], traction).unwrap();
        let area = 0.5 * { let (a, b, c) = (positions[0], positions[1], positions[2]); let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]); ((u[1] * v[2] - u[2] * v[1]).powi(2) + (u[2] * v[0] - u[0] * v[2]).powi(2) + (u[0] * v[1] - u[1] * v[0]).powi(2)).sqrt() };
        for corner in 0..3 {
            assert!(load.get(3 * corner + 2).abs() < 1e-12, "a uniform face load carries nothing at a corner");
        }
        for midside in [4usize, 5, 6] {
            near(load.get(3 * midside + 2), -2.0 * area / 3.0, 1.0, "face midside share");
        }
        assert!(load.get(3 * 3 + 2).abs() < 1e-12 && (7..10).all(|node| load.get(3 * node + 2).abs() < 1e-12), "nodes off the face carry nothing");
    }
}

#[test]
fn tet10_rejects_degenerate_and_misshaped_input() {
    let (element, positions) = oracle_element(&oracle()["elements"][0]);
    assert_eq!(element.node_ids().len() * element.dofs_per_node().len(), 30);
    assert_eq!(element.mounted_node_id_count(), Some(10));
    assert_eq!(element.mounted_node_id(9), Some("j"));
    assert_eq!(element.mounted_node_id(10), None);
    let flat = vec![[0.0; 3]; 10];
    assert!(element.stiffness_cell(&flat, 0, 0).is_none());
    assert!(element.mass_cell(&flat, 0, 0).is_none());
    assert!(element.stiffness_cell(&positions[..9], 0, 0).is_none());
    assert!(element.stiffness_cell(&positions, 30, 0).is_none());
    assert!(element.geometric_cell(&positions, &[0.0; 29], 0, 0).is_none());
    assert!(Tet10::face_load(&positions, [0, 1, 4], [0.0; 3]).is_none());
    assert!(Tet10::face_load(&positions, [0, 1, 1], [0.0; 3]).is_none());
    assert!(Tet10::face_load(&flat, [0, 1, 2], [1.0; 3]).is_none());
    assert_eq!(TET10_EDGES.len(), 6);
}

// #region 🔖️Mesh
pub(super) struct Block {
    pub(super) model: AnalysisModel,
    lattice: BTreeMap<String, [i64; 3]>,
    corners: BTreeSet<String>,
}

fn node_name(lattice: [i64; 3]) -> String {
    format!("n{}_{}_{}", lattice[0], lattice[1], lattice[2])
}

pub(super) fn block(cells: [usize; 3], lengths: [f64; 3], quadratic: bool, density: f64, perturb: impl Fn([i64; 3]) -> [f64; 3]) -> Block {
    let mut positions: BTreeMap<[i64; 3], [f64; 3]> = BTreeMap::new();
    let mut tets: Vec<Vec<[i64; 3]>> = Vec::new();
    for i in 0..cells[0] as i64 {
        for j in 0..cells[1] as i64 {
            for k in 0..cells[2] as i64 {
                for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                    let mut path = vec![[2 * i, 2 * j, 2 * k]];
                    for axis in order {
                        let mut next = *path.last().unwrap();
                        next[axis] += 2;
                        path.push(next);
                    }
                    tets.push(path);
                }
            }
        }
    }
    for path in &tets {
        for lattice in path {
            let shift = perturb(*lattice);
            positions.entry(*lattice).or_insert(std::array::from_fn(|axis| lattice[axis] as f64 * lengths[axis] / (2.0 * cells[axis] as f64) + shift[axis]));
        }
    }
    let corners: BTreeSet<String> = positions.keys().map(|lattice| node_name(*lattice)).collect();
    let mut elements: Vec<Elements> = Vec::new();
    let mut lattice_of: BTreeMap<String, [i64; 3]> = positions.keys().map(|lattice| (node_name(*lattice), *lattice)).collect();
    for (index, path) in tets.iter().enumerate() {
        let mut nodes: Vec<String> = path.iter().map(|lattice| node_name(*lattice)).collect();
        if quadratic {
            for [a, b] in TET10_EDGES {
                let middle = std::array::from_fn(|axis| (path[a][axis] + path[b][axis]) / 2);
                let (pa, pb) = (positions[&path[a]], positions[&path[b]]);
                positions.entry(middle).or_insert(std::array::from_fn(|axis| (pa[axis] + pb[axis]) / 2.0));
                lattice_of.insert(node_name(middle), middle);
                nodes.push(node_name(middle));
            }
            elements.push(Tet10 { id: format!("t{index}"), nodes: nodes.try_into().unwrap(), e: 1000.0, nu: 0.3, density }.into());
        } else {
            elements.push(Tet4 { id: format!("t{index}"), nodes: nodes.try_into().unwrap(), e: 1000.0, nu: 0.3, density }.into());
        }
    }
    let nodes = elements.iter().flat_map(|element| element.node_ids()).collect::<BTreeSet<_>>().into_iter().map(|id| Node { pos: positions[&lattice_of[&id]], id }).collect();
    let lattice = lattice_of;
    Block { model: AnalysisModel { nodes, elements, supports: vec![] }, lattice, corners }
}

fn load_case(id: &str) -> LoadCase {
    LoadCase { id: id.into(), nodal_loads: vec![], member_loads: vec![], self_weight: false, thermal: vec![], prescribed: vec![] }
}

fn solved_case(model: &AnalysisModel, case: &LoadCase, gravity: [f64; 3]) -> StaticResult {
    let settings = SolverSettings { residual_limit: if case.prescribed.is_empty() { 1e-6 } else { 1e-3 }, ..Default::default() };
    solve_multi_case(model, std::slice::from_ref(case), &[], gravity, &settings).expect("solves").remove(&ResultSource::LoadCase(case.id.clone())).unwrap()
}

fn relative_difference(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}
// #endregion 🔖️Mesh

// #region 🔖️Patch
struct Patch {
    block: Block,
    case: LoadCase,
    field: BTreeMap<String, [f64; 3]>,
}

fn patch(quadratic: bool, field: impl Fn([f64; 3]) -> [f64; 3]) -> Patch {
    let cells = [2usize, 2, 2];
    let mut block = block(cells, [2.0, 1.5, 1.0], quadratic, 0.0, |lattice| if lattice == [2, 2, 2] { [0.19, -0.13, 0.11] } else if lattice == [2, 2, 0] { [0.07, 0.05, 0.0] } else { [0.0; 3] });
    let edge = |lattice: [i64; 3]| lattice.iter().zip(cells).any(|(c, n)| *c == 0 || *c == 2 * n as i64);
    let mut case = load_case("load");
    let mut field_of = BTreeMap::new();
    for node in &block.model.nodes {
        let value = field(node.pos);
        field_of.insert(node.id.clone(), value);
        if edge(block.lattice[&node.id]) {
            block.model.supports.push(Support { node_id: node.id.clone(), fixed: vec![Dof::Tx, Dof::Ty, Dof::Tz] });
            for (dof, value) in [Dof::Tx, Dof::Ty, Dof::Tz].into_iter().zip(value) {
                case.prescribed.push(PrescribedDisplacement { node_id: node.id.clone(), dof, value });
            }
        }
    }
    Patch { block, case, field: field_of }
}

fn assert_field_reproduced(patch: &Patch, result: &StaticResult, tolerance: f64) -> f64 {
    let scale = patch.field.values().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut worst = 0.0f64;
    for displacement in &result.displacements {
        let want = patch.field[&displacement.node_id];
        for axis in 0..3 {
            worst = worst.max((displacement.values[axis] - want[axis]).abs());
        }
    }
    assert!(worst <= tolerance * scale || tolerance < 0.0, "worst nodal error {worst} against scale {scale}");
    worst / scale
}

#[test]
fn linear_displacement_patch_is_exact_for_both_orders_on_a_distorted_block() {
    let field = |p: [f64; 3]| [0.001 * p[0] + 0.0004 * p[1] - 0.0002 * p[2], -0.0003 * p[0] + 0.0007 * p[1] + 0.0001 * p[2], 0.0002 * p[0] - 0.0005 * p[1] + 0.0009 * p[2]];
    for quadratic in [true, false] {
        let patch = patch(quadratic, field);
        let result = solved_case(&patch.block.model, &patch.case, [0.0; 3]);
        assert_field_reproduced(&patch, &result, 1e-9);
        for (_, element) in &result.elements {
            let ElementResult::Solid { gauss } = element else { panic!("solid result") };
            assert_eq!(gauss.len(), if quadratic { 4 } else { 1 });
            let first = gauss[0];
            assert!(gauss.iter().all(|g| (g.sxx - first.sxx).abs() < 1e-8 && (g.sxy - first.sxy).abs() < 1e-8), "a linear field carries a constant stress");
        }
    }
}

#[test]
fn pure_bending_patch_is_exact_for_tet10_and_recovered_stress_is_the_exact_linear_field_but_not_for_tet4() {
    let (kappa, nu) = (0.01, 0.3);
    let field = |p: [f64; 3]| [kappa * p[0] * p[2], -nu * kappa * p[1] * p[2], -kappa / 2.0 * (p[0] * p[0] + nu * (p[2] * p[2] - p[1] * p[1]))];
    let quadratic = patch(true, field);
    let result = solved_case(&quadratic.block.model, &quadratic.case, [0.0; 3]);
    assert_field_reproduced(&quadratic, &result, 1e-9);
    let recovered = recover_tetrahedron_nodal_stress(&quadratic.block.model, &result);
    let scale = 1000.0 * kappa * 1.0;
    for node in quadratic.block.model.nodes.iter().filter(|node| quadratic.block.corners.contains(&node.id)) {
        let stress = recovered[&node.id];
        assert!((stress[0] - 1000.0 * kappa * node.pos[2]).abs() < 1e-8 * scale, "{}: {stress:?}", node.id);
        assert!(stress[1..].iter().all(|s| s.abs() < 1e-8 * scale), "{}: {stress:?}", node.id);
    }
    assert!(zz_error(&quadratic.block.model, &result).relative_percent < 1e-6, "a linear stress is recovered exactly");
    let linear = patch(false, field);
    let result = solved_case(&linear.block.model, &linear.case, [0.0; 3]);
    let worst = assert_field_reproduced(&linear, &result, -1.0);
    assert!(worst > 1e-3, "constant-strain tetrahedra cannot reproduce pure bending, worst {worst}");
    assert!(zz_error(&linear.block.model, &result).relative_percent > 1.0);
}
// #endregion 🔖️Patch

// #region 🔖️Loads
#[test]
fn free_thermal_expansion_is_a_stress_free_isotropic_stretch_for_tet10() {
    let mut body = block([2, 1, 1], [2.0, 1.0, 1.0], true, 0.0, |_| [0.0; 3]);
    let strain = 0.002;
    let origin = node_name([0, 0, 0]);
    let along_x = node_name([4, 0, 0]);
    let along_y = node_name([0, 2, 0]);
    body.model.supports = vec![Support { node_id: origin, fixed: vec![Dof::Tx, Dof::Ty, Dof::Tz] }, Support { node_id: along_x, fixed: vec![Dof::Ty, Dof::Tz] }, Support { node_id: along_y, fixed: vec![Dof::Tz] }];
    let mut case = load_case("load");
    case.thermal = body.model.elements.iter().map(|element| ThermalStrain { element_id: element.id().to_string(), strain }).collect();
    let result = solved_case(&body.model, &case, [0.0; 3]);
    for (node, displacement) in body.model.nodes.iter().zip(&result.displacements) {
        for axis in 0..3 {
            assert!((displacement.values[axis] - strain * node.pos[axis]).abs() < 1e-10, "{}: {:?}", node.id, displacement.values);
        }
    }
    for (_, element) in &result.elements {
        let ElementResult::Solid { gauss } = element else { panic!("solid result") };
        assert!(gauss.iter().all(|g| g.von_mises < 1e-6 && g.sxx.abs() < 1e-6), "the mechanical stress of a free expansion vanishes: {gauss:?}");
    }
}

#[test]
fn self_weight_of_a_supported_tet10_block_reacts_to_rho_v_g() {
    let (density, gravity) = (2.5, 9.81);
    let mut body = block([2, 1, 2], [2.0, 1.0, 1.5], true, density, |_| [0.0; 3]);
    body.model.supports = body.model.nodes.iter().filter(|node| node.pos[2] < 1e-12).map(|node| Support { node_id: node.id.clone(), fixed: vec![Dof::Tx, Dof::Ty, Dof::Tz] }).collect();
    let mut case = load_case("load");
    case.self_weight = true;
    let result = solved_case(&body.model, &case, [0.0, 0.0, -gravity]);
    let reaction: f64 = result.reactions.iter().filter(|r| r.dof == Dof::Tz).map(|r| r.value).sum();
    assert!(relative_difference(reaction, density * 2.0 * 1.0 * 1.5 * gravity) < 1e-10, "reaction {reaction}");
    assert!(result.checks.residual_norm < 1e-9);
}
// #endregion 🔖️Loads

// #region 🔖️Cantilever
struct Cantilever {
    model: AnalysisModel,
    case: LoadCase,
    length: f64,
}

fn cantilever(cells: [usize; 3], quadratic: bool, lengths: [f64; 3], shear: f64) -> Cantilever {
    let mut body = block(cells, lengths, quadratic, 1.0, |_| [0.0; 3]);
    let slot: BTreeMap<String, usize> = body.model.nodes.iter().enumerate().map(|(slot, node)| (node.id.clone(), slot)).collect();
    body.model.supports = body.model.nodes.iter().filter(|node| node.pos[0] < 1e-12).map(|node| Support { node_id: node.id.clone(), fixed: vec![Dof::Tx, Dof::Ty, Dof::Tz] }).collect();
    let traction = [0.0, 0.0, -shear / (lengths[1] * lengths[2])];
    let mut loads: BTreeMap<String, f64> = BTreeMap::new();
    for element in &body.model.elements {
        let ids = element.node_ids();
        let positions: Vec<[f64; 3]> = ids.iter().map(|id| body.model.nodes[slot[id]].pos).collect();
        for face in [[0usize, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]] {
            if face.iter().any(|corner| (positions[*corner][0] - lengths[0]).abs() > 1e-12) {
                continue;
            }
            if quadratic {
                let load = Tet10::face_load(&positions, face, traction).unwrap();
                for (node, id) in ids.iter().enumerate() {
                    *loads.entry(id.clone()).or_default() += load.get(3 * node + 2);
                }
            } else {
                let (u, v) = ([0, 1, 2].map(|a| positions[face[1]][a] - positions[face[0]][a]), [0, 1, 2].map(|a| positions[face[2]][a] - positions[face[0]][a]));
                let area = 0.5 * ((u[1] * v[2] - u[2] * v[1]).powi(2) + (u[2] * v[0] - u[0] * v[2]).powi(2) + (u[0] * v[1] - u[1] * v[0]).powi(2)).sqrt();
                for corner in face {
                    *loads.entry(ids[corner].clone()).or_default() += area * traction[2] / 3.0;
                }
            }
        }
    }
    let mut case = load_case("load");
    case.nodal_loads = loads.into_iter().map(|(node_id, value)| NodalLoad { node_id, dof: Dof::Tz, value }).collect();
    Cantilever { model: body.model, case, length: lengths[0] }
}

fn tip(beam: &Cantilever, result: &StaticResult) -> f64 {
    let at_tip: Vec<f64> = beam.model.nodes.iter().zip(&result.displacements).filter(|(node, _)| (node.pos[0] - beam.length).abs() < 1e-12).map(|(_, d)| d.values[2]).collect();
    at_tip.iter().sum::<f64>() / at_tip.len() as f64
}

fn mesh_of(entry: &serde_json::Value) -> ([usize; 3], bool) {
    ([entry["nx"].as_u64().unwrap() as usize, entry["ny"].as_u64().unwrap() as usize, entry["nz"].as_u64().unwrap() as usize], entry["order"] == 10)
}

#[test]
fn tet10_beats_tet4_on_the_same_mesh_and_matches_the_scipy_oracle_and_timoshenko() {
    let fixture = oracle();
    let spec = &fixture["cantilever"];
    let lengths: [f64; 3] = numbers(&spec["lengths"]).try_into().unwrap();
    let (e, nu, shear) = (spec["e"].as_f64().unwrap(), spec["nu"].as_f64().unwrap(), spec["shear"].as_f64().unwrap());
    let analytic = -(shear * lengths[0].powi(3) / (3.0 * e / 12.0) + shear * lengths[0] / (0.85 * e / (2.0 * (1.0 + nu))));
    let mut errors = BTreeMap::new();
    for entry in spec["meshes"].as_array().unwrap() {
        let (cells, quadratic) = mesh_of(entry);
        let beam = cantilever(cells, quadratic, lengths, shear);
        let result = solved_case(&beam.model, &beam.case, [0.0; 3]);
        let actual = tip(&beam, &result);
        assert!(relative_difference(actual, entry["tip"].as_f64().unwrap()) < 1e-8, "{cells:?} {quadratic}: engine {actual} vs scipy {}", entry["tip"]);
        assert_eq!(beam.model.nodes.len() as u64, entry["nodes"].as_u64().unwrap());
        errors.insert((cells[0], quadratic), relative_difference(actual, analytic));
    }
    for cells in [6, 12] {
        let (linear, quadratic) = (errors[&(cells, false)], errors[&(cells, true)]);
        assert!(quadratic < 0.1 * linear, "{cells} cells: tet10 {quadratic} vs tet4 {linear}");
    }
    assert!(errors[&(12, true)] < 0.03 && errors[&(6, true)] < 0.05 && errors[&(12, true)] < errors[&(6, true)]);
    assert!(errors[&(12, false)] > 0.4, "linear tetrahedra still lock badly at 12 cells");
}

#[test]
fn modal_frequencies_of_tet10_beams_match_scipy_and_beam_theory() {
    let fixture = oracle();
    let spec = &fixture["cantilever"];
    let lengths: [f64; 3] = numbers(&spec["lengths"]).try_into().unwrap();
    let euler_hz = 1.875_104_068_7f64.powi(2) * (spec["e"].as_f64().unwrap() * lengths[1].powi(2) / 12.0 / lengths[0].powi(4)).sqrt() / (2.0 * std::f64::consts::PI);
    for entry in spec["meshes"].as_array().unwrap() {
        let (cells, quadratic) = mesh_of(entry);
        let beam = cantilever(cells, quadratic, lengths, 1.0);
        let settings = SolverSettings { eigen_tolerance: 1e-10, eigen_max_iterations: 400, ..Default::default() };
        let modal = modal(&beam.model, 3, &settings).expect("modal converges");
        for (actual, want) in modal.frequencies_hz.iter().zip(numbers(&entry["frequenciesHz"])) {
            assert!(relative_difference(*actual, want) < 1e-6, "{cells:?} {quadratic}: {actual} vs scipy {want}");
        }
        if quadratic && cells[0] == 12 {
            assert!(relative_difference(modal.frequencies_hz[0], euler_hz) < 0.02, "{} vs Euler-Bernoulli {euler_hz}", modal.frequencies_hz[0]);
        }
    }
}

#[test]
fn tet10_column_buckles_at_the_euler_load() {
    let (lengths, e) = ([6.0, 1.0, 1.0], 1000.0);
    let beam = cantilever([6, 1, 1], true, lengths, 0.0);
    let mut case = load_case("push");
    let tip: Vec<&Node> = beam.model.nodes.iter().filter(|node| (node.pos[0] - lengths[0]).abs() < 1e-12).collect();
    case.nodal_loads = tip.iter().map(|node| NodalLoad { node_id: node.id.clone(), dof: Dof::Tx, value: -1.0 / tip.len() as f64 }).collect();
    let settings = SolverSettings { eigen_tolerance: 1e-10, eigen_max_iterations: 400, ..Default::default() };
    let result = buckling(&beam.model, &case, 1, [0.0; 3], &settings).expect("buckling converges");
    let euler = std::f64::consts::PI.powi(2) * e / 12.0 / (4.0 * lengths[0] * lengths[0]);
    assert!(relative_difference(result.factors[0], euler) < 0.05, "{} vs Euler {euler}", result.factors[0]);
}
// #endregion 🔖️Cantilever

// #region 🔖️Error
#[test]
fn zz_energy_of_a_tet10_beam_is_the_external_work_and_the_adaptive_loop_sizes_every_element() {
    let lengths = [6.0, 1.0, 1.0];
    for quadratic in [true, false] {
        let beam = cantilever([6, 1, 1], quadratic, lengths, 1.0);
        let result = solved_case(&beam.model, &beam.case, [0.0; 3]);
        let work: f64 = beam.case.nodal_loads.iter().map(|load| load.value * result.displacements[beam.model.nodes.iter().position(|node| node.id == load.node_id).unwrap()].values[load.dof.index()]).sum();
        let error = zz_error(&beam.model, &result);
        assert_eq!(error.elements.len(), beam.model.elements.len());
        assert!(relative_difference(error.energy, work) < 1e-9, "quadratic {quadratic}: ZZ energy {} vs external work {work}", error.energy);
        assert!(error.relative_percent > 0.0 && error.relative_percent < 100.0);
        let settings = AdaptiveSettings::default();
        let points = adaptive_size_points(&beam.model, &error, &settings);
        assert!(!points.is_empty() && points.iter().all(|point| point.size.is_finite() && point.size > 0.0));
        let rebuilt: Vec<Elements> = beam.model.elements.iter().filter_map(rebuilt_tetrahedron).collect();
        assert_eq!(rebuilt.len(), beam.model.elements.len());
        assert!(rebuilt.iter().zip(&beam.model.elements).all(|(copy, original)| copy.id() == original.id() && copy.node_ids() == original.node_ids()));
    }
    let quadratic = cantilever([6, 1, 1], true, lengths, 1.0);
    let linear = cantilever([6, 1, 1], false, lengths, 1.0);
    let (q, l) = (zz_error(&quadratic.model, &solved_case(&quadratic.model, &quadratic.case, [0.0; 3])), zz_error(&linear.model, &solved_case(&linear.model, &linear.case, [0.0; 3])));
    assert!(q.relative_percent < l.relative_percent, "tet10 {} vs tet4 {}", q.relative_percent, l.relative_percent);
}
// #endregion 🔖️Error
