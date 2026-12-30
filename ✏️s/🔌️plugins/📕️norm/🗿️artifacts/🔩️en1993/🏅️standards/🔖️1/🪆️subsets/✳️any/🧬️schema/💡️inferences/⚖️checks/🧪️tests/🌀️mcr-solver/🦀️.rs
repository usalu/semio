//! 🌀️ The banded solve of the smallest critical load factor of 6.3.2.2 against scipy.linalg.eigh (`🔮️oracles/🌀️mcr-solver`) and against every eigenvalue of the dense matrix by Jacobi rotations, and the store that solves equal inputs once.

use crate::clauses::mcr_fe::{mcr_fe, BeamProps, Load, McrResult, Restraints, SolveStore, Support};
use serde_json::Value;

fn vectors() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("vectors")
}

fn number(row: &Value, key: &str) -> f64 {
    row[key].as_f64().unwrap_or_else(|| panic!("missing {key}"))
}

fn cases(vectors: &Value) -> &[Value] {
    vectors["cases"].as_array().expect("cases")
}

/// 🧮️ Solves one stored case with `solve`, the banded or the dense solver.
fn run<T>(vectors: &Value, row: &Value, solve: impl Fn(&BeamProps, &Load, &Restraints) -> T) -> T {
    let (l, psi) = (number(row, "length"), number(row, "psi"));
    let props = BeamProps { l, e: number(vectors, "e"), g: number(vectors, "g"), iz: number(row, "iz"), it: number(row, "it"), iw: number(row, "iw") };
    let pairs = |key: &str| row[key].as_array().expect("pairs").clone();
    let restraints = Restraints {
        supports: pairs("supports").iter().map(|s| if s[1] == true { Support::fixed(s[0].as_f64().expect("x")) } else { Support::fork(s[0].as_f64().expect("x")) }).collect(),
        torsional_spring_per_length: number(row, "torsionalSpring"),
        lateral_springs: pairs("lateralSprings").iter().map(|s| (s[0].as_f64().expect("x"), s[1].as_f64().expect("k"))).collect(),
    };
    let load = row["load"].as_str().expect("load");
    let moment = |x: f64| match load {
        "udl" => x * (l - x) / 2.0,
        "linear" => 1.0 + (psi - 1.0) * x / l,
        _ => 1.0,
    };
    let line = |_: f64| f64::from(u8::from(load == "udl"));
    solve(&props, &Load { moment: &moment, line_load: &line, zg: number(row, "loadHeight") }, &restraints)
}

fn assert_close(a: f64, b: f64, rel: f64, what: &str) {
    assert!((a - b).abs() <= rel * b.abs(), "{what}: {a} vs {b}");
}

#[test]
fn the_load_factor_and_the_twist_match_scipy() {
    let vectors = vectors();
    let elements = vectors["elements"].as_u64().expect("elements") as usize;
    for row in cases(&vectors) {
        let name = row["name"].as_str().expect("name");
        let result = run(&vectors, row, |p, load, r| mcr_fe(p, load, r, elements)).unwrap_or_else(|| panic!("{name}: no load factor"));
        assert_close(result.lambda, number(row, "lambda"), 1e-8, name);
        let expected: Vec<f64> = row["twist"].as_array().expect("twist").iter().map(|t| t.as_f64().expect("twist")).collect();
        let found: Vec<f64> = result.mode_phi.iter().copied().step_by(elements / (expected.len() - 1)).collect();
        assert_eq!(found.len(), expected.len(), "{name}");
        let scale = found.iter().zip(&expected).map(|(a, b)| a * b).sum::<f64>() / expected.iter().map(|b| b * b).sum::<f64>();
        for (a, b) in found.iter().zip(&expected) {
            assert!((a / scale - b).abs() <= 1e-6, "{name}: twist {} vs {b}", a / scale);
        }
    }
}

#[test]
fn the_load_factor_is_the_smallest_positive_one_of_the_dense_matrix() {
    let vectors = vectors();
    for row in cases(&vectors) {
        let name = row["name"].as_str().expect("name");
        let banded = run(&vectors, row, |p, load, r| mcr_fe(p, load, r, 8)).unwrap_or_else(|| panic!("{name}: no load factor"));
        let dense = run(&vectors, row, |p, load, r| dense_mcr(p, load, r, 8)).unwrap_or_else(|| panic!("{name}: no dense load factor"));
        assert_close(banded.lambda, dense, 1e-9, name);
    }
}

