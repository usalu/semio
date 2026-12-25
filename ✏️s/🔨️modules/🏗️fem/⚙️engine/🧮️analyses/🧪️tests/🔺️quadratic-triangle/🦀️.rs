//! 🔺️ The six-node quadratic triangle end to end: its element matrices and equivalent loads against the NumPy oracle `🐍️.py`, patch tests, and cantilever, modal and buckling convergence against NumPy and the Euler-Bernoulli/Timoshenko solution.

use super::*;
use semio_s_fem_elements2d::Bar2;
use semio_s_fem_model::Element;
use semio_s_fem_model::ElementContext;

fn oracle() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔺️quadratic-triangle/🔣️.json")).expect("quadratic triangle fixture")
}

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|entry| entry.as_f64().unwrap()).collect()
}

fn near(actual: f64, expected: f64, scale: f64, label: &str) {
    assert!((actual - expected).abs() <= 1e-10 * scale.max(1.0), "{label}: {actual} != {expected}");
}

fn oracle_element(case: &serde_json::Value) -> (Tri6Lst, Vec<[f64; 3]>) {
    let positions: Vec<[f64; 3]> = case["positions"].as_array().unwrap().iter().map(|row| numbers(row).try_into().unwrap()).collect();
    let nodes: Vec<String> = "abcdef".chars().map(String::from).collect();
    let kind = if case["kind"] == "stress" { PlaneKind::Stress } else { PlaneKind::Strain };
    let element = Tri6Lst { id: "t".into(), nodes: nodes.try_into().unwrap(), e: case["e"].as_f64().unwrap(), nu: case["nu"].as_f64().unwrap(), thickness: case["thickness"].as_f64().unwrap(), kind, density: case["density"].as_f64().unwrap() };
    (element, positions)
}

fn matrix_matches(label: &str, expected: &[f64], cell: impl Fn(usize, usize) -> f64) {
    let scale = expected.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for row in 0..12 {
        for column in 0..12 {
            near(cell(row, column), expected[row * 12 + column], scale, &format!("{label} ({row}, {column})"));
        }
    }
}

#[test]
fn tri6_element_matrices_and_loads_match_numpy() {
    for case in oracle()["elements"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (element, positions) = oracle_element(case);
        let context = ElementContext { positions: positions.clone() };
        let displacement = numbers(&case["displacement"]);
        let u = VecD::from_vec(displacement.clone());
        let stiffness = element.stiffness_global(&context);
        let mass = element.mass(&context).unwrap();
        let geometric = element.geometric_stiffness(&context, &u).unwrap();
        matrix_matches(&format!("{id} stiffness"), &numbers(&case["stiffness"]), |r, c| stiffness.get(r, c));
        matrix_matches(&format!("{id} mounted stiffness"), &numbers(&case["stiffness"]), |r, c| element.mounted_stiffness_cell(&context, r, c).unwrap());
        matrix_matches(&format!("{id} mass"), &numbers(&case["mass"]), |r, c| mass.get(r, c));
        matrix_matches(&format!("{id} mounted mass"), &numbers(&case["mass"]), |r, c| element.mounted_mass_cell(&positions, r, c).unwrap());
        matrix_matches(&format!("{id} geometric"), &numbers(&case["geometric"]), |r, c| geometric.get(r, c));
        matrix_matches(&format!("{id} mounted geometric"), &numbers(&case["geometric"]), |r, c| element.mounted_geometric_stiffness_cell(&context, &displacement, r, c).unwrap());

        let traction: [f64; 2] = numbers(&case["areaTraction"]).try_into().unwrap();
        let area_load = Tri6Lst::area_load(&positions, traction).unwrap();
        for (row, want) in numbers(&case["areaLoad"]).iter().enumerate() {
            near(area_load.get(row), *want, 1.0, &format!("{id} area load {row}"));
        }
        let (pressure, gravity_scale) = (1.1, element.density * element.thickness);
        for row in 0..12 {
            let gravity = [traction[0] / gravity_scale, (traction[1] + pressure) / gravity_scale];
            near(element.mounted_load_row(&positions, row, pressure, gravity).unwrap(), area_load.get(row), 1.0, &format!("{id} mounted load row {row}"));
        }

        for load in case["edgeLoads"].as_array().unwrap() {
            let (start, end): ([f64; 2], [f64; 2]) = (numbers(&load["start"]).try_into().unwrap(), numbers(&load["end"]).try_into().unwrap());
            let edge = load["edge"].as_u64().unwrap() as usize;
            let actual = Tri6Lst::edge_load(&positions, edge, start, end).unwrap();
            let expected = numbers(&case["edgeLoadsExpected"][edge]);
            for (row, want) in expected.iter().enumerate() {
                near(actual.get(row), *want, 1.0, &format!("{id} edge {edge} load {row}"));
            }
        }

        let point = &case["point"];
        let (at, force): ([f64; 2], [f64; 2]) = (numbers(&point["at"]).try_into().unwrap(), numbers(&point["force"]).try_into().unwrap());
        let actual = Tri6Lst::point_load(&positions, at, force).unwrap();
        for (row, want) in numbers(&case["pointLoad"]).iter().enumerate() {
            near(actual.get(row), *want, 1.0, &format!("{id} point load {row}"));
        }
        assert!(Tri6Lst::point_load(&positions, [50.0, 50.0], force).is_none());
    }
}

#[test]
fn tri6_stiffness_has_exactly_three_rigid_modes_and_loads_are_statically_equivalent() {
    for case in oracle()["elements"].as_array().unwrap() {
        let (element, positions) = oracle_element(case);
        let context = ElementContext { positions: positions.clone() };
        let k = element.stiffness_global(&context);
        let rigid: Vec<Vec<f64>> = vec![
            positions.iter().flat_map(|_| [1.0, 0.0]).collect(),
            positions.iter().flat_map(|_| [0.0, 1.0]).collect(),
            positions.iter().flat_map(|p| [-p[1], p[0]]).collect(),
        ];
        for mode in &rigid {
            let force = k.mul_vec(&VecD::from_vec(mode.clone()));
            assert!((0..12).all(|row| force.get(row).abs() < 1e-9), "rigid mode carries force");
        }
        let area = element.mass(&context).unwrap().get(0, 0);
        assert!(area > 0.0);
        let total: f64 = (0..6).map(|node| (0..6).map(|other| element.mounted_mass_cell(&positions, 2 * node, 2 * other).unwrap()).sum::<f64>()).sum();
        let triangle_area = 0.5 * ((positions[1][0] - positions[0][0]) * (positions[2][1] - positions[0][1]) - (positions[2][0] - positions[0][0]) * (positions[1][1] - positions[0][1])).abs();
        near(total, element.density * element.thickness * triangle_area, 1.0, "total mass");
        let uniform = Tri6Lst::area_load(&positions, [0.0, -2.0]).unwrap();
        for corner in 0..3 {
            assert!(uniform.get(2 * corner + 1).abs() < 1e-12, "a uniform area load carries nothing at a corner");
        }
        for midside in 3..6 {
            near(uniform.get(2 * midside + 1), -2.0 * triangle_area / 3.0, 1.0, "midside share");
        }
        let edge = Tri6Lst::edge_load(&positions, 0, [0.0, 1.0], [0.0, 1.0]).unwrap();
        let length = (positions[1][0] - positions[0][0]).hypot(positions[1][1] - positions[0][1]);
        near(edge.get(1), length / 6.0, 1.0, "edge corner share");
        near(edge.get(7), 4.0 * length / 6.0, 1.0, "edge midside share");
        near(edge.get(3), length / 6.0, 1.0, "edge corner share");
    }
}