#[test]
fn a_beam_without_moment_or_with_numbers_that_are_not_finite_has_no_load_factor() {
    let vectors = vectors();
    let row = &cases(&vectors)[0];
    let (none, senseless) = (|_: f64| 0.0, |_: f64| f64::NAN);
    assert!(run(&vectors, row, |p, _, r| mcr_fe(p, &Load { moment: &none, line_load: &none, zg: 0.0 }, r, 8)).is_none());
    assert!(run(&vectors, row, |p, _, r| mcr_fe(p, &Load { moment: &senseless, line_load: &none, zg: 0.0 }, r, 8)).is_none());
}

#[test]
fn equal_inputs_are_solved_once_and_every_changed_input_again() {
    let store = SolveStore::default();
    let solves = std::cell::Cell::new(0);
    let solve = || {
        solves.set(solves.get() + 1);
        Some(McrResult { lambda: f64::from(solves.get()), mode_v: Vec::new(), mode_phi: Vec::new(), stations: Vec::new() })
    };
    let key = std::array::from_fn(|i| (i as f64).to_bits());
    let first = store.shared(key, solve);
    assert!(std::sync::Arc::ptr_eq(&first, &store.shared(key, solve)));
    assert_eq!(solves.get(), 1);
    for i in 0..key.len() {
        let mut changed = key;
        changed[i] = 99.5_f64.to_bits();
        store.shared(changed, solve);
        assert_eq!(solves.get(), 2 + i as i32, "input {i}");
    }
    assert!(std::sync::Arc::ptr_eq(&first, &store.shared(key, solve)));
}

const GP: [(f64, f64); 4] = [
    (0.069431844202973714, 0.173927422568727),
    (0.330009478207571867, 0.326072577431273),
    (0.669990521792428133, 0.326072577431273),
    (0.930568155797026286, 0.173927422568727),
];

fn shape(xi: f64, h: f64) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let n = [1.0 - 3.0 * xi * xi + 2.0 * xi.powi(3), h * (xi - 2.0 * xi * xi + xi.powi(3)), 3.0 * xi * xi - 2.0 * xi.powi(3), h * (-xi * xi + xi.powi(3))];
    let d1 = [(-6.0 * xi + 6.0 * xi * xi) / h, 1.0 - 4.0 * xi + 3.0 * xi * xi, (6.0 * xi - 6.0 * xi * xi) / h, -2.0 * xi + 3.0 * xi * xi];
    let d2 = [(-6.0 + 12.0 * xi) / (h * h), (-4.0 + 6.0 * xi) / h, (6.0 - 12.0 * xi) / (h * h), (-2.0 + 6.0 * xi) / h];
    (n, d1, d2)
}

fn cholesky_solve_lower(k: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = k.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut s = k[i][j];
            for p in 0..j {
                s -= l[i][p] * l[j][p];
            }
            if i == j {
                if s <= 0.0 {
                    return None;
                }
                l[i][i] = s.sqrt();
            } else {
                l[i][j] = s / l[j][j];
            }
        }
    }
    Some(l)
}

fn jacobi(a: &mut Vec<Vec<f64>>) -> Vec<f64> {
    let n = a.len();
    for _ in 0..100 {
        let mut off = 0.0;
        for i in 0..n {
            for j in 0..i {
                off += a[i][j] * a[i][j];
            }
        }
        if off < 1e-24 {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                if a[p][q].abs() < 1e-30 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
            }
        }
    }
    (0..n).map(|i| a[i][i]).collect()
}