#[test]
fn tri6_rejects_degenerate_and_misshaped_input() {
    let (element, positions) = oracle_element(&oracle()["elements"][0]);
    assert_eq!(element.node_ids().len() * element.dofs_per_node().len(), 12);
    assert_eq!(element.mounted_node_id_count(), Some(6));
    assert_eq!(element.mounted_node_id(5), Some("f"));
    assert_eq!(element.mounted_node_id(6), None);
    let flat = vec![[0.0; 3]; 6];
    assert!(element.stiffness_cell(&flat, 0, 0).is_none());
    assert!(element.mass_cell(&flat, 0, 0).is_none());
    assert!(element.stiffness_cell(&positions[..5], 0, 0).is_none());
    assert!(element.stiffness_cell(&positions, 12, 0).is_none());
    assert!(element.geometric_cell(&positions, &[0.0; 11], 0, 0).is_none());
    assert!(Tri6Lst::edge_load(&positions, 3, [0.0; 2], [0.0; 2]).is_none());
    assert!(Tri6Lst::area_load(&flat, [1.0, 1.0]).is_none());
}

// #region 🔖️Patch
struct Patch {
    model: AnalysisModel,
    case: LoadCase,
    field: Vec<(String, [f64; 2])>,
}

fn corner_position(i: usize, j: usize) -> [f64; 2] {
    let perturbed = [((1, 1), [1.15, 1.2]), ((2, 1), [1.9, 0.8])];
    perturbed.iter().find(|(key, _)| *key == (i, j)).map_or([i as f64, j as f64], |(_, position)| *position)
}

fn patch(quadratic: bool, kind: PlaneKind, load: impl Fn(f64) -> [f64; 2], support: impl Fn(&str, [f64; 2]) -> Vec<Dof>, field: impl Fn([f64; 2]) -> [f64; 2]) -> Patch {
    let (cells_x, cells_y) = (3usize, 2usize);
    let corner = |i: usize, j: usize| format!("c{i}_{j}");
    let mut nodes: std::collections::BTreeMap<String, [f64; 2]> = Default::default();
    let mut elements: Vec<Elements> = Vec::new();
    let mut right_edges: Vec<Vec<String>> = Vec::new();
    for j in 0..cells_y {
        for i in 0..cells_x {
            let (a, b, c, d) = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1));
            for (k, corners) in [[a, b, c], [a, c, d]].into_iter().enumerate() {
                let index = elements.len();
                let names: Vec<String> = corners.iter().map(|&(x, y)| corner(x, y)).collect();
                for (name, &(x, y)) in names.iter().zip(&corners) {
                    nodes.insert(name.clone(), corner_position(x, y));
                }
                let id = format!("t{index}");
                if quadratic {
                    let mut all = names.clone();
                    for (p, q) in [(0usize, 1usize), (1, 2), (2, 0)] {
                        let (low, high) = if names[p] < names[q] { (&names[p], &names[q]) } else { (&names[q], &names[p]) };
                        let name = format!("m{low}_{high}");
                        let (pp, pq) = (nodes[&names[p]], nodes[&names[q]]);
                        nodes.insert(name.clone(), [(pp[0] + pq[0]) / 2.0, (pp[1] + pq[1]) / 2.0]);
                        all.push(name);
                    }
                    if k == 0 && i == cells_x - 1 {
                        right_edges.push(all.clone());
                    }
                    elements.push(Tri6Lst { id, nodes: all.try_into().unwrap(), e: E, nu: NU, thickness: T, kind, density: 0.0 }.into());
                } else {
                    if k == 0 && i == cells_x - 1 {
                        right_edges.push(names.clone());
                    }
                    elements.push(Tri3Cst { id, nodes: names.try_into().unwrap(), e: E, nu: NU, thickness: T, kind, density: 0.0 }.into());
                }
            }
        }
    }
    let used: std::collections::BTreeSet<String> = elements.iter().flat_map(|element| element.node_ids()).collect();
    let nodes: Vec<Node> = nodes.iter().filter(|(name, _)| used.contains(*name)).map(|(name, p)| Node { id: name.clone(), pos: [p[0], p[1], 0.0] }).collect();
    let supports = nodes.iter().filter_map(|node| {
        let fixed = support(&node.id, [node.pos[0], node.pos[1]]);
        (!fixed.is_empty()).then(|| Support { node_id: node.id.clone(), fixed })
    }).collect();
    let mut nodal_loads = Vec::new();
    let lookup: std::collections::HashMap<&str, [f64; 2]> = nodes.iter().map(|node| (node.id.as_str(), [node.pos[0], node.pos[1]])).collect();
    for names in right_edges {
        let positions: Vec<[f64; 3]> = names.iter().map(|name| [lookup[name.as_str()][0], lookup[name.as_str()][1], 0.0]).collect();
        let (lower, upper) = (lookup[names[1].as_str()], lookup[names[2].as_str()]);
        let (q0, q1) = (load(lower[1]), load(upper[1]));
        let shares: Vec<(String, [f64; 2])> = if names.len() == 6 {
            let vector = Tri6Lst::edge_load(&positions, 1, q0, q1).expect("edge");
            [(1usize, names[1].clone()), (4, names[4].clone()), (2, names[2].clone())].into_iter().map(|(slot, name)| (name, [vector.get(2 * slot), vector.get(2 * slot + 1)])).collect()
        } else {
            let length = upper[1] - lower[1];
            vec![(names[1].clone(), [length * (2.0 * q0[0] + q1[0]) / 6.0, length * (2.0 * q0[1] + q1[1]) / 6.0]), (names[2].clone(), [length * (q0[0] + 2.0 * q1[0]) / 6.0, length * (q0[1] + 2.0 * q1[1]) / 6.0])]
        };
        for (name, share) in shares {
            nodal_loads.push(NodalLoad { node_id: name.clone(), dof: Dof::Tx, value: share[0] });
            nodal_loads.push(NodalLoad { node_id: name, dof: Dof::Ty, value: share[1] });
        }
    }
    let field = nodes.iter().map(|node| (node.id.clone(), field([node.pos[0], node.pos[1]]))).collect();
    Patch { model: AnalysisModel { nodes, elements, supports }, case: LoadCase { id: "load".into(), nodal_loads, member_loads: vec![], self_weight: false, thermal: vec![], prescribed: vec![] }, field }
}

fn solved(patch: &Patch) -> StaticResult {
    solve_multi_case(&patch.model, std::slice::from_ref(&patch.case), &[], [0.0; 3], &SolverSettings::default()).expect("patch solves").remove(&ResultSource::LoadCase("load".into())).unwrap()
}

fn fixed_left(_: &str, at: [f64; 2]) -> Vec<Dof> {
    match (at[0] == 0.0, at == [0.0, 0.0]) {
        (true, true) => vec![Dof::Tx, Dof::Ty],
        (true, false) => vec![Dof::Tx],
        _ => vec![],
    }
}

#[test]
fn uniaxial_patch_is_exact_on_a_distorted_mesh_for_both_orders_and_formulations() {
    let sigma = 40.0;
    for quadratic in [true, false] {
        for kind in [PlaneKind::Stress, PlaneKind::Strain] {
            let (stretch, contraction) = if kind == PlaneKind::Stress { (1.0 / E, -NU / E) } else { ((1.0 - NU * NU) / E, -NU * (1.0 + NU) / E) };
            let case = patch(quadratic, kind, |_| [sigma * T, 0.0], fixed_left, |p| [stretch * sigma * p[0], contraction * sigma * p[1]]);
            let result = solved(&case);
            for displacement in &result.displacements {
                let want = case.field.iter().find(|(id, _)| *id == displacement.node_id).unwrap().1;
                assert!((displacement.values[0] - want[0]).abs() < 1e-9 && (displacement.values[1] - want[1]).abs() < 1e-9, "quadratic {quadratic} {kind:?} {}: {:?} != {want:?}", displacement.node_id, &displacement.values[..2]);
            }
            for (_, element) in &result.elements {
                let ElementResult::Plane { gauss } = element else { panic!("plane result") };
                for g in gauss {
                    assert!((g.sxx - sigma).abs() < 1e-8 * sigma && g.syy.abs() < 1e-8 * sigma && g.sxy.abs() < 1e-8 * sigma, "quadratic {quadratic} {kind:?}: {g:?}");
                }
            }
        }
    }
}