/// 🧱️ The same finite elements assembled as full matrices, with every eigenvalue by Jacobi rotations.
fn dense_mcr(p: &BeamProps, load: &Load, r: &Restraints, n_el: usize) -> Option<f64> {
    let nn = n_el + 1;
    let nd = 4 * nn;
    let h = p.l / n_el as f64;
    let mut ke = vec![vec![0.0; nd]; nd];
    let mut kh = vec![vec![0.0; nd]; nd];
    for el in 0..n_el {
        let x0 = el as f64 * h;
        let base = 4 * el;
        for &(xi, w) in GP.iter() {
            let (n, d1, d2) = shape(xi, h);
            let x = x0 + xi * h;
            let m = (load.moment)(x);
            let q = (load.line_load)(x);
            let wgt = w * h;
            for a in 0..4 {
                for b in 0..4 {
                    let (ia, ib) = (base + 4 * (a / 2) + a % 2, base + 4 * (b / 2) + b % 2);
                    ke[ia][ib] += wgt * p.e * p.iz * d2[a] * d2[b];
                    ke[ia + 2][ib + 2] += wgt * (p.e * p.iw * d2[a] * d2[b] + p.g * p.it * d1[a] * d1[b] + r.torsional_spring_per_length * n[a] * n[b]);
                    kh[ia][ib + 2] += -wgt * m * d2[a] * n[b];
                    kh[ib + 2][ia] += -wgt * m * d2[a] * n[b];
                    kh[ia + 2][ib + 2] += -wgt * q * load.zg * n[a] * n[b];
                }
            }
        }
    }
    for &(x, k) in &r.lateral_springs {
        let j = ((x / h).round() as usize).min(n_el);
        ke[4 * j][4 * j] += k;
    }
    let mut fixed = vec![false; nd];
    for s in &r.supports {
        let j = ((s.x / h).round() as usize).min(n_el);
        fixed[4 * j] |= s.lateral;
        fixed[4 * j + 1] |= s.lateral_rotation;
        fixed[4 * j + 2] |= s.twist;
        fixed[4 * j + 3] |= s.warping;
    }
    let free: Vec<usize> = (0..nd).filter(|&i| !fixed[i]).collect();
    let n = free.len();
    let sub = |m: &Vec<Vec<f64>>| -> Vec<Vec<f64>> { (0..n).map(|i| (0..n).map(|j| m[free[i]][free[j]]).collect()).collect() };
    let mut kes = sub(&ke);
    let mut khs = sub(&kh);
    let d: Vec<f64> = (0..n).map(|i| 1.0 / kes[i][i].max(1e-300).sqrt()).collect();
    for i in 0..n {
        for j in 0..n {
            kes[i][j] *= d[i] * d[j];
            khs[i][j] *= d[i] * d[j];
        }
    }
    let l = cholesky_solve_lower(&kes)?;
    let mut y = vec![vec![0.0; n]; n];
    for c in 0..n {
        for i in 0..n {
            let mut s = khs[i][c];
            for k in 0..i {
                s -= l[i][k] * y[k][c];
            }
            y[i][c] = s / l[i][i];
        }
    }
    let mut cmat = vec![vec![0.0; n]; n];
    for r_ in 0..n {
        for i in 0..n {
            let mut s = y[r_][i];
            for k in 0..i {
                s -= l[i][k] * cmat[r_][k];
            }
            cmat[r_][i] = s / l[i][i];
        }
    }
    let sym: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| 0.5 * (cmat[i][j] + cmat[j][i])).collect()).collect();
    let scale = sym.iter().flatten().fold(0.0_f64, |a, &b| a.max(b.abs())).max(1e-300);
    let mut work: Vec<Vec<f64>> = sym.iter().map(|r| r.iter().map(|v| v / scale).collect()).collect();
    let vals = jacobi(&mut work);
    let (idx, mu) = vals.iter().enumerate().fold((usize::MAX, 0.0), |acc, (i, &m)| if m * scale < acc.1 { (i, m * scale) } else { acc });
    if idx == usize::MAX {
        return None;
    }
    Some(-1.0 / mu)
}

/// ♾️ A load matrix that overflows, is zero or is not a number has no critical factor, and the search for one ends.
#[test]
fn a_load_without_a_finite_matrix_ends_the_search_without_a_result() {
    let props = BeamProps { l: 6000.0, e: 210_000.0, g: 81_000.0, iz: 3.923e7, it: 1.027e6, iw: 4.869e11 };
    let restraints = Restraints { supports: vec![Support::fork(0.0), Support::fork(6000.0)], torsional_spring_per_length: 0.0, lateral_springs: Vec::new() };
    for (moment, solved) in [(1.0, true), (0.0, false), (f64::MAX, false), (f64::INFINITY, false), (f64::NAN, false)] {
        let found = mcr_fe(&props, &Load { moment: &|_| moment, line_load: &|_| 0.0, zg: 0.0 }, &restraints, 16);
        assert_eq!(found.is_some(), solved, "moment {moment}");
    }
}