#[test]
fn pure_bending_patch_is_exact_for_tri6_on_a_distorted_mesh_but_not_for_tri3() {
    let (kappa, length) = (0.01, 3.0);
    let omega = kappa * length / 2.0;
    let field = |p: [f64; 2]| [kappa * p[0] * p[1] - omega * p[1], -kappa / 2.0 * (p[0] * p[0] + NU * p[1] * p[1]) + omega * p[0]];
    let supports = |_: &str, at: [f64; 2]| match (at == [0.0, 0.0], at == [length, 0.0]) {
        (true, _) => vec![Dof::Tx, Dof::Ty],
        (_, true) => vec![Dof::Ty],
        _ => vec![],
    };
    let build = |quadratic: bool| {
        let mut case = patch(quadratic, PlaneKind::Stress, |y| [E * kappa * y * T, 0.0], supports, field);
        let left: Vec<Vec<String>> = case.model.elements.iter().enumerate().filter(|(index, _)| index % 2 == 1 && (index / 2) % 3 == 0).map(|(_, element)| element.node_ids()).collect();
        let position = |id: &str| case.model.nodes.iter().find(|node| node.id == id).map(|node| [node.pos[0], node.pos[1]]).unwrap();
        let mut loads = Vec::new();
        for names in left {
            let (d, a) = (names[2].clone(), names[0].clone());
            let (pd, pa) = (position(&d), position(&a));
            let q = |p: [f64; 2]| -E * kappa * p[1] * T;
            if names.len() == 6 {
                let positions: Vec<[f64; 3]> = names.iter().map(|name| { let p = position(name); [p[0], p[1], 0.0] }).collect();
                let vector = Tri6Lst::edge_load(&positions, 2, [q(pd), 0.0], [q(pa), 0.0]).unwrap();
                for slot in [2usize, 5, 0] {
                    loads.push(NodalLoad { node_id: names[slot].clone(), dof: Dof::Tx, value: vector.get(2 * slot) });
                }
            } else {
                let span = pd[1] - pa[1];
                loads.push(NodalLoad { node_id: d, dof: Dof::Tx, value: span * (2.0 * q(pd) + q(pa)) / 6.0 });
                loads.push(NodalLoad { node_id: a, dof: Dof::Tx, value: span * (q(pd) + 2.0 * q(pa)) / 6.0 });
            }
        }
        case.case.nodal_loads.extend(loads);
        case
    };
    let quadratic = build(true);
    let result = solved(&quadratic);
    let scale = quadratic.field.iter().fold(0.0f64, |m, (_, v)| m.max(v[0].abs()).max(v[1].abs()));
    for displacement in &result.displacements {
        let want = quadratic.field.iter().find(|(id, _)| *id == displacement.node_id).unwrap().1;
        assert!((displacement.values[0] - want[0]).abs() < 1e-9 * scale && (displacement.values[1] - want[1]).abs() < 1e-9 * scale, "{}: {:?} != {want:?}", displacement.node_id, &displacement.values[..2]);
    }
    let linear = build(false);
    let result = solved(&linear);
    let worst = result.displacements.iter().map(|d| { let want = linear.field.iter().find(|(id, _)| *id == d.node_id).unwrap().1; (d.values[1] - want[1]).abs().max((d.values[0] - want[0]).abs()) }).fold(0.0f64, f64::max);
    assert!(worst > 1e-3 * scale, "a constant-strain mesh cannot reproduce pure bending, worst {worst}");
}
// #endregion 🔖️Patch

// #region 🔖️Cantilever
fn dense(density: f64, nx: usize, ny: usize, quadratic: bool, traction: Traction) -> Plate {
    let mut plate = plate(nx, ny, 6.0, 1.0, quadratic, PlaneKind::Stress, E, NU, traction, Fix::Clamped);
    for element in &mut plate.model.elements {
        match element {
            Elements::Tri3Cst(t) => t.density = density,
            Elements::Tri6Lst(t) => t.density = density,
            _ => {}
        }
    }
    plate
}

#[test]
fn tri6_beats_cst_at_equal_dof_and_matches_the_numpy_oracle_and_timoshenko() {
    let fixture = oracle();
    let cantilever = &fixture["cantilever"];
    let analytic = -timoshenko_tip(cantilever["length"].as_f64().unwrap(), cantilever["height"].as_f64().unwrap(), E, E / (2.0 * (1.0 + NU)), cantilever["shear"].as_f64().unwrap());
    let mut errors = std::collections::BTreeMap::new();
    for mesh in cantilever["meshes"].as_array().unwrap() {
        let (nx, ny) = (mesh["nx"].as_u64().unwrap() as usize, mesh["ny"].as_u64().unwrap() as usize);
        let quadratic = mesh["mode"] == "t6";
        let plate = dense(1.0, nx, ny, quadratic, Traction::Uniform([0.0, -1.0]));
        let tip = tip_uy(&plate, &solve_plate(&plate, &SolverSettings::default()).unwrap());
        assert!(relative(tip, mesh["tip"].as_f64().unwrap()) < 1e-9, "{nx}x{ny} {quadratic}: engine {tip} vs numpy {}", mesh["tip"]);
        errors.insert((mesh["freeDofs"].as_u64().unwrap(), quadratic), relative(tip, analytic));
    }
    for dofs in [72, 240] {
        let (linear, quadratic) = (errors[&(dofs, false)], errors[&(dofs, true)]);
        assert!(quadratic < 0.1 * linear, "{dofs} dofs: tri6 {quadratic} vs cst {linear}");
    }
    assert!(errors[&(240, true)] < 0.01 && errors[&(72, true)] < 0.02 && errors[&(240, true)] < errors[&(72, true)]);
    assert!(errors[&(240, false)] > 0.15, "the constant-strain triangle still locks at 240 dofs");
}

#[test]
fn modal_and_buckling_of_tri6_meshes_match_numpy_and_beam_theory() {
    let fixture = oracle();
    let (length, height) = (fixture["cantilever"]["length"].as_f64().unwrap(), fixture["cantilever"]["height"].as_f64().unwrap());
    let euler_hz = 1.875_104_068_7f64.powi(2) * (E * height * height / 12.0 / length.powi(4)).sqrt() / (2.0 * std::f64::consts::PI);
    for mesh in fixture["cantilever"]["meshes"].as_array().unwrap() {
        let (nx, ny) = (mesh["nx"].as_u64().unwrap() as usize, mesh["ny"].as_u64().unwrap() as usize);
        let quadratic = mesh["mode"] == "t6";
        let plate = dense(1.0, nx, ny, quadratic, Traction::Uniform([0.0, -1.0]));
        let settings = SolverSettings { eigen_tolerance: 1e-10, eigen_max_iterations: 400, ..Default::default() };
        let modal = modal(&plate.model, 3, &settings).expect("modal converges");
        for (actual, want) in modal.frequencies_hz.iter().zip(numbers(&mesh["frequenciesHz"])) {
            assert!(relative(*actual, want) < 1e-6, "{nx}x{ny} {quadratic}: {actual} vs numpy {want}");
        }
        if quadratic && nx == 12 {
            assert!(relative(modal.frequencies_hz[0], euler_hz) < 0.03, "{} vs Euler-Bernoulli {euler_hz}", modal.frequencies_hz[0]);
        }
    }
    let column = &fixture["column"];
    let (column_length, column_height) = (column["length"].as_f64().unwrap(), column["height"].as_f64().unwrap());
    let euler = std::f64::consts::PI.powi(2) * E * T * column_height.powi(3) / 12.0 / (4.0 * column_length * column_length);
    for mesh in column["meshes"].as_array().unwrap() {
        let (nx, ny) = (mesh["nx"].as_u64().unwrap() as usize, mesh["ny"].as_u64().unwrap() as usize);
        let quadratic = mesh["mode"] == "t6";
        let plate = plate(nx, ny, column_length, column_height, quadratic, PlaneKind::Stress, E, NU, Traction::Uniform([-1.0, 0.0]), Fix::Clamped);
        let settings = SolverSettings { eigen_tolerance: 1e-10, eigen_max_iterations: 400, ..Default::default() };
        let result = buckling(&plate.model, &plate.case, 1, [0.0; 3], &settings).expect("buckling converges");
        assert!(relative(result.factors[0], mesh["factor"].as_f64().unwrap()) < 1e-6, "{nx}x{ny} {quadratic}: {} vs numpy {}", result.factors[0], mesh["factor"]);
        if quadratic {
            assert!(relative(result.factors[0], euler) < 0.02, "{} vs Euler {euler}", result.factors[0]);
        }
    }
}

#[test]
fn tri6_regions_mix_with_bars_in_static_modal_and_buckling_analyses() {
    let mut mixed = dense(1.0, 6, 1, true, Traction::Uniform([0.0, -1.0]));
    mixed.model.nodes.push(Node { id: "post".into(), pos: [8.0, 3.0, 0.0] });
    mixed.model.elements.push(Bar2 { id: "strut".into(), start: lattice_id(12, 0), end: "post".into(), e: E, area: 0.05, density: 1.0 }.into());
    mixed.model.supports.push(Support { node_id: "post".into(), fixed: vec![Dof::Tx, Dof::Ty] });
    let alone = dense(1.0, 6, 1, true, Traction::Uniform([0.0, -1.0]));
    let (with, without) = (solve_plate(&mixed, &SolverSettings::default()).unwrap(), solve_plate(&alone, &SolverSettings::default()).unwrap());
    assert!(tip_uy(&mixed, &with).abs() < tip_uy(&alone, &without).abs(), "the strut stiffens the tip");
    let applied: f64 = mixed.case.nodal_loads.iter().filter(|load| load.dof == Dof::Ty).map(|load| load.value).sum();
    let reaction: f64 = with.reactions.iter().filter(|r| r.dof == Dof::Ty).map(|r| r.value).sum();
    assert!((applied + reaction).abs() < 1e-9, "vertical equilibrium {applied} + {reaction}");
    assert!(with.checks.residual_norm < 1e-9);
    let frequencies = modal(&mixed.model, 2, &SolverSettings::default()).unwrap().frequencies_hz;
    assert!(frequencies[0] > modal(&alone.model, 1, &SolverSettings::default()).unwrap().frequencies_hz[0]);
    let compression = LoadCase { id: "push".into(), nodal_loads: vec![NodalLoad { node_id: lattice_id(12, 0), dof: Dof::Tx, value: -0.5 }, NodalLoad { node_id: lattice_id(12, 2), dof: Dof::Tx, value: -0.5 }], member_loads: vec![], self_weight: false, thermal: vec![], prescribed: vec![] };
    assert!(buckling(&mixed.model, &compression, 1, [0.0; 3], &SolverSettings::default()).unwrap().factors[0] > 0.0);
}
// #endregion 🔖️Cantilever
