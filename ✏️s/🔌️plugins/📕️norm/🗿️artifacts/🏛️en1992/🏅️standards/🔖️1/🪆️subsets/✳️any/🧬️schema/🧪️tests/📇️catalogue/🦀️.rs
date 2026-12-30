//! 📇️ Worked examples E-01 … E-18 of the EN 1992 target specification and the fixed defects as catalogue tests; expected values are hand-checked and independent of the implementation.

use semio_s_artifact_norm_en1992_checks::*;
use semio_s_plugin_norm_compliance::{ndp_is_verified, AnnexChoice, CheckStatus};

const DE: AnnexChoice = AnnexChoice::De;
const EN: AnnexChoice = AnnexChoice::En;

fn out(id: &str, case: &Case, key: &str) -> Outcome {
    evaluate_outcomes(id, case).unwrap_or_else(|e| panic!("{id}: {e}")).into_iter().find(|o| o.key == key).unwrap_or_else(|| panic!("{id}: no outcome {key}"))
}

fn v(id: &str, case: &Case, key: &str) -> f64 {
    out(id, case, key).value()
}

fn u(id: &str, case: &Case, key: &str) -> f64 {
    out(id, case, key).utilization()
}

fn near(a: f64, b: f64, rel: f64, what: &str) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-12), "{what}: got {a}, expected {b} (rel {rel})");
}

fn rect_bars(case: Case, ys: &[f64], zs: &[f64], a: f64) -> Case {
    case.with_l("bar_y", ys).with_l("bar_z", zs).with_l("bar_a", &vec![a; ys.len()])
}

fn column_e11(annex: AnnexChoice) -> Case {
    rect_bars(Case::new("col", annex).with_n("fck", 30.0).with_n("b", 400.0).with_n("h", 400.0).with_n("fyk", 500.0), &[-150.0, 150.0, -150.0, 150.0], &[-150.0, -150.0, 150.0, 150.0], 490.87)
}

#[test]
fn e01_rectangular_beam_bending() {
    let c = Case::new("b", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("d", 450.0).with_n("m_ed", 250.0e6).with_n("as_provided", 1571.0);
    near(v("S-03", &c, "as1") * 1e6, 1487.0, 2e-3, "A_s1");
    near(v("S-03", &c, "xi"), 0.3522, 2e-3, "xi");
    near(u("S-03", &c, "util"), 0.947, 2e-3, "utilisation");
}

#[test]
fn e02_parabola_rectangle_and_block() {
    let c = Case::new("m", DE).with_n("fck", 30.0);
    near(v("M-05", &c.clone().with_n("eps", 1.0), "sigma_c") / 1e6, 12.75, 1e-9, "sigma(1.0)");
    near(v("M-05", &c.clone().with_n("eps", 2.0), "sigma_c") / 1e6, 17.0, 1e-9, "sigma(2.0)");
    assert_eq!(v("M-05", &c.clone().with_n("eps", -0.1), "sigma_c"), 0.0);
    near(v("M-05", &c.clone().with_n("eps", 3.5), "alpha_r"), 13.76 / 17.0, 2e-3, "alpha_R");
    near(v("M-05", &c.with_n("eps", 3.5), "delta_r"), 0.416, 5e-3, "delta_R");
}

#[test]
fn e03_shear_with_links_variable_strut_de_and_ec() {
    let c = Case::new("v", DE).with_n("fck", 30.0).with_n("bw", 300.0).with_n("z", 405.0).with_n("v_ed", 200.0e3);
    near(v("V-03", &c, "cot_theta"), 2.194, 2e-3, "cot θ");
    near(v("V-03", &c, "v_rd_max"), 584.6e3, 3e-3, "V_Rd,max");
    near(v("V-03", &c, "asw_req"), 0.5177, 3e-3, "A_sw/s");
    let ec = Case::new("v", EN).with_n("fck", 30.0).with_n("bw", 300.0).with_n("z", 405.0).with_n("v_ed", 200.0e3);
    near(v("V-03", &ec, "cot_theta"), 2.5, 1e-12, "EC cot θ");
    near(v("V-03", &ec, "asw_req"), 0.4543, 2e-3, "EC A_sw/s");
    let big = ec.clone().with_n("v_ed", 500.0e3);
    assert!(v("V-03", &big, "cot_theta") < 2.2 && v("V-03", &big, "cot_theta") > 2.0, "variable strut inclination under high shear");
}

#[test]
fn e04_shear_without_links() {
    let c = Case::new("v", DE).with_n("fck", 30.0).with_n("bw", 300.0).with_n("d", 450.0).with_n("asl", 1257.0);
    near(v("V-02", &c, "v_rd_c"), 68.27e3, 5e-3, "DE V_Rd,c");
    let ec = Case::new("v", EN).with_n("fck", 30.0).with_n("bw", 300.0).with_n("d", 450.0).with_n("asl", 1257.0);
    near(v("V-02", &ec, "v_rd_c"), 81.9e3, 5e-3, "EC V_Rd,c");
    assert!(u("V-02", &c.with_n("v_ed", 80.0e3), "util") > 1.1);
}

#[test]
fn e05_punching_interior() {
    let c = Case::new("p", DE).with_n("fck", 30.0).with_n("d", 210.0).with_n("c1", 400.0).with_n("v_ed", 700.0e3).with_n("rho_ly", 0.01).with_n("rho_lz", 0.01);
    near(v("P-03", &c, "v_ed") / 1e6, 0.8650, 2e-3, "v_Ed");
    near(u("P-03", &c, "util"), 1.174, 3e-3, "util");
    near(v("P-04", &c, "asw_req") * 1e6, 2.5 * 459.7, 5e-3, "A_sw of the first row, κ_sw = 2.5 of the DE annex");
    near(v("P-04", &c, "r_out") * 1e3, 537.0, 5e-3, "r_out");
    assert!(u("P-03", &c, "util_max") < 1.0);
}

#[test]
fn na_de_reduces_c_rd_c_of_interior_columns_with_small_u0_over_d_and_the_en_annex_does_not() {
    let (small, floor) = (0.8 / 0.255, 0.5);
    near(c_rd_c_numerator(DE, Position::Interior, small), 0.18 * (0.1 * small + 0.6), 1e-12, "DE reduced numerator");
    near(c_rd_c_numerator(DE, Position::Interior, floor), 0.15, 1e-12, "DE floor of the numerator");
    for u0_over_d in [small, floor, 4.0, 7.0] {
        near(c_rd_c_numerator(EN, Position::Interior, u0_over_d), 0.18, 1e-12, "EN numerator is never reduced");
    }
    near(c_rd_c_numerator(DE, Position::Interior, 4.0), 0.18, 1e-12, "DE at the limit");
    near(c_rd_c_numerator(DE, Position::Edge, small), 0.18, 1e-12, "DE edge column");
    let case = |annex| Case::new("p", annex).with_n("fck", 30.0).with_n("d", 255.0).with_n("c1", 200.0).with_n("v_ed", 500.0e3).with_n("rho_ly", 0.005).with_n("rho_lz", 0.005);
    let v_rd_c = |annex| v("P-03", &case(annex), "v_ed") / u("P-03", &case(annex), "util");
    let k = 1.0 + (200.0_f64 / 255.0).sqrt();
    let main = |numerator: f64| numerator / 1.5 * k * (100.0 * 0.005 * 30.0_f64).powf(1.0 / 3.0) * 1.0e6;
    near(v_rd_c(DE), main(0.18 * (0.1 * small + 0.6)), 1e-9, "DE v_Rd,c of a 200 mm column");
    near(v_rd_c(EN), main(0.18), 1e-9, "EN v_Rd,c of a 200 mm column");
}

#[test]
fn e06_torsion_and_interaction() {
    let c = Case::new("t", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("t_ed", 20.0e6).with_n("cot_theta", 1.0);
    near(v("T-01", &c, "tef") * 1e3, 93.75, 1e-9, "t_ef");
    near(out("T-02", &c, "util").capacity * 1.0, 0.525 / 0.75 * 100.2e3, 2e-3, "T_Rd,max");
    near(v("T-02", &c, "asw_s"), 0.2745, 3e-3, "A_sw/s");
    near(v("T-02", &c, "asl") * 1e6, 336.3, 3e-3, "ΣA_sl");
    let i = c.with_n("bw", 300.0).with_n("d", 450.0).with_n("asl", 1257.0).with_n("v_ed", 150.0e3);
    near(u("T-04", &i, "util_max"), 0.4789, 5e-3, "interaction with ν = 0.525 of torsion");
}

#[test]
fn e07_anchorage_and_lap() {
    let c = Case::new("b", DE).with_n("fck", 30.0).with_n("phi", 20.0).with_n("cd", 45.0);
    near(v("B-02", &c, "lb_rqd"), 0.8525, 2e-3, "l_b,rqd");
    near(v("B-03", &c, "lbd"), 0.6927, 2e-3, "l_bd");
    near(v("B-04", &c.with_n("rho1", 50.0), "l0"), 2.0 * 0.6927, 3e-3, "l_0 with α_6 = 2.0 of Table 8.3DE");
}

#[test]
fn e08_two_pile_cap_strut_and_tie() {
    let c = Case::new("st", DE)
        .with_l("node_x", &[-100.0, 100.0, -600.0, 600.0])
        .with_l("node_y", &[650.0, 650.0, 0.0, 0.0])
        .with_l("member_i", &[0.0, 1.0, 2.0, 0.0, 0.0])
        .with_l("member_j", &[2.0, 3.0, 3.0, 1.0, 3.0])
        .with_l("load_y", &[-1000.0e3, -1000.0e3, 0.0, 0.0])
        .with_l("support_node", &[2.0, 2.0, 3.0])
        .with_l("support_dof", &[0.0, 1.0, 1.0]);
    near(v("ST-04", &c, "force_2"), 769.2e3, 2e-3, "tie force");
    near(-v("ST-04", &c, "force_0"), 1261.6e3, 2e-3, "strut force");
    assert!(v("ST-04", &c, "force_4").abs() < 1.0, "diagonal carries nothing by symmetry");
}

#[test]
fn e09_crack_width_and_span_depth() {
    let c = Case::new("w", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("d", 450.0).with_n("as", 1257.0).with_n("c", 40.0).with_n("phi", 20.0).with_n("m_qp", 150.0e6).with_n("alpha_e", 6.06);
    near(v("SL-06", &c, "x"), 0.1279, 3e-3, "x");
    near(v("SL-06", &c, "sr_max"), 0.2366, 3e-3, "s_r,max");
    near(out("SL-06", &c, "util").demand, 0.298e-3, 1e-2, "w_k");
    near(u("SL-06", &c, "util"), 0.99, 1.5e-2, "w_k utilisation");
    let ld = |as_: f64| Case::new("ld", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("d", 450.0).with_n("as", as_).with_n("span", 9000.0);
    near(v("SL-07", &ld(445.5), "ld_limit"), 34.03, 2e-3, "(l/d) rho<rho0");
    near(v("SL-07", &ld(1350.0), "ld_limit"), 15.5, 2e-3, "(l/d) rho>rho0");
}

#[test]
fn e10_creep_and_shrinkage() {
    let c = Case::new("cs", DE).with_n("fck", 30.0).with_n("rh", 50.0).with_n("h0", 187.5).with_n("t0", 28.0);
    near(v("A-01", &c, "phi_inf"), 2.389, 2e-3, "φ(∞,28)");
    near(v("A-02", &c, "eps_cs_inf"), 468.9e-6, 2e-3, "ε_cs,∞");
    near(v("M-11", &c, "eps_cs_inf"), 468.9e-6, 2e-3, "ε_cs = ε_cd + ε_ca of the materials view M-11");
}

#[test]
fn e11_column_interaction_and_slenderness() {
    let c = column_e11(DE);
    near(v("S-02", &c, "n_rd0"), 3574.0e3, 1e-3, "N_Rd,0");
    let s04 = c.clone().with_n("n_ed", 1500.0e3);
    near(v("S-04", &s04, "m_rd"), 235.6e3, 5e-3, "M_Rd");
    near(v("S-04", &s04, "x") * 1e3, 248.8, 5e-3, "x");
    let s05 = Case::new("b", DE).with_n("n_rd", 3574.0e3).with_n("m_rdy", 235.6e6).with_n("m_rdz", 235.6e6).with_n("n_ed", 1500.0e3).with_n("m_edy", 150.0e6).with_n("m_edz", 120.0e6);
    near(v("S-05", &s05, "exponent"), 1.266, 2e-3, "a");
    near(u("S-05", &s05, "util"), 0.990, 3e-3, "Eq. 5.39");
    let sl = Case::new("sl", EN).with_n("fck", 30.0).with_n("b", 400.0).with_n("h", 400.0).with_n("n_ed", 1500.0e3).with_n("l0", 4000.0).with_n("as", 1963.5);
    near(v("A-09", &sl, "lambda"), 34.64, 1e-3, "λ");
    near(v("A-09", &sl, "lambda_lim"), 17.7258, 1e-5, "λ_lim");
    let nc = Case::new("nc", DE).with_n("fck", 30.0).with_n("b", 400.0).with_n("h", 400.0).with_n("n_ed", 1500.0e3).with_n("l0", 4000.0).with_n("as", 1963.5).with_n("is", 150.0).with_n("e0", 40.0);
    near(v("A-10", &nc, "e2"), 18.66e-3, 5e-3, "e_2");
    near(v("A-10", &nc, "m_ed"), 103.0e3, 5e-3, "M_Ed");
}

#[test]
fn an_entered_value_that_replaces_a_computed_one_never_lowers_the_utilisation() {
    let crack = Case::new("w", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("d", 450.0).with_n("as", 1257.0).with_n("c", 40.0).with_n("phi", 20.0).with_n("m_qp", 150.0e6).with_s("exposure", "XC3");
    let column = Case::new("sl", EN).with_n("fck", 30.0).with_n("b", 400.0).with_n("h", 400.0).with_n("n_ed", 1500.0e3).with_n("k1", 1.0).with_n("k2", 1.0).with_n("l", 6000.0).with_n("as", 1963.5);
    let shear = Case::new("v", DE).with_n("fck", 30.0).with_n("bw", 300.0).with_n("d", 450.0).with_n("asl", 1257.0).with_n("v_ed", 80.0e3).with_n("n_ed", 1.0e3);
    let punching = Case::new("p", DE).with_n("fck", 30.0).with_n("d", 210.0).with_n("c1", 400.0).with_n("v_ed", 400.0e3).with_n("rho_ly", 0.01).with_n("rho_lz", 0.01).with_s("position", "edge").with_n("beta_computed", 1.0).with_n("m_ed", 20.0e6);
    let anchor = Case::new("a", DE).with_n("fck", 30.0).with_n("hef", 100.0).with_n("n_ed", 25.0e3).with_s("type", "cast_in");
    let restraint = Case::new("r", DE).with_n("rax", 0.5).with_n("sr_max", 250.0).with_n("eps_ca", 5.0e-5).with_n("delta_t", 20.0).with_n("wk_lim", 0.2);
    for (id, case, field, better) in [("SL-06", &crack, "sigma_s", 50.0), ("SL-06", &crack, "wk_lim", 1.0), ("A-09", &column, "l0", 500.0), ("V-02", &shear, "sigma_cp", 5.0), ("P-03", &punching, "u1_reduced", 1.0e5), ("FA-03", &anchor, "hef_eff", 300.0), ("LQ-02", &restraint, "eps_free", 1.0e-6)] {
        near(u(id, &case.clone().with_n(field, better), "util"), u(id, case, "util"), 1e-9, &format!("{id} with the better {field}"));
    }
    let bond = Case::new("b", DE).with_n("fck", 30.0).with_n("phi", 20.0).with_n("cd", 45.0);
    near(v("B-02", &bond.clone().with_n("fbd", 20.0), "lb_rqd"), v("B-02", &bond, "lb_rqd"), 1e-9, "B-02 with the better fbd");
    for (id, case, field, worse) in [("SL-06", &crack, "sigma_s", 400.0), ("A-09", &column, "l0", 9000.0), ("LQ-02", &restraint, "eps_free", 1.0e-3)] {
        assert!(u(id, &case.clone().with_n(field, worse), "util") > u(id, case, "util"), "{id} with the worse {field}");
    }
}

/// 🔥️ The fire rows of a compressed column and of a wall name what they assume in their favour and stay open while they are satisfied; a failure stays a failure, and a column without compression assumes nothing.
#[test]
fn the_fire_rows_of_columns_and_walls_name_their_favourable_assumptions() {
    use semio_s_plugin_norm_compliance::CheckResult;
    let path = vectors_path().ancestors().nth(4).expect("family").join("🧪️tests/🧫️fixtures/🚦️check-outcome/rc-building-showcase-pass/🔣️.json");
    let document: semio_s_artifact_norm_en1992_model::En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("document")).expect("snapshot");
    let member = |id: &str| document.members.iter().find(|m| m.id == id).expect("member").clone();
    let rows = |member: &semio_s_artifact_norm_en1992_model::RcMember| -> Vec<CheckResult> { evaluate_member_unsolved(&document, member).into_iter().filter(|row| ["a", "bmin", "nm", "zone"].iter().any(|key| row.id == format!("en1992.1-2.{key}.{}", member.id))).collect() };
    let advised = |row: &CheckResult| row.remedies.iter().any(|remedy| !remedy.applicable && remedy.target.path.ends_with("].fire"));
    let named = |row: &CheckResult, en: &str, de: &str| row.explanation.en.contains(en) && row.explanation.de.contains(de);
    let (column, wall) = (member("column-C1"), member("wall-SW1"));
    let mut shorter = column.clone();
    shorter.fire.as_mut().expect("fire").axis_distance = 0.02;
    shorter.actions.iter_mut().for_each(|action| action.m_k *= 100.0);
    for (member, fails) in [(&column, false), (&shorter, true), (&wall, false)] {
        let found = rows(member);
        assert_eq!(found.len(), 4, "{}", member.id);
        for row in &found {
            let table = row.id.contains(".a.") || row.id.contains(".bmin.");
            if member.id == column.id && table {
                assert!(named(row, "read at μ_fi = 0.5", "bei μ_fi = 0,5 gelesen") && named(row, "(mu_fi)", "(mu_fi)"), "{}: {}", row.id, row.explanation.de);
            }
            if member.id == column.id || !table {
                assert!(named(row, "(l0_fi) is not entered", "(l0_fi) ist nicht angegeben"), "{}: {}", row.id, row.explanation.de);
            }
            assert_eq!(named(row, "on one side of the wall only", "nur auf einer Seite der Wand"), member.id == wall.id, "{}", row.id);
            assert_eq!(english_in(&row.explanation.de), None, "{}", row.explanation.de);
            assert!(matches!(row.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis) && advised(row) == (row.status != CheckStatus::Fail), "{}: {:?}", row.id, row.status);
            assert_eq!(row.status == CheckStatus::Fail, fails && !row.id.contains(".bmin."), "{}: {}", row.id, row.utilization);
        }
    }
    let mut unloaded = column.clone();
    unloaded.actions.iter_mut().for_each(|action| action.n_k = 0.0);
    assert!(rows(&unloaded).iter().all(|row| !row.explanation.en.contains("l0_fi") && !advised(row)), "no compression, no buckling");
}

/// 🔥️ A column case of the fire tables asks for its load level and its effective length in fire, and beyond the range of the table only a failure is decided; the other member kinds need neither.
#[test]
fn the_fire_table_of_a_column_asks_for_load_level_and_length() {
    let column = Case::new("f", DE).with_s("kind", "column").with_s("sub", "one_way").with_n("fck", 30.0).with_n("r_class", 90.0).with_n("dim", 400.0).with_n("a", 60.0).with_n("mu_fi", 0.5).with_n("l0_fi", 3000.0);
    let open = |case: &Case| evaluate_case("R-01", case).into_iter().find(|row| row.id.contains(".input."));
    let without = |key: &str| {
        let mut case = column.clone();
        case.num.remove(key);
        case
    };
    assert!(open(&column).is_none());
    for key in ["mu_fi", "l0_fi"] {
        for id in ["R-01", "D-06"] {
            let rows = evaluate_case(id, &without(key));
            assert!(rows.len() == 1 && rows[0].status == CheckStatus::UnverifiedBasis && rows[0].remedies.iter().any(|remedy| remedy.target.path.contains(&format!("[id={key}]"))), "{id} names {key}");
        }
        let thin = evaluate_case("R-01", &without(key).with_n("dim", 150.0));
        assert!(thin.iter().any(|row| row.status == CheckStatus::Fail && row.explanation.en.contains("own assumption")), "a failure without {key} stays a failure");
    }
    for (key, value, en, de) in [("l0_fi", 3500.0, "larger than the 3 m", "größer als die 3 m"), ("mu_fi", 0.8, "higher than the 0.7", "höher als die 0,7")] {
        let row = open(&column.clone().with_n(key, value)).unwrap_or_else(|| panic!("{key} beyond the table"));
        assert!(row.status == CheckStatus::UnverifiedBasis && row.explanation.en.contains(en) && row.explanation.de.contains(de), "{}", row.explanation.de);
        assert!(row.remedies.iter().any(|remedy| remedy.action.en.contains("R-05") && remedy.action.de.contains("R-05")));
        let thin = evaluate_case("R-01", &column.clone().with_n(key, value).with_n("dim", 150.0));
        assert!(thin.iter().any(|row| row.status == CheckStatus::Fail && row.explanation.en.contains("beyond the range of the table") && row.explanation.de.contains("außerhalb des Bereichs der Tabelle")));
    }
    let wall = Case { num: without("l0_fi").num, ..column.clone() }.with_s("kind", "wall");
    let sides = open(&wall).expect("the heated sides of a wall");
    assert!(sides.explanation.en.contains("fire on one side") && sides.explanation.de.contains("Brand auf einer Seite") && !sides.explanation.en.contains("l0_fi"), "a wall case reads neither: {}", sides.explanation.de);
}

/// 🧭️ Eq. 5.39 with the moments of both planes and the imperfection in the less favourable one, against hand values, and no such check where 5.8.9(3) lets both planes be verified separately.
#[test]
fn bending_about_both_axes_follows_the_hand_values_of_5_8_9() {
    let y = ColumnMoments { across: false, accidental: false, n_ed: 1.0e6, m_first: 30.0e3, m_second: 10.0e3, m_imperfection: 5.0e3, m_total: 45.0e3, m_rd: 100.0e3, lambda: 40.0, lambda_limit: 20.0, phi_ef: 0.0, n_ratio: 0.4, omega: 1.0 / 3.0, radius: 0.12 };
    let z = ColumnMoments { across: true, m_first: 20.0e3, m_second: 20.0e3, m_rd: 80.0e3, lambda: 60.0, radius: 0.08, ..y };
    let both = biaxial_moments(&y, &z, 30.0e3).expect("both directions count");
    near(both.exponent, 1.0 + 0.5 / 3.0, 1e-12, "exponent at N_Ed/N_Rd = 0.3");
    assert_eq!((both.m_y, both.m_z), (40.0e3, 25.0e3), "the imperfection lies across the plane of the actions");
    near(both.utilization, 0.6007792, 1e-6, "Eq. 5.39");
    let stocky = ColumnMoments { m_second: 0.0, m_imperfection: 0.5e3, ..z };
    assert!(biaxial_moments(&y, &stocky, 30.0e3).is_none(), "one relative eccentricity is small");
    assert!(biaxial_moments(&y, &ColumnMoments { lambda: 90.0, ..stocky }, 30.0e3).is_some(), "the slendernesses differ by more than 2");
}

/// 🗜️ Every compressed member has its slenderness row, whatever its kind: without a buckling length a beam stays open and names the field, with one it is verified in both planes and about both axes; both rows name the one length.
#[test]
fn every_compressed_member_is_verified_about_both_axes() {
    let path = vectors_path().ancestors().nth(4).expect("family").join("🧪️tests/🧫️fixtures/🚦️check-outcome/rc-building-showcase-pass/🔣️.json");
    let document: semio_s_artifact_norm_en1992_model::En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("document")).expect("snapshot");
    let member = |id: &str| {
        let mut member = document.members.iter().find(|m| m.id == id).expect("member").clone();
        member.fire = None;
        member
    };
    let row = |member: &semio_s_artifact_norm_en1992_model::RcMember, check: &str| evaluate_member_unsolved(&document, member).into_iter().find(|row| row.id == format!("en1992.5.8.{check}.{}", member.id));
    let mut beam = member("beam-B1");
    assert!(row(&beam, "slender").is_none() && row(&beam, "biaxial").is_none(), "no compression, no slenderness");
    beam.actions[0].source = semio_s_artifact_norm_en1992_model::ActionSource::External;
    beam.actions[0].n_k = -400.0e3;
    let open = row(&beam, "slender").expect("open row");
    assert!(open.status == CheckStatus::UnverifiedBasis && open.explanation.en.contains("bucklingLength") && open.explanation.de.contains("bucklingLength") && !open.remedies.is_empty(), "{}", open.explanation.de);
    beam.buckling_length = 6.0;
    let verified = row(&beam, "slender").expect("verified row");
    assert!(verified.utilization > 0.0 && verified.explanation.en.contains("holds for both axes") && verified.explanation.de.contains("gilt für beide Achsen"), "{}", verified.explanation.de);
    let mut narrow = member("column-C1");
    (narrow.width, narrow.buckling_length) = (0.25, 5.0);
    let both = row(&narrow, "biaxial").expect("biaxial row");
    assert!(both.utilization > 0.0 && matches!(both.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis), "{:?}", both.status);
    assert_eq!(english_in(&both.explanation.de), None, "{}", both.explanation.de);
}

/// 🧭️ A column case over the depth h asks for the effective length over the width b: it stays open without it and where the column is slender there, unless it fails already; in fire both directions are calculated.
#[test]
fn a_column_case_asks_for_its_length_in_the_other_direction() {
    let column = Case::new("column", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("n_ed", 5.0e5).with_n("l0", 6000.0).with_n("l0_b", 2000.0).with_n("as", 1964.0).with_n("phi_ef", 1.0).with_n("es", 2.0e5);
    let entered = |id: &str| match id {
        "A-10" => column.clone().with_n("is", 210.0).with_n("c", 9.87).with_n("ei", 15.0).with_n("e0", 20.0).with_n("fyk", 500.0),
        "A-11" => column.clone().with_n("is_moment", 8.66e7).with_n("c0", 8.0).with_n("m_0ed", 3.0e7),
        _ => demo_input(id),
    };
    let without = |id: &str, key: &str| {
        let mut case = entered(id);
        case.num.remove(key);
        case
    };
    let open = |id: &str, case: &Case| evaluate_case(id, case).into_iter().find(|row| row.id.contains(".input."));
    for (id, key) in [("A-10", "l0_b"), ("A-11", "l0_b"), ("R-05", "l0_fi_b")] {
        assert!(open(id, &entered(id)).is_none(), "{id} is complete");
        let row = open(id, &without(id, key)).unwrap_or_else(|| panic!("{id} without {key}"));
        assert!(row.status == CheckStatus::UnverifiedBasis && row.remedies.iter().any(|remedy| remedy.target.path.contains(&format!("[id={key}]"))), "{id} names {key}");
    }
    for id in ["A-10", "A-11"] {
        let row = open(id, &entered(id).with_n("l0_b", 6000.0)).expect("slender over the width");
        assert!(row.status == CheckStatus::UnverifiedBasis && row.explanation.en.contains("over the width b as well") && row.explanation.de.contains("über die Breite b schlank"), "{}", row.explanation.de);
    }
    let square = entered("R-05").with_n("b", 400.0).with_n("h", 400.0).with_n("e0", 0.0).with_n("l0_fi", 3000.0).with_n("l0_fi_b", 3000.0);
    near(u("R-05", &square, "util_b"), u("R-05", &square, "util"), 1e-9, "a square column is equal in both directions");
    let narrow = square.with_n("b", 300.0);
    assert!(u("R-05", &narrow, "util_b") > u("R-05", &narrow, "util"), "the narrow direction governs");
}

/// 🌀️ A section whose cover and bars leave no closed ring fails in torsion, as a design case and as a member, and no torsion row is satisfied by a negative demand.
#[test]
fn a_section_without_a_closed_ring_fails_in_torsion() {
    let narrow = Case::new("t", DE).with_n("fck", 30.0).with_n("b", 100.0).with_n("h", 500.0).with_n("t_ed", 2.0e7).with_n("cot_theta", 1.0).with_n("c", 50.0).with_n("phi_l", 20.0);
    assert!(evaluate_outcomes("T-02", &narrow).is_err_and(|refusal| refusal.code == "resistance.torsion-ring"));
    assert!(evaluate_outcomes("T-02", &narrow.clone().with_n("h", 100.0)).is_err_and(|refusal| refusal.code == "resistance.torsion-ring"), "two negative sides enclose no area");
    assert!(evaluate_outcomes("T-02", &narrow.with_n("b", 300.0)).is_ok());
    let document = semio_s_artifact_norm_en1992_model::En1992Snapshot::compliant_office_frame();
    let mut beam = document.members.iter().find(|m| m.id == "beam-B1").expect("beam").clone();
    (beam.fire, beam.width) = (None, 0.06);
    let rows: Vec<_> = evaluate_member_unsolved(&document, &beam).into_iter().filter(|row| row.id.starts_with("en1992.6.3.")).collect();
    assert!(rows.iter().any(|row| row.id == "en1992.6.3.torsion.beam-B1" && row.status == CheckStatus::Fail), "{rows:?}");
    assert!(rows.iter().all(|row| row.utilization >= 0.0), "{rows:?}");
}

#[test]
fn e12_fire_tables_and_interpolation() {
    let c = Case::new("f", DE).with_s("kind", "beam").with_n("r_class", 90.0).with_n("dim", 300.0).with_n("a", 38.0);
    near(v("R-01", &c, "r_achieved"), 60.0, 1e-12, "R achieved");
    assert!(u("R-01", &c, "axis") > 1.0, "a = 38 < 40 fails R90");
    let slab = Case::new("f", DE).with_s("kind", "slab").with_n("r_class", 105.0).with_n("dim", 150.0).with_n("a", 40.0);
    near(out("R-01", &slab, "axis").capacity, 35.0e-3, 1e-9, "interpolated a for R105");
}

#[test]
fn e13_prestress_losses() {
    let c = Case::new("p", DE).with_n("pmax", 1.0e6).with_n("mu", 0.19).with_n("k", 0.005).with_l("x", &[20.0]).with_l("theta", &[0.15]);
    near(v("PR-04", &c, "p_0"), 0.95361e6, 5e-4, "P(x)");
    near(semio_s_artifact_norm_en1992_checks::relaxation_ratio(2, 0.70, 500000.0, 2.5), 0.0390, 5e-3, "Δσ_pr/σ_pi");
}

#[test]
fn e14_fatigue_of_steel() {
    let c = Case::new("f", DE).with_s("kind", "straight").with_n("delta_sigma_equ", 120.0);
    near(u("F-04", &c, "util_equ"), 0.849, 2e-3, "equivalent range");
    let d = Case::new("f", DE).with_s("kind", "straight").with_l("ranges", &[200.0]).with_l("cycles", &[1.0e5]);
    near(v("F-04", &d, "damage"), 0.568, 3e-3, "damage");
}

#[test]
fn e15_anchor_cone() {
    let c = Case::new("a", DE).with_n("fck", 30.0).with_n("hef", 100.0).with_n("n_ed", 25.0e3).with_s("type", "cast_in");
    near(v("FA-03", &c, "n_rk_c"), 48.75e3, 1e-3, "N_Rk,c");
    near(u("FA-03", &c, "util"), 0.77, 1e-2, "util");
    let e = c.with_n("x_min", -100.0);
    near(v("FA-03", &e, "n_rk_c"), 36.56e3, 2e-3, "edge N_Rk,c");
    near(u("FA-03", &e, "util"), 1.026, 5e-3, "edge util");
}

#[test]
fn e16_partially_loaded_area() {
    let c = Case::new("pa", DE).with_n("fck", 30.0).with_n("ac0", 40000.0).with_n("ac1", 360000.0).with_n("f_ed", 1800.0e3);
    near(v("PA-01", &c, "f_rdu"), 2040.0e3, 1e-9, "F_Rdu");
    near(v("PA-01", &c.clone().with_n("ac1", 640000.0), "f_rdu"), 2040.0e3, 1e-9, "capped F_Rdu");
    near(u("PA-01", &c, "util"), 0.882, 2e-3, "util");
}

#[test]
fn e17_interface_shear() {
    let c = Case::new("i", DE).with_n("fck", 30.0).with_n("bi", 300.0).with_n("z", 405.0).with_n("v_ed", 100.0e3).with_n("rho", 0.002);
    near(v("V-05", &c, "v_rdi") / 1e6, 1.062, 3e-3, "v_Rdi");
    near(u("V-05", &c, "util"), 0.775, 5e-3, "util");
}

#[test]
fn e18_support_reduction() {
    let near_support = Case::new("s", DE).with_n("av", 300.0).with_n("d", 250.0).with_n("v_ed", 100.0e3);
    near(v("V-01", &near_support, "beta"), 0.6, 1e-12, "β");
    assert_eq!(v("V-01", &near_support.with_n("av", 600.0), "beta"), 1.0);
}

#[test]
fn defects_are_fixed() {
    let (e2, ..) = nominal_curvature(30.0, 17.0, 434.78, 200000.0, 400.0, 400.0, 1963.5, 150.0, 1500.0e3, 4000.0, 0.0, std::f64::consts::PI.powi(2));
    near(e2, 18.66, 5e-3, "nominal curvature e_2 (was ~0.45² too small)");
    let ld = ld_limit(EN, 30.0, 0.0033, 0.0, 1.0);
    near(ld, 34.03, 2e-3, "l/d uses √f_ck");
    assert!((semio_s_artifact_norm_en1992_model::ReinforcementGrade::b500c("c").f_yk - 500.0e6).abs() < 1.0, "B500C f_yk");
    near(part_4::cone_resistance_n(AnnexChoice::De, 30.0e6, 0.1, true, 10.0, false), 32.5e3, 1e-3, "EN 1992-4 cone k1 = 8.9");
    near(part_4::steel_resistance_n(100.0e-6, 800.0e6, 640.0e6), 100.0e-6 * 800.0e6 / 1.5, 1e-12, "γ_Ms");
    let strands = beam_fire_dim_check();
    assert!(strands);
}

fn beam_fire_dim_check() -> bool {
    let slab = Case::new("f", DE).with_s("kind", "slab").with_n("r_class", 90.0).with_n("dim", 100.0).with_n("a", 30.0);
    u("R-01", &slab, "dim") <= 1.0 && u("R-01", &slab, "axis") <= 1.0
}

#[test]
fn unverified_ndps_never_pass_silently() {
    assert!(["ndp.en1992.punch-vrdmax-factor", "ndp.en1992.m-01.alpha-cc-accidental", "ndp.en1992.cmin-dur-table"].iter().all(|id| !ndp_is_verified(id)));
    let c = Case::new("p", DE).with_n("fck", 30.0).with_n("d", 210.0).with_n("c1", 400.0).with_n("c2", 400.0).with_n("circular", 0.0).with_s("position", "interior").with_n("sigma_cp", 0.0).with_n("v_ed", 300.0e3).with_n("rho_ly", 0.01).with_n("rho_lz", 0.01);
    let results = evaluate_case("P-03", &c);
    assert!(results.iter().all(|r| r.status == CheckStatus::UnverifiedBasis || r.status == CheckStatus::Fail), "unverified NDP basis must never be a compliant verdict");
    assert!(results.iter().any(|r| r.explanation.en.contains("ndp.en1992.p-03")), "registry ids are cited");
    let table = Case::new("m", DE).with_n("fck", 30.0);
    assert!(evaluate_case("M-02", &table).iter().all(|r| r.status == CheckStatus::UnverifiedBasis || r.status == CheckStatus::Fail), "every value read from the registry is unverified until double-keyed");
}

#[test]
fn every_entry_is_registered_with_bilingual_titles() {
    let reg = registry();
    for id in ["M-01", "S-06", "V-08", "T-04", "P-07", "ST-04", "PA-01", "B-09", "DT-14", "SL-09", "F-07", "PR-10", "R-08", "BR-08", "LQ-07", "FA-14", "A-15"] {
        assert!(reg.iter().any(|e| e.id == id), "{id} missing");
    }
    assert!(reg.iter().all(|e| !e.en.is_empty() && !e.de.is_empty() && !e.inputs.is_empty()));
    let mut ids: Vec<&str> = reg.iter().map(|e| e.id).collect();
    ids.sort_unstable();
    let n = ids.len();
    ids.dedup();
    assert_eq!(n, ids.len(), "catalogue ids are unique");
}

fn vectors_path() -> std::path::PathBuf {
    semio_framework_test_fixtures::fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🧫️vectors/catalogue.json")
}

fn oracle_path() -> std::path::PathBuf {
    semio_framework_test_fixtures::fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py")
}

#[test]
fn independent_python_oracle_matches_the_rust_catalogue() {
    let text = std::fs::read_to_string(vectors_path()).expect("vectors");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("vector json");
    let cases = doc["cases"].as_array().expect("cases");
    let out = semio_s_plugin_norm_compliance::python_oracle::run_ok(oracle_path(), &[], Some(text.as_bytes()));
    let py: serde_json::Value = serde_json::from_slice(&out.stdout).expect("oracle json");
    let results = py["results"].as_array().expect("results");
    assert_eq!(results.len(), cases.len());
    let (mut compared, mut apart) = (0, Vec::new());
    for (cv, rv) in cases.iter().zip(results) {
        let id = cv["id"].as_str().unwrap();
        let annex = if cv["annex"] == "En" { EN } else { DE };
        let mut case = Case::new(id, annex);
        for (k, v) in cv["num"].as_object().unwrap() { case = case.with_n(k, v.as_f64().unwrap()); }
        for (k, v) in cv["text"].as_object().unwrap() { case = case.with_s(k, v.as_str().unwrap()); }
        for (k, v) in cv["list"].as_object().unwrap() { case = case.with_l(k, &v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>()); }
        let tol = cv["tol"].as_f64().unwrap();
        let scale = rv["values"].as_object().unwrap().values().map(|x| x.as_f64().unwrap().abs()).fold(1.0, f64::max);
        for (key, pv) in rv["values"].as_object().unwrap() {
            let (name, view) = key.split_once('@').unwrap_or((key.as_str(), ""));
            let o = out_of(id, &case, name);
            let rust = match view {
                "util" => o.utilization(),
                "cap" => o.capacity,
                _ if name.split('_').any(|part| part == "util") => o.utilization(),
                _ => o.value(),
            };
            let py = pv.as_f64().unwrap();
            if !((rust - py).abs() <= tol * py.abs().max(1e-9) + 1e-12 * scale) {
                apart.push(format!("{id}.{key} ({annex:?}): rust {rust} python {py} tol {tol}"));
            }
            compared += 1;
        }
    }
    assert!(apart.is_empty(), "{} of {compared} values differ:\n{}", apart.len(), apart.join("\n"));
    assert!(compared >= 40, "compared only {compared} values");
}

fn out_of(id: &str, case: &Case, key: &str) -> Outcome {
    out(id, case, key)
}

#[test]
fn gherkin_examples_are_executable() {
    let path = semio_framework_test_fixtures::fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/📇️en1992-catalogue/🥒️.feature");
    let text = std::fs::read_to_string(path).expect("feature");
    let mut rows = 0;
    let mut header: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| l.starts_with('|')) {
        let cells: Vec<String> = line.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
        if header.is_empty() { header = cells; continue; }
        let col = |name: &str| cells[header.iter().position(|h| h == name).unwrap()].clone();
        let annex = if col("annex") == "En" { EN } else { DE };
        let mut case = Case::new(&col("entry"), annex);
        for kv in col("inputs").split(';') {
            if let Some((k, v)) = kv.split_once('=') {
                case = case.with_n(k, v.parse().unwrap());
            } else {
                let (k, v) = kv.split_once(':').unwrap();
                case = case.with_s(k, v);
            }
        }
        let key = col("key");
        let (name, view) = key.split_once('@').unwrap_or((key.as_str(), ""));
        let o = out(&col("entry"), &case, name);
        let got = if view == "cap" { o.capacity } else if name.starts_with("util") { o.utilization() } else { o.value() };
        near(got, col("expected").parse().unwrap(), col("tolerance").parse().unwrap(), &format!("{} {}", col("entry"), key));
        rows += 1;
    }
    assert!(rows >= 10, "feature rows {rows}");
}

#[test]
fn review_s1_regressions() {
    let high = Case::new("h", DE).with_n("fck", 60.0).with_n("b", 300.0).with_n("d", 450.0).with_n("m_ed", 250.0e6);
    near(v("S-03", &high, "as1") * 1e6, 1371.8, 3e-3, "S-03 uses λ and η above C50/60");
    let (vrd, cot) = part_1_1::shear_capacity_n(0.30, 0.405, 30.0e6, 500.0e6, 0.00067, 0.0, 200.0e3, DE, false);
    near(cot, 2.194, 2e-3, "member cot θ DE");
    near(vrd, 0.67 * 405.0 * (500.0 / 1.15) * 2.194, 3e-3, "links are not ignored (was 1e6 too small)");
    let (vrd_en, cot_en) = part_1_1::shear_capacity_n(0.30, 0.405, 30.0e6, 500.0e6, 0.00067, 0.0, 200.0e3, EN, false);
    near(cot_en, 2.5, 1e-9, "member cot θ EC");
    near(vrd_en, 295.0e3, 5e-3, "EC V_Rd,s at cot θ 2.5");
    let ec = Case::new("p", EN).with_n("fck", 30.0).with_n("d", 210.0).with_n("c1", 400.0).with_n("v_ed", 700.0e3).with_n("rho_ly", 0.01).with_n("rho_lz", 0.01).with_n("asw", 5000.0);
    let o = out("P-04", &ec, "util_max");
    near(o.capacity / 1e6, 0.4 * 0.528 * 20.0, 1e-9, "EC crushing 0.4 ν f_cd of A1:2014");
    near(o.demand / 1e6, 1.15 * 700.0e3 / (1600.0 * 210.0), 1e-9, "EC crushing at u0");
}

#[test]
fn combinations_follow_en1990() {
    use semio_s_artifact_norm_en1992_model::{En1992Snapshot, LoadCaseActions, SupportCondition};
    let factors = En1992Snapshot::compliant_office_frame().action_factors();
    let mut m = En1992Snapshot::compliant_office_frame().members[0].clone();
    m.udl = 0.0;
    m.use_fem = false;
    m.span = 6.0;
    m.support = SupportCondition::SimplySupported;
    let act = |id: &str, kind: semio_s_artifact_norm_en1992_model::ActionKind, cat: semio_s_artifact_norm_en1992_model::PsiCategory, g: f64, q: f64, mk: f64| LoadCaseActions { id: id.into(), kind, category: cat, source: if kind == semio_s_artifact_norm_en1992_model::ActionKind::Prestress { semio_s_artifact_norm_en1992_model::ActionSource::External } else { semio_s_artifact_norm_en1992_model::ActionSource::Udl }, g_k_line: g, q_k_line: q, point_force: 0.0, m_k: mk, n_k: 0.0, v_k: 0.0, t_k: 0.0, v_k_punch: 0.0 };
    m.actions = vec![act("G", semio_s_artifact_norm_en1992_model::ActionKind::Permanent, semio_s_artifact_norm_en1992_model::PsiCategory::SelfWeight, 10.0e3, 0.0, 0.0), act("P", semio_s_artifact_norm_en1992_model::ActionKind::Prestress, semio_s_artifact_norm_en1992_model::PsiCategory::SelfWeight, 0.0, 0.0, -20.0e3)];
    let effects = combine_member_actions(&m, &factors);
    let find = |id: &str| effects.iter().find(|e| e.combination_id == id).unwrap_or_else(|| panic!("{id}")).m_ed;
    near(find("ULS-6.10-G"), 1.35 * 45.0e3 - 20.0e3, 1e-9, "γ_G G + γ_P P with γ_P = 1");
    near(find("ULS-6.10-G-fav"), 45.0e3 - 20.0e3, 1e-9, "favourable γ_G,inf = 1");
    m.udl = 5.0e3;
    m.actions = vec![act("G1", semio_s_artifact_norm_en1992_model::ActionKind::Permanent, semio_s_artifact_norm_en1992_model::PsiCategory::SelfWeight, 10.0e3, 0.0, 0.0), act("G2", semio_s_artifact_norm_en1992_model::ActionKind::Permanent, semio_s_artifact_norm_en1992_model::PsiCategory::SelfWeight, 4.0e3, 0.0, 0.0)];
    near(combine_member_actions(&m, &factors).iter().find(|e| e.combination_id == "SLS-char").unwrap().m_ed, 19.0e3 * 36.0 / 8.0, 1e-9, "member udl counted once");
    assert_eq!(psi_factors(&factors, semio_s_artifact_norm_en1992_model::PsiCategory::Storage), (1.0, 0.9, 0.8));
    assert_eq!(psi_factors(&factors, semio_s_artifact_norm_en1992_model::PsiCategory::SnowHigh), (0.7, 0.5, 0.2));
}

fn external_action(id: &str, kind: semio_s_artifact_norm_en1992_model::ActionKind, m_k: f64, n_k: f64) -> semio_s_artifact_norm_en1992_model::LoadCaseActions {
    semio_s_artifact_norm_en1992_model::LoadCaseActions { id: id.into(), kind, category: semio_s_artifact_norm_en1992_model::PsiCategory::Office, source: semio_s_artifact_norm_en1992_model::ActionSource::External, g_k_line: 0.0, q_k_line: 0.0, point_force: 0.0, m_k, n_k, v_k: 0.0, t_k: 0.0, v_k_punch: 0.0 }
}

#[test]
fn a_relieving_variable_action_is_left_out_and_each_combination_cites_only_its_factors() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, En1992Snapshot};
    let document = En1992Snapshot::compliant_office_frame();
    let mut m = document.members[0].clone();
    m.udl = 0.0;
    m.actions = vec![external_action("G", ActionKind::Permanent, 300.0e3, 0.0), external_action("Q", ActionKind::Imposed, -120.0e3, 0.0)];
    let effects = combine_member_actions(&m, &document.action_factors());
    let governing = governing(&effects, "uls").expect("ultimate combination");
    near(governing.m_ed, 1.35 * 300.0e3, 1e-9, "the relieving variable action does not act");
    let reads = |id: &str| {
        let mut ids = effects.iter().find(|e| e.combination_id == id).unwrap_or_else(|| panic!("{id}")).reads.clone();
        ids.sort_unstable();
        ids
    };
    assert_eq!(reads("ULS-6.10-G"), ["ndp.en1990.gG_sup.str.A1", "ndp.en1990.kfi.2"]);
    assert_eq!(reads("ULS-6.10-G-fav"), ["ndp.en1990.gG_inf.str.A1"]);
    assert_eq!(reads("ULS-6.10-fav-Q"), ["ndp.en1990.gG_inf.str.A1", "ndp.en1990.gQ.str.A1", "ndp.en1990.kfi.2"]);
    assert!(reads("SLS-char-Q").is_empty());
}

#[test]
fn five_variable_actions_reach_both_extreme_moments() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, En1992Snapshot, PsiCategory as Category};
    let document = En1992Snapshot::compliant_office_frame();
    let mut m = document.members[0].clone();
    m.udl = 0.0;
    m.actions = [10.0e3, -20.0e3, 30.0e3, -40.0e3, 50.0e3].iter().zip([Category::Office, Category::Residential, Category::Congregation, Category::Shopping, Category::SnowHigh]).enumerate().map(|(i, (m_k, category))| semio_s_artifact_norm_en1992_model::LoadCaseActions { category, ..external_action(&format!("Q{i}"), ActionKind::Imposed, *m_k, 0.0) }).collect();
    let effects = combine_member_actions(&m, &document.action_factors());
    let moments = || effects.iter().filter(|e| e.situation == "uls").map(|e| e.m_ed);
    near(moments().fold(f64::MIN, f64::max), 1.5 * 50.0e3 + 1.5 * 0.7 * 40.0e3, 1e-9, "largest moment");
    near(moments().fold(f64::MAX, f64::min), -1.5 * 40.0e3 - 1.5 * 0.7 * 20.0e3, 1e-9, "smallest moment");
}

#[test]
fn an_anchor_holds_its_accidental_action_and_cites_the_factors_of_the_governing_combination() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, En1992Snapshot};
    let document = En1992Snapshot::compliant_office_frame();
    let mut anchor = document.anchors[0].clone();
    let cone = |anchor: &semio_s_artifact_norm_en1992_model::Anchor| evaluate_anchor_unsolved(&document, anchor).into_iter().find(|c| c.id.starts_with("en1992-4.cone.")).expect("cone check");
    anchor.actions = vec![external_action("G", ActionKind::Permanent, 0.0, 5.0e3), external_action("Q", ActionKind::Imposed, 0.0, 10.0e3)];
    let ultimate = cone(&anchor);
    near(ultimate.computed.value, 1.35 * 5.0e3 + 1.5 * 10.0e3, 1e-9, "ultimate tension");
    assert!(ultimate.ndps().iter().any(|id| id == "ndp.en1990.gQ.str.A1") && !ultimate.ndps().iter().any(|id| id.starts_with("ndp.en1990.psi.")));
    anchor.actions = vec![external_action("G", ActionKind::Permanent, 0.0, 5.0e3), external_action("A", ActionKind::Accidental, 0.0, 30.0e3)];
    let accidental = cone(&anchor);
    near(accidental.computed.value, 5.0e3 + 30.0e3, 1e-9, "accidental tension");
    assert!(!accidental.ndps().iter().any(|id| id.starts_with("ndp.en1990.")));
}

#[test]
fn a_characteristic_wheel_load_is_factored_before_it_meets_the_punching_resistance() {
    let slab = |case: Case| case.with_n("fck", 35.0).with_n("d", 250.0).with_n("h", 300.0).with_n("rho_ly", 0.01).with_n("rho_lz", 0.01);
    let wheel = slab(Case::new("wheel", DE)).with_n("q_wheel", 300.0e3).with_n("wheel_print", 400.0);
    let u1 = 4.0 * 700.0 + 4.0 * std::f64::consts::PI * 250.0;
    near(out("BR-07", &wheel, "util").demand / 1e6, ndp(DE, "ndp.en1992.beta-interior") * 1.35 * 300.0e3 / (u1 * 250.0), 1e-9, "v_Ed = β 1.35 Q_k on the print spread by the slab depth");
}

#[test]
fn every_source_takes_its_own_permanent_factor_and_leads_as_one_variable_action() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, En1992Snapshot};
    let document = En1992Snapshot::compliant_office_frame();
    let extremes = |actions: Vec<semio_s_artifact_norm_en1992_model::LoadCaseActions>| {
        let mut m = document.members[0].clone();
        (m.udl, m.actions) = (0.0, actions);
        let effects = combine_member_actions(&m, &document.action_factors());
        let moments = || effects.iter().filter(|e| e.situation == "uls").map(|e| e.m_ed);
        (moments().fold(f64::MIN, f64::max), moments().fold(f64::MAX, f64::min))
    };
    let (max, min) = extremes(vec![external_action("floor", ActionKind::Permanent, 45.0e3, 0.0), external_action("facade", ActionKind::Permanent, -15.0e3, 0.0), external_action("Q", ActionKind::Imposed, 27.0e3, 0.0)]);
    near(max, 1.35 * 45.0e3 - 15.0e3 + 1.5 * 27.0e3, 1e-9, "the relieving facade takes γ_G,inf");
    near(min, 45.0e3 - 1.35 * 15.0e3, 1e-9, "the relieving floor takes γ_G,inf");
    near(extremes(vec![external_action("Q1", ActionKind::Imposed, 20.0e3, 0.0), external_action("Q2", ActionKind::Imposed, 10.0e3, 0.0)]).0, 1.5 * 30.0e3, 1e-9, "two rows of one imposed category lead together");
}

#[test]
fn fire_ignores_a_relieving_variable_action_and_bends_the_reduced_section_both_ways() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, BarPosition, En1992Snapshot};
    let document = En1992Snapshot::compliant_office_frame();
    let ratios = |actions: Vec<semio_s_artifact_norm_en1992_model::LoadCaseActions>| -> Vec<f64> {
        let mut m = document.members.iter().find(|m| m.fire.is_some() && m.kind == semio_s_artifact_norm_en1992_model::MemberKind::Beam).expect("a beam with a fire rating").clone();
        (m.udl, m.actions) = (0.0, actions);
        m.longitudinal.retain(|layer| layer.position == BarPosition::Bottom);
        let results = evaluate_member(&document, &m);
        ["en1992.1-2.nm.", "en1992.1-2.zone."].iter().map(|id| results.iter().find(|r| r.id.starts_with(id)).expect("fire check").utilization).collect()
    };
    let g = |m_k: f64| external_action("G", ActionKind::Permanent, m_k, 0.0);
    let alone = ratios(vec![g(60.0e3)]);
    assert_eq!(alone, ratios(vec![g(60.0e3), external_action("Q", ActionKind::Imposed, -40.0e3, 0.0)]));
    let added = ratios(vec![g(60.0e3), external_action("Q", ActionKind::Imposed, 40.0e3, 0.0)]);
    let hogging = ratios(vec![g(-60.0e3)]);
    for k in 0..alone.len() {
        assert!(added[k] > alone[k] && hogging[k] > 10.0 * alone[k], "{alone:?} {added:?} {hogging:?}");
    }
}

/// 🔢 Numbers of the shared vectors that EN 1992 forms: two extremes per effect, one value per interaction and one utilisation per effect with a resistance.
const COMBINATION_VALUES: usize = 64;

/// 🧮️ The shared EN 1990 combination vectors (`📇️registry/🧮️combination-vectors`) through the combination of this norm. Equilibrium and the seismic situation have no check in EN 1992, Eq. 6.10a and 6.10b are not used here; permanent parts of one source are one row.
#[test]
fn the_shared_combination_vectors_hold_for_members_and_anchors() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, En1992Snapshot, LoadCaseActions, PsiCategory};
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json")).expect("combination vectors");
    let number = |v: &serde_json::Value| v.as_f64().expect("number");
    let factors = En1992Snapshot::compliant_office_frame().action_factors();
    let given = &vectors["factors"]["fundamental"];
    assert_eq!((factors.gamma_g_sup(), factors.gamma_g_inf(), factors.gamma_q_building()), (number(&given["permanentSup"]), number(&given["permanentInf"]), number(&given["variable"])));
    let mut compared = 0;
    for case in vectors["cases"].as_array().expect("cases") {
        let (loads, effects) = (case["loads"].as_array().expect("loads"), case["effects"].as_array().expect("effects"));
        let row = |load: &serde_json::Value| -> LoadCaseActions {
            let (kind, category) = match (load["class"].as_str(), load["source"].as_str()) {
                (Some("permanent"), _) => (ActionKind::Permanent, PsiCategory::SelfWeight),
                (Some("accidental"), _) => (ActionKind::Accidental, PsiCategory::Accidental),
                (_, Some("snow")) => (ActionKind::Snow, PsiCategory::Snow),
                (_, Some("wind")) => (ActionKind::Wind, PsiCategory::Wind),
                (_, Some("machine")) => (ActionKind::Imposed, PsiCategory::Storage),
                _ => (ActionKind::Imposed, PsiCategory::Office),
            };
            LoadCaseActions { category, ..external_action(load[if kind == ActionKind::Permanent { "source" } else { "id" }].as_str().expect("id"), kind, 0.0, 0.0) }
        };
        let mut rows: Vec<LoadCaseActions> = Vec::new();
        for action in loads.iter().filter(|l| l["class"] != "seismic").map(row) {
            if !rows.iter().any(|r| r.id == action.id) {
                rows.push(action);
            }
        }
        let share = |a: &LoadCaseActions| std::array::from_fn(|k| effects.get(k).map_or(0.0, |e| loads.iter().filter(|l| l["id"] == a.id.as_str() || (a.kind == ActionKind::Permanent && l["source"] == a.id.as_str())).map(|l| number(&e["characteristic"][l["id"].as_str().expect("id")])).sum()));
        let psi = |a: &LoadCaseActions| {
            let of = &loads.iter().find(|l| l["id"] == a.id.as_str()).expect("load")["psi"];
            (number(&of[0]), number(&of[1]), number(&of[2]))
        };
        let combined = combine_with(&CharacteristicActions::of(&rows, share), &factors, &psi);
        for expected in case["situations"].as_array().expect("situations") {
            let situation = match expected["situation"].as_str().expect("situation") {
                "fundamental" => "uls",
                "accidental" => "accidental",
                "characteristic" => "sls_char",
                "frequent" => "sls_freq",
                "quasiPermanent" => "sls_qp",
                _ => continue,
            };
            let values: Vec<[f64; 5]> = combined.iter().filter(|e| e.situation == situation).map(|e| [e.m_ed, e.n_ed, e.v_ed, e.t_ed, e.v_ed_punch]).collect();
            let label = format!("{} {situation}", case["id"]);
            for (k, effect) in effects.iter().enumerate() {
                let hand = &expected["effects"][effect["id"].as_str().expect("id")];
                near(values.iter().map(|e| e[k]).fold(f64::MIN, f64::max), number(&hand["max"]["value"]), 1e-9, &format!("{label} {} max", effect["id"]));
                near(values.iter().map(|e| e[k]).fold(f64::MAX, f64::min), number(&hand["min"]["value"]), 1e-9, &format!("{label} {} min", effect["id"]));
                compared += 2;
            }
            for interaction in case["interactions"].as_array().expect("interactions") {
                let sum = |e: &[f64; 5]| effects.iter().enumerate().map(|(k, effect)| interaction["weights"].get(effect["id"].as_str().expect("id")).map_or(0.0, |w| number(w) * e[k])).sum::<f64>();
                near(values.iter().map(sum).fold(f64::MIN, f64::max), number(&expected["interactions"][interaction["id"].as_str().expect("id")]["value"]), 1e-9, &label);
                compared += 1;
            }
            for (id, utilisation) in expected["utilisations"].as_object().expect("utilisations") {
                let k = effects.iter().position(|effect| effect["id"] == id.as_str()).expect("effect");
                let resistance = |side: &str| number(&expected["resistances"][id][side]);
                let ratio = |v: f64| if v > 0.0 { v / resistance("positive") } else { -v / resistance("negative") };
                near(values.iter().map(|e| ratio(e[k])).fold(0.0, f64::max), number(utilisation), 1e-9, &format!("{label} {id} utilisation"));
                compared += 1;
            }
        }
    }
    assert_eq!(compared, COMBINATION_VALUES);
}

fn third_party_cases() -> serde_json::Value {
    let path = semio_framework_test_fixtures::fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔮️oracle-cases/third-party.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("third-party cases")).expect("json")
}

#[test]
fn blessed_third_party_cases_are_reproduced_by_the_evaluator() {
    let doc = third_party_cases();
    let mut adapted = 0;
    let mut skipped: Vec<String> = Vec::new();
    for case in doc["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let inp = |k: &str| case["inputs"][k].as_f64();
        let exp = |k: &str| case["expected"][k]["value"].as_f64().unwrap_or_else(|| panic!("{id}: expected {k}"));
        let annex = if case["citation"]["annex"].as_str() == Some("en") || inp("C_Rdc") == Some(0.12) { EN } else { DE };
        let mpa = |k: &str| inp(k).map(|v| v / 1e6);
        if id.contains(".laws-") {
            let c = Case::new("t", DE).with_n("fck", mpa("fck").unwrap());
            for (key, ours, tol) in [("fcm", "fcm", 1e-9), ("fctm", "fctm", 2e-2), ("fctk_5", "fctk05", 2e-2), ("fctk_95", "fctk95", 2e-2), ("Ecm", "ecm", 1e-2)] {
                near(v("M-02", &c, ours), exp(key), tol, &format!("{id} {key}"));
            }
            for (key, ours, scale) in [("eps_c1", "eps_c1", 1e-3), ("eps_c2", "eps_c2", 1e-3), ("eps_cu2", "eps_cu2", 1e-3), ("n", "n", 1.0)] {
                near(v("M-02", &c, ours) * scale, exp(key), 5e-3, &format!("{id} {key}"));
            }
            near(v("M-01", &c, "fcd") / 1e6, exp("fcd") / 1e6, 1e-9, &format!("{id} fcd"));
            adapted += 1;
        } else if id.contains(".fcd-") {
            let c = Case::new("t", DE).with_n("fck", mpa("f_ck").unwrap());
            near(v("M-01", &c, "fcd"), exp("f_cd"), 1e-9, id);
            adapted += 1;
        } else if id.contains(".flexure-") || id.contains(".nm-interaction-") {
            let (b, h, d, a) = (inp("b").unwrap() * 1e3, inp("h").unwrap() * 1e3, inp("d").unwrap() * 1e3, inp("As").unwrap() * 1e6);
            let k = inp("k_hardening").unwrap_or(1.0);
            let base = Case::new("t", DE).with_n("fck", mpa("fck").unwrap()).with_n("b", b).with_n("h", h).with_n("fyk", mpa("fyk").unwrap()).with_n("k", k).with_n("eps_uk", inp("eps_uk").map(|e| e * 1e3).unwrap_or(50.0)).with_l("bar_y", &[0.0]).with_l("bar_z", &[h / 2.0 - d]).with_l("bar_a", &[a]);
            if let Some(list) = case["inputs"]["N_Ed"].as_array() {
                for (i, n) in list.iter().enumerate() {
                    near(v("S-04", &base.clone().with_n("n_ed", n.as_f64().unwrap()), "m_rd"), exp(&format!("M_Rd_{i}")), 5e-3, &format!("{id} M_Rd_{i}"));
                }
            } else {
                let c = base.with_n("n_ed", 0.0);
                near(v("S-04", &c, "m_rd"), exp("M_Rd"), 5e-3, &format!("{id} M_Rd"));
                if case["expected"]["x"].is_object() { near(v("S-04", &c, "x"), exp("x"), 5e-3, &format!("{id} x")); }
            }
            adapted += 1;
        } else if id.contains(".cracked-") {
            let c = Case::new("t", DE).with_n("fck", mpa("fck").unwrap()).with_n("b", inp("b").unwrap() * 1e3).with_n("h", inp("h").unwrap() * 1e3).with_n("d", inp("d").unwrap() * 1e3).with_n("as", inp("As").unwrap() * 1e6).with_n("m_ed", inp("M_Ed").unwrap() * 1e3);
            near(v("SL-03", &c, "x"), exp("x_cr"), 1e-2, &format!("{id} x"));
            near(v("SL-03", &c, "i_ii") * 1e-12, exp("I_cr"), 1.5e-2, &format!("{id} I_cr"));
            near(v("SL-03", &c, "sigma_c"), exp("sigma_c"), 1e-2, &format!("{id} sigma_c"));
            near(v("SL-03", &c, "sigma_s"), exp("sigma_s"), 1e-2, &format!("{id} sigma_s"));
            adapted += 1;
        } else if id.contains(".vrdc-") {
            let c = Case::new("t", annex).with_n("fck", mpa("f_ck").unwrap()).with_n("bw", inp("b_w").unwrap() * 1e3).with_n("d", inp("d").unwrap() * 1e3).with_n("asl", inp("A_sl").unwrap() * 1e6).with_n("sigma_cp", mpa("sigma_cp").unwrap());
            near(v("V-02", &c, "v_rd_c_uncapped"), exp("V_Rd_c"), 1e-4, id);
            adapted += 1;
        } else if id.contains(".links-") {
            let c = Case::new("t", annex).with_n("fck", mpa("f_ck").unwrap()).with_n("bw", inp("b").unwrap() * 1e3).with_n("z", inp("z").unwrap() * 1e3).with_n("v_ed", 100.0e3).with_n("cot_theta", inp("cot_theta").unwrap()).with_n("asw_s", inp("Asw").unwrap() * 1e6 / (inp("s").unwrap() * 1e3));
            near(v("V-03", &c, "v_rd_max"), exp("V_Rd_max"), 1e-4, &format!("{id} V_Rd,max"));
            near(out("V-03", &c, "util_s").capacity, exp("V_Rd_s"), 1e-4, &format!("{id} V_Rd,s"));
            adapted += 1;
        } else if id.contains(".span-depth") {
            let k = inp("capital_k").unwrap();
            near(ld_limit(EN, mpa("f_ck").unwrap(), inp("rho").unwrap(), inp("rho_prime").unwrap(), k), exp("l_over_d"), 2e-3, id);
            adapted += 1;
        } else if id.contains(".anchorage-rqd") {
            near(detailing::l_b_rqd(inp("diameter").unwrap() * 1e3, mpa("sigma_sd").unwrap(), mpa("f_bd").unwrap()) / 1e3, exp("l_b_rqd"), 1e-9, id);
            adapted += 1;
        } else if id.contains(".lambda-lim") {
            let omega = (inp("b").unwrap().powi(2) - 1.0) / 2.0;
            let n = inp("n_ed").unwrap() / (inp("a_c").unwrap() * inp("f_cd").unwrap());
            near(part_1_1::lambda_limit(n, omega, EN), exp("lambda_lim"), 1e-6, id);
            adapted += 1;
        } else if id.contains(".6n.nu") {
            near(shear_torsion::nu1(EN, mpa("f_ck").unwrap()), exp("nu"), 1e-9, id);
            adapted += 1;
        } else {
            skipped.push(id.to_string());
        }
    }
    assert!(adapted >= 25, "adapted {adapted}, skipped {skipped:?}");
}

#[test]
fn annex_f_in_plane_stress_matches_equilibrium() {
    let c = Case::new("f", DE).with_n("sx", 2.0).with_n("sy", 1.0).with_n("txy", 3.0).with_n("t", 200.0).with_n("fck", 30.0);
    near(v("AF-01", &c, "as_x"), 2.3, 1e-9, "A_s,x");
    near(v("AF-01", &c, "as_y"), 1.84, 1e-9, "A_s,y");
    near(v("AF-01", &c, "sigma_c"), 6.0e6, 1e-9, "sigma_c");
    let k = Case::new("f", DE).with_n("sx", -4.0).with_n("sy", 1.0).with_n("txy", 2.0).with_n("t", 200.0).with_n("fck", 30.0);
    assert_eq!(v("AF-01", &k, "as_x"), 0.0);
    near(v("AF-01", &k, "as_y"), 0.92, 1e-9, "clipped A_s,y");
    near(v("AF-01", &k, "sigma_c"), 5.0e6, 1e-9, "clipped sigma_c");
}

#[test]
fn annex_j_corbel_tie_force_and_links() {
    let c = Case::new("j", DE).with_n("f_ed", 300.0e3).with_n("a_c", 150.0).with_n("z0", 300.0).with_n("fck", 30.0);
    near(v("AJ-03", &c, "f_td"), 150.0e3, 1e-9, "F_td");
    near(v("AJ-03", &c, "as_main") * 1e6, 345.0, 1e-9, "A_s,main");
    near(v("AJ-03", &c, "a_links") * 1e6, 86.25, 1e-9, "A_sk");
    near(v("AJ-03", &c, "c_strut"), 335_410.196_624_968_5, 1e-9, "C");
    let s = Case::new("j", DE).with_n("h_ct", 100.0).with_n("as_surf", 1500.0).with_n("s_surf", 200.0);
    near(v("AJ-01", &s, "as_surf_min") * 1e6, 1000.0, 1e-9, "A_s,surf,min");
    assert!(u("AJ-01", &s, "util_s") > 1.0);
}

#[test]
fn warping_torsion_flange_design() {
    let c = Case::new("w", DE).with_n("bimoment", 4.0e9).with_n("h_s", 400.0).with_n("t_f", 150.0).with_n("d_f", 250.0).with_n("fck", 30.0);
    near(v("T-05", &c, "m_f"), 1.0e7 / 1e3, 1e-9, "M_f");
    near(v("T-05", &c, "as_req") * 1e6, 95.083, 1e-4, "A_s");
}

#[test]
fn annex_kk_and_ll() {
    let k = Case::new("k", DE).with_n("fck", 30.0).with_n("phi", 2.5).with_n("m1", 100.0).with_n("m2", 200.0);
    near(v("AK-01", &k, "e_adj") / 1e6, 11000.0, 1e-9, "E_c,adj");
    near(v("AK-01", &k, "xi"), 0.917_915, 1e-6, "xi");
    let l = Case::new("l", DE).with_n("nx", 100.0).with_n("mx", 20000.0).with_n("h", 300.0).with_n("a", 40.0).with_n("fck", 30.0);
    near(v("AL-01", &l, "as_x_bot"), 0.3241, 1e-3, "A_s,x bottom");
    assert_eq!(v("AL-01", &l, "as_x_top"), 0.0);
}

#[test]
fn moment_curvature_rises_monotonically_towards_the_resistance_of_a_non_rectangular_section() {
    let tee_y = [-150.0, 150.0, 150.0, 500.0, 500.0, -500.0, -500.0, -150.0];
    let tee_z = [-383.0, -383.0, 67.0, 67.0, 217.0, 217.0, 67.0, 67.0];
    let base = |id: &str| Case::new(id, EN).with_n("fck", 30.0).with_n("fyk", 500.0).with_n("eps_uk", 75.0).with_n("n_ed", 0.0).with_n("points", 24.0).with_l("poly_y", &tee_y).with_l("poly_z", &tee_z).with_l("bar_y", &[-100.0, 0.0, 100.0]).with_l("bar_z", &[-333.0, -333.0, -333.0]).with_l("bar_a", &[490.87, 490.87, 490.87]);
    let m_rd = v("S-04", &base("S-04"), "m_rd");
    let curve: Vec<f64> = evaluate_outcomes("S-11", &base("S-11")).expect("S-11").into_iter().filter(|o| o.key.starts_with("m_") && o.key != "m_cr").map(|o| o.value()).collect();
    assert!(curve.len() >= 8, "{} points", curve.len());
    assert!(curve.windows(2).all(|w| w[1] >= w[0] * 0.999), "monotone: {curve:?}");
    let last = *curve.last().unwrap();
    assert!(last <= m_rd * 1.02 && last >= 0.85 * m_rd, "{last} vs {m_rd}");
    assert!(v("S-11", &base("S-11"), "m_cr") > 0.0);
}

fn tee_case(id: &str) -> Case {
    let a = std::f64::consts::PI * 25.0 * 25.0 / 4.0;
    Case::new(id, DE)
        .with_n("fck", 30.0)
        .with_n("c", 30.0)
        .with_n("phi_l", 25.0)
        .with_l("poly_y", &[-150.0, 150.0, 150.0, 500.0, 500.0, -500.0, -500.0, -150.0])
        .with_l("poly_z", &[0.0, 0.0, 450.0, 450.0, 600.0, 600.0, 450.0, 450.0])
        .with_l("bar_y", &[-100.0, 0.0, 100.0])
        .with_l("bar_z", &[50.0, 50.0, 50.0])
        .with_l("bar_a", &[a, a, a])
}

#[test]
fn general_section_properties_of_a_tee_match_the_polygon_hand_values() {
    let c = tee_case("t");
    near(v("SG-01", &c, "area") * 1e6, 285_000.0, 1e-9, "A_c");
    near(v("SG-01", &c, "z_bot") * 1e3, 382.894_736_842, 1e-9, "centroid above the bottom");
    near(v("SG-01", &c, "i_y"), 8.954_111_842e9, 1e-8, "I_y");
    near(v("SG-01", &c, "b_w") * 1e3, 300.0, 1e-9, "b_w is the web, not the flange");
    near(v("SG-01", &c, "d") * 1e3, 550.0, 1e-9, "d");
    near(v("SG-01", &c, "t_ef") * 1e3, 89.0625, 1e-9, "t_ef = A/u");
    near(v("SG-01", &c, "a_k") * 1e6, 150_432.128_906, 1e-9, "A_k with the re-entrant corners");
    near(v("SG-01", &c, "u_k") * 1e3, 2_843.75, 1e-9, "u_k");
}

#[test]
fn a_hollow_section_limits_the_torsion_wall_to_its_real_wall() {
    let (outer_y, outer_z) = ([-200.0, 200.0, 200.0, -200.0], [-300.0, -300.0, 300.0, 300.0]);
    let (hole_y, hole_z) = ([-150.0, 150.0, 150.0, -150.0], [-250.0, -250.0, 250.0, 250.0]);
    let c = Case::new("box", DE).with_n("fck", 30.0).with_n("c", 15.0).with_n("phi_l", 10.0).with_l("poly_y", &outer_y).with_l("poly_z", &outer_z).with_l("hole_y", &hole_y).with_l("hole_z", &hole_z);
    near(v("SG-01", &c, "t_ef") * 1e3, 50.0, 1e-9, "t_ef = real wall");
    near(v("SG-01", &c, "a_k") * 1e6, 350.0 * 550.0, 1e-9, "A_k includes the hollow");
    near(v("T-01", &c, "tef") * 1e3, 50.0, 1e-9, "T-01 reads the same wall");
}

#[test]
fn the_elastic_state_of_a_tee_matches_the_concreteproperties_cracked_analysis() {
    let c = tee_case("t").with_n("m_ed", 150.0e6);
    near(v("SG-02", &c, "x") * 1e3, 90.5595, 2e-4, "x");
    near(v("SG-02", &c, "sigma_c") / 1e6, 6.3719, 2e-3, "σ_c");
    near(v("SG-02", &c, "sigma_s") / 1e6, 195.92, 2e-3, "σ_s");
    near(v("SG-02", &c, "i_ii"), 2.1318e9, 2e-3, "I_II");
    let state_one = tee_case("t").with_n("m_ed", 20.0e6).with_s("state", "uncracked");
    assert!(v("SG-02", &state_one, "sigma_c") > 0.0 && v("SG-02", &state_one, "x") > v("SG-02", &c, "x"), "state I keeps a deeper compressed zone");
}

#[test]
fn the_elastic_state_with_normal_force_matches_the_rectangular_closed_form() {
    let (b, h, d, d2, as1, as2, ae, m, n) = (300.0, 500.0, 450.0, 50.0, 1257.0, 402.0, 15.0, 120.0e6, 250.0e3);
    let n1 = |x: f64| b * x * x / 2.0 + ae * as2 * (x - d2) - ae * as1 * (d - x);
    let m1 = |x: f64| b * x * x / 2.0 * (h / 2.0 - x / 3.0) + ae * as2 * (x - d2) * (h / 2.0 - d2) + ae * as1 * (d - x) * (d - h / 2.0);
    let g = |x: f64| n1(x) * m - m1(x) * n;
    let (mut lo, mut hi) = (1e-6, h);
    let up = g(hi) > g(lo);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if (g(mid) > 0.0) == up { hi = mid } else { lo = mid }
    }
    let x = 0.5 * (lo + hi);
    let k = n / n1(x);
    let (gx, i2, sc, ss, ss2) = serviceability::cracked_state(b, h, d, as1, d2, as2, ae, m, n).expect("cracked");
    near(gx, x, 1e-9, "x");
    near(sc, k * x, 1e-9, "σ_c");
    near(ss, ae * k * (d - x), 1e-9, "σ_s");
    near(ss2, ae * k * (x - d2), 1e-9, "σ_s2");
    near(i2, b * x.powi(3) / 3.0 + ae * as1 * (d - x).powi(2) + ae * as2 * (x - d2).powi(2), 1e-6, "I_II");
}

#[test]
fn the_zone_method_follows_the_spec_formula_and_offsets_only_exposed_edges() {
    let c = Case::new("z", DE).with_n("w", 100.0).with_n("theta_m", 300.0).with_l("zone_theta", &[760.0, 640.0, 520.0, 420.0, 340.0]);
    near(v("R-04", &c, "kc_m"), 0.5184, 1e-9, "k_c,m");
    near(v("R-04", &c, "az") * 1e3, 39.011_764_7, 1e-7, "a_z");
    let ring = fire_field::rect_outline(0.4, 0.6);
    let moved = fire_field::offset_polygon(&ring, &[0.02, 0.0, 0.03, 0.0]);
    let area = |p: &[(f64, f64)]| (0..p.len()).map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1).sum::<f64>() / 2.0;
    near(area(&moved), 0.4 * 0.55, 1e-12, "bottom and top moved in, sides kept");
    let field = fire_field::solve_outline(&ring, (false, false, true, false), 60.0, fire_field::MOISTURE_DEFAULT).expect("inside the range of the fire field");
    let zone = fire_field::zone_section(&ring, (false, false, true, false), &field, 5, fire_field::zone_exponent());
    assert!(zone.damage[0] > 0.005 && zone.damage[1] == 0.0 && zone.damage[2] == 0.0 && zone.damage[3] == 0.0, "only the heated bottom is damaged: {:?}", zone.damage);
    assert!(area(&zone.contour) < area(&ring) && area(&zone.contour) > 0.0);
}

#[test]
fn the_fire_checks_use_the_reduced_sections_and_the_resistance_falls_with_the_duration() {
    use semio_s_artifact_norm_en1992_model::{En1992Snapshot, FireRating};
    let mut doc = En1992Snapshot::compliant_office_frame();
    let utilisation = |doc: &En1992Snapshot, key: &str| {
        let beam = doc.members.iter().find(|m| m.id == "beam-B1").expect("beam");
        let id = format!("en1992.1-2.{key}.beam-B1");
        evaluate_member(doc, beam).into_iter().find(|r| r.id == id).unwrap_or_else(|| panic!("{id}")).utilization
    };
    let (nm60, zone60) = (utilisation(&doc, "nm"), utilisation(&doc, "zone"));
    doc.members.iter_mut().find(|m| m.id == "beam-B1").expect("beam").fire.as_mut().expect("fire").rating = FireRating::R120;
    let (nm120, zone120) = (utilisation(&doc, "nm"), utilisation(&doc, "zone"));
    assert!(nm60.is_finite() && zone60.is_finite() && nm120 > nm60 && zone120 > zone60, "R60 {nm60} {zone60}, R120 {nm120} {zone120}");
}

#[test]
fn member_geometry_reads_the_outline_not_a_rectangle() {
    use semio_s_artifact_norm_en1992_model::{En1992Snapshot, SectionPoint};
    let mut doc = En1992Snapshot::compliant_office_frame();
    let beam = doc.members.iter().find(|m| m.id == "beam-B1").expect("beam").clone();
    let rect = Geo::of(&member_section_in(&doc, &beam, 30.0e6, 500.0e6, 200.0e9, DE, false), &beam);
    near(rect.area, 0.15, 1e-12, "A_c");
    near(rect.i_y, 0.3 * 0.5_f64.powi(3) / 12.0, 1e-9, "I_y");
    near(rect.b_w, 0.3, 1e-9, "b_w");
    near(rect.d, 0.447, 1e-9, "the cover, the link and half a bar leave less than the entered 450 mm");
    let point = |id: &str, y: f64, z: f64| SectionPoint { id: id.into(), y, z };
    let tee = vec![point("a", -0.15, -0.383), point("b", 0.15, -0.383), point("c", 0.15, 0.067), point("d", 0.5, 0.067), point("e", 0.5, 0.217), point("f", -0.5, 0.217), point("g", -0.5, 0.067), point("h", -0.15, 0.067)];
    doc.members.iter_mut().find(|m| m.id == "beam-B1").expect("beam").section_points = tee;
    let beam = doc.members.iter().find(|m| m.id == "beam-B1").expect("beam");
    let t = Geo::of(&member_section_in(&doc, beam, 30.0e6, 500.0e6, 200.0e9, DE, false), beam);
    near(t.b_w, 0.3, 1e-9, "b_w of the web");
    near(t.b_c, 1.0, 1e-6, "flange width at the top fibre");
    near(t.area, 0.285, 1e-9, "A_c of the tee");
    near(t.d, 0.45, 1e-9, "d from the top of the tee to the bars");
}

#[test]
fn transmission_length_follows_the_strength_at_release_and_de_links_use_twelve_diameters() {
    let base = Case::new("p", EN).with_n("fck", 30.0).with_n("phi", 12.5).with_n("sigma_pm0", 1400.0);
    let b3 = (0.25 * (1.0 - (28.0_f64 / 3.0).sqrt())).exp();
    near(v("B-07", &base.clone().with_n("t", 3.0), "lpt"), v("B-07", &base, "lpt") / b3, 1e-9, "l_pt scales with 1/β_cc(t)");
    let column = |annex: AnnexChoice| Case::new("c", annex).with_n("ac", 90_000.0).with_n("phi", 20.0);
    near(v("DT-09", &column(DE), "scl_max") * 1e3, 240.0, 1e-9, "12 φ_min");
    near(v("DT-09", &column(EN), "scl_max") * 1e3, 400.0, 1e-9, "min(20 φ, 400)");
}

#[test]
fn polygon_members_are_centred_on_their_outline_centroid_in_checks_and_bars() {
    use semio_s_artifact_norm_en1992_model::{BarPoint, En1992Snapshot, SectionPoint};
    let base = En1992Snapshot::liquid_retaining_fem_anchor();
    let wall = base.members[0].clone();
    let m_rd = |m: &semio_s_artifact_norm_en1992_model::RcMember| member_m_rd_nm(&member_section_in(&base, m, 35.0e6, 500.0e6, 200.0e9, DE, false), 63.0e3) / 1e3;
    let rect = m_rd(&wall);
    near(rect, 205.575098, 1e-3, "oracle M_Rd of the tank wall, N_Ed = 63 kN tension");
    let corner_frame = |dy: f64, dz: f64| {
        let mut m = wall.clone();
        m.section_points = [(0.0, 0.0), (0.35, 0.0), (0.35, 0.5), (0.0, 0.5)].iter().enumerate().map(|(i, p)| SectionPoint { id: format!("p{i}"), y: p.0 + dy, z: p.1 + dz }).collect();
        m
    };
    for (dy, dz) in [(0.0, 0.0), (0.8, -1.2)] {
        let m = corner_frame(dy, dz);
        near(m_rd(&m), rect, 1e-9, "M_Rd about the outline centroid is independent of the section-point frame");
        let s = member_section_in(&base, &m, 35.0e6, 500.0e6, 200.0e9, DE, false);
        assert!(s.gross_props().zc.abs() < 1e-9 && s.gross_props().yc.abs() < 1e-9, "centroid at the origin");
        let mut one = m.clone();
        one.bars = vec![BarPoint { id: "b".into(), layer_id: "vert".into(), y: 0.175 + dy, z: 0.05 + dz, diameter: 0.016, length: 0.0, bend: semio_s_artifact_norm_en1992_model::BarBend::Auto }];
        let s = member_section_in(&base, &one, 35.0e6, 500.0e6, 200.0e9, DE, false);
        assert!(s.tension_area() > 0.0, "a bar 50 mm above the lower face lies below the centroid");
        near(s.bars[0].z, -200.0, 1e-9, "bar height relative to the centroid in mm");
        near(s.bars[0].y, 0.0, 1e-9, "bar offset relative to the centroid in mm");
    }
}

#[test]
fn e19_torsion_reinforcement_is_compared_with_the_provided_links_and_bars() {
    let c = Case::new("t", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("t_ed", 20.0e6).with_n("cot_theta", 1.0);
    let (asw_s, asl_mm2) = (v("T-02", &c, "asw_s"), v("T-02", &c, "asl") * 1e6);
    let provided = c.clone().with_n("asw_s_provided", asw_s * 1.25).with_n("asl_provided", asl_mm2 * 1.25);
    near(u("T-02", &provided, "util_links"), 0.8, 1e-9, "links 1/1.25");
    near(u("T-02", &provided, "util_long"), 0.8, 1e-9, "longitudinal 1/1.25");
    let t_ef = 300.0 * 500.0 / (2.0 * (300.0 + 500.0));
    let (a_k, u_k) = ((300.0 - t_ef) * (500.0 - t_ef), 2.0 * ((300.0 - t_ef) + (500.0 - t_ef)));
    near(v("T-02", &c, "shear_flow") * 1e0, 20.0e6 / (2.0 * a_k), 1e-9, "q = T_Ed/(2 A_k)");
    near(asl_mm2, 20.0e6 * u_k / (2.0 * a_k * 500.0 / 1.15), 1e-9, "Eq. 6.28 by hand");
}

#[test]
fn e20_the_interaction_limits_of_the_scene_diagram_are_the_lines_of_the_check() {
    let c = Case::new("t", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("t_ed", 20.0e6).with_n("cot_theta", 1.0).with_n("bw", 300.0).with_n("d", 450.0).with_n("asl", 1257.0).with_n("v_ed", 150.0e3);
    let (t_max, v_max, t_c, v_c) = (v("T-04", &c, "t_rd_max") * 1e3, v("T-04", &c, "v_rd_max"), v("T-04", &c, "t_rd_c") * 1e3, v("T-04", &c, "v_rd_c"));
    near(u("T-04", &c, "util_max"), 20.0e6 / t_max + 150.0e3 / v_max, 1e-12, "T/T_Rd,max + V/V_Rd,max");
    near(u("T-04", &c, "util_min"), 20.0e6 / t_c + 150.0e3 / v_c, 1e-12, "T/T_Rd,c + V/V_Rd,c");
    near(t_max, out("T-02", &c, "util").capacity * 1e3, 1e-12, "T-02 and T-04 share T_Rd,max");
}

#[test]
fn e21_nominal_curvature_follows_the_hand_chain_of_5_8_8() {
    let c = Case::new("col", DE).with_n("fck", 30.0).with_n("b", 400.0).with_n("h", 400.0).with_n("n_ed", 1.2e6).with_n("l0", 6000.0).with_n("as", 1600.0).with_n("is", 160.0).with_n("phi_ef", 1.2);
    let (fcd, fyd, ac) = (0.85 * 30.0 / 1.5, 500.0 / 1.15, 400.0 * 400.0);
    let (omega, n) = (1600.0 * fyd / (ac * fcd), 1.2e6 / (ac * fcd));
    let k_r = (1.0 + omega - n) / (1.0 + omega - 0.4);
    let lambda = 6000.0 / (400.0 / 12.0_f64.sqrt());
    let k_phi = 1.0 + (0.35 + 30.0 / 200.0 - lambda / 150.0) * 1.2;
    let inv_r = k_r * k_phi * (fyd / 200000.0) / (0.45 * 360.0);
    near(v("A-10", &c, "inv_r"), inv_r, 1e-9, "1/r");
    near(v("A-10", &c, "e2") * 1e3, inv_r * 6000.0 * 6000.0 / (std::f64::consts::PI * std::f64::consts::PI), 1e-9, "e_2");
}

#[test]
fn e22_the_crack_width_grows_with_the_moment_and_vanishes_below_cracking() {
    let case = |m_qp: f64| Case::new("sl", DE).with_n("fck", 30.0).with_n("b", 300.0).with_n("h", 500.0).with_n("d", 450.0).with_n("as", 1257.0).with_n("c", 40.0).with_n("phi", 20.0).with_n("m_qp", m_qp).with_n("alpha_e", 6.06);
    let wk = |m: f64| v("SL-06", &case(m), "util");
    let sr = v("SL-06", &case(150.0e6), "sr_max");
    assert!(wk(75.0e6) < wk(100.0e6) && wk(100.0e6) < wk(150.0e6) && wk(150.0e6) < wk(225.0e6), "w_k is monotone in the moment");
    near(wk(150.0e6), sr * v("SL-06", &case(150.0e6), "eps_diff"), 1e-12, "w_k = s_r,max (ε_sm − ε_cm)");
    assert_eq!(v("SL-06", &case(1.0e6).with_n("m_char", 1.0e6), "wk"), 0.0, "no crack when both moments stay below the cracking moment");
    let after = |c: &Case| (v("SL-06", c, "util"), out("SL-06", c, "x").steps.en);
    let (cracked, reason) = after(&case(30.0e6).with_n("m_char", 60.0e6));
    assert!(cracked > 0.0 && reason.contains("do not close again"), "{cracked} {reason}");
    let (unknown, reason) = after(&case(30.0e6));
    assert!(unknown == cracked && reason.contains("no characteristic effect entered"), "{unknown} {reason}");
}

#[test]
fn a_member_cracked_by_the_characteristic_combination_keeps_its_cracks_and_a_missing_one_is_reported() {
    use semio_s_artifact_norm_en1992_model::{ActionKind, ActionSource, En1992Snapshot, MemberKind, PsiCategory, SupportCondition};
    let mut doc = En1992Snapshot::compliant_office_frame();
    let mut member = doc.members.iter().find(|m| m.kind == MemberKind::Beam).expect("beam").clone();
    (member.support, member.span, member.udl, member.use_fem) = (SupportCondition::SimplySupported, 6.0, 0.0, false);
    let (_, sections) = member_design(&doc, &member).expect("sections");
    let per_metre = 8.0 / 36.0 * sections.face(false, false).expect("sagging face").sec.cracking(0.0).0 / 1.0e3;
    let mut crack = |g: f64, q: f64| {
        let row = |id: &str, kind, category, g_k_line, q_k_line| semio_s_artifact_norm_en1992_model::LoadCaseActions { source: ActionSource::Udl, category, g_k_line, q_k_line, ..external_action(id, kind, 0.0, 0.0) };
        member.actions = if g + q == 0.0 { Vec::new() } else { vec![row("G", ActionKind::Permanent, PsiCategory::SelfWeight, g * per_metre, 0.0), row("Q", ActionKind::Imposed, PsiCategory::Office, 0.0, q * per_metre)] };
        doc.members = vec![member.clone()];
        evaluate_member(&doc, &member).into_iter().find(|c| c.id.starts_with("en1992.7.3.crack.")).expect("crack check")
    };
    let kept = crack(0.7, 0.6);
    assert!(kept.computed.value > 0.0 && kept.explanation.en.contains("cracks do not close again") && kept.explanation.de.contains("Risse schließen sich nicht wieder"), "{:?}", kept.explanation);
    let whole = crack(0.7, 0.2);
    assert!(whole.computed.value == 0.0 && !whole.explanation.en.contains("cracks do not close"), "{:?}", whole.explanation);
    let empty = crack(0.0, 0.0);
    assert!(empty.status != CheckStatus::Pass && empty.explanation.en.contains("no characteristic effect entered"), "{:?} {:?}", empty.status, empty.explanation);
}

#[test]
fn e23_torsion_longitudinal_steel_is_added_to_the_bending_steel_of_the_tension_chord() {
    let c = Case::new("t", DE).with_n("fck", 30.0).with_n("b", 400.0).with_n("h", 600.0).with_n("t_ed", 35.0e6).with_n("cot_theta", 1.5).with_n("c", 30.0).with_n("phi_l", 20.0);
    let asl_mm2 = v("T-02", &c, "asl") * 1e6;
    let torsion_only = c.clone().with_n("asl_provided", 1000.0);
    near(u("T-02", &torsion_only, "util_long"), asl_mm2 / 1000.0, 1e-9, "torsion steel against all bars");
    assert!(u("T-02", &torsion_only, "util_long") < 1.0, "the torsion-only check passes");
    let combined = torsion_only.with_n("asl_bending", 700.0).with_n("tension_share", 0.5);
    near(u("T-02", &combined, "util_long"), (700.0 + 0.5 * asl_mm2) / 1000.0, 1e-9, "A_s,bending + share ΣA_sl over provided");
    assert!(u("T-02", &combined, "util_long") > 1.0, "the same bars fail once the bending steel is counted");
    let chords = combined.with_n("asl_compression_provided", 300.0);
    near(u("T-02", &chords, "util_long_comp"), 0.5 * asl_mm2 / 300.0, 1e-9, "compression chord carries the other share");
}

#[test]
fn e24_the_wall_limit_reaches_the_bar_centre_through_the_link() {
    let c = Case::new("slender", DE).with_n("b", 300.0).with_n("h", 550.0).with_n("c", 35.0 + 10.0).with_n("phi_l", 25.0);
    near(v("T-01", &c, "tef") * 1e3, 115.0, 1e-9, "t_ef = 2 (35 + 10 + 12.5) = 115 mm, not 2 (35 + 12.5) = 95 mm");
    near(v("T-01", &c, "ak") * 1e6, 185.0 * 435.0, 1e-9, "A_k = (300 - 115)(550 - 115)");
    near(v("T-01", &c, "uk") * 1e3, 2.0 * (185.0 + 435.0), 1e-9, "u_k");
}

/// 🔢️ Every outcome of the shear checks V-05, V-06 and V-07 is finite under both annexes, so the strut strength reduction ν comes from the annex-aware `nu1` and never from the EN-only NDP that is unset for DE; the interface shear of V-05 stays below the strut cap 0.5 ν f_cd.
#[test]
fn shear_checks_v05_v06_v07_are_finite_under_both_annexes_and_v05_respects_the_strut_cap() {
    for annex in [EN, DE] {
        let v05 = |rho: f64, sigma_n: f64| Case::new("V-05", annex).with_n("alpha_deg", 90.0).with_n("beta", 1.0).with_n("bi", 300.0).with_n("fck", 30.0).with_n("fyk", 500.0).with_n("rho", rho).with_n("sigma_n", sigma_n).with_n("v_ed", 200000.0).with_n("z", 405.0);
        let v06 = |tension: f64| Case::new("V-06", annex).with_n("cot_theta_f", 1.2).with_n("delta_fd", 100000.0).with_n("delta_x", 1000.0).with_n("fck", 30.0).with_n("fyk", 500.0).with_n("hf", 150.0).with_n("tension_flange", tension);
        let v07 = Case::new("V-07", annex).with_n("fck", 30.0).with_n("bw", 300.0).with_n("d", 450.0).with_n("asl", 1571.0).with_n("av", 400.0).with_n("v_ed", 200000.0);
        for (id, case) in [("V-05", v05(0.002, 0.5)), ("V-05", v05(0.05, 5.0)), ("V-06", v06(0.0)), ("V-06", v06(1.0)), ("V-07", v07)] {
            for o in evaluate_outcomes(id, &case).unwrap_or_else(|e| panic!("{id} {annex:?}: {e}")) {
                assert!(o.demand.is_finite() && o.capacity.is_finite(), "{id} {annex:?} outcome {} is not finite", o.key);
            }
        }
        let cap = 0.5 * nu1(annex, 30.0) * f_cd(annex, 30.0, false) * 1.0e6;
        assert!(v("V-05", &v05(0.05, 5.0), "v_rdi") <= cap * (1.0 + 1e-9), "{annex:?}: v_Rdi exceeds the strut cap 0.5 ν f_cd");
    }
}

#[test]
fn no_demo_case_passes_on_numbers_that_are_only_in_the_program() {
    use semio_s_plugin_norm_compliance::design_case::DesignCase;
    for annex in [DE, EN] {
        let results: Vec<_> = catalogue_demo_cases().iter().flat_map(|row| evaluate_case(&row.entry_id, &case_input(annex, &DesignCase::from(row)))).collect();
        let passing: Vec<&str> = results.iter().filter(|r| r.status == CheckStatus::Pass && r.ndps().is_empty()).map(|r| r.id.as_str()).collect();
        assert!(passing.is_empty(), "{annex:?}: {passing:#?}");
        assert!(results.iter().filter(|r| r.status == CheckStatus::Info).all(|r| r.limit.value == 0.0 && r.rated_utilisation().is_none()), "{annex:?}: information has no limit");
    }
    let bars = Case::new("bars", EN).with_n("phi", 20.0).with_n("clear", 60.0).with_n("dg", 16.0);
    let [spacing] = evaluate_case("B-09", &bars).try_into().expect("one row");
    assert_eq!(spacing.status, CheckStatus::UnverifiedBasis);
    for id in ["ndp.en1992.bar-spacing-aggregate-allowance", "ndp.en1992.bar-spacing-min"] {
        assert!(spacing.ndps().iter().any(|cited| cited.as_str() == id) && spacing.explanation.en.contains(id), "{id}: {}", spacing.explanation.en);
    }
    let [slab] = evaluate_case("DT-07", &Case::new("slab", EN).with_n("h", 250.0).with_n("v_ed", 100.0e3)).try_into().expect("one row");
    assert_eq!(slab.status, CheckStatus::UnverifiedBasis);
    let [tight] = evaluate_case("B-09", &bars.with_n("clear", 10.0)).try_into().expect("one row");
    assert_eq!(tight.status, CheckStatus::Fail);
    let edge = Case::new("edge", EN).with_n("v_ed", 100.0e3).with_n("a_t", 1000.0).with_n("as_through", 5000.0).with_n("fyk", 500.0);
    assert!(evaluate_case("DT-08", &edge).iter().filter(|r| r.limit.value > 0.0).all(|r| r.status == CheckStatus::UnverifiedBasis), "verified factors do not carry the coded rule");
}

#[test]
fn a_design_case_fails_decompression_only_when_it_is_entered_as_required() {
    let status = |m_qp: f64, required: Option<f64>| {
        let case = Case::new("s", EN).with_n("fck", 40.0).with_n("b", 1000.0).with_n("h", 500.0).with_n("p", 1.0e6).with_n("e_p", 0.0).with_n("m_qp", m_qp);
        let case = required.map_or(case.clone(), |value| case.with_n("decompression", value));
        evaluate_case("SL-09", &case).into_iter().find(|check| check.id.contains("util_decompression")).map(|check| check.status)
    };
    assert_eq!(status(200.0e6, None), None);
    assert_eq!(status(200.0e6, Some(0.0)), None);
    assert_eq!(status(200.0e6, Some(1.0)), Some(CheckStatus::Fail));
    assert_eq!(status(50.0e6, Some(1.0)), Some(CheckStatus::UnverifiedBasis));
}

fn demo_input(entry: &str) -> Case {
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let row = En1992Cases::entries().into_iter().find(|row| row.id == entry).unwrap_or_else(|| panic!("{entry} is a catalogue entry"));
    case_input(DE, &demo_case(&row))
}

#[test]
fn a_design_case_outside_the_range_of_our_model_is_open_and_names_its_input() {
    let started = std::time::Instant::now();
    let counts = [("A-13", "steps"), ("A-13", "kappa_points"), ("A-13", "bisect"), ("S-04", "points"), ("S-11", "points"), ("S-06", "step_deg"), ("R-02", "t_min"), ("R-03", "t_min"), ("R-02", "b"), ("R-03", "h")];
    for (entry, key) in counts {
        let demo = demo_input(entry);
        assert!(evaluate_outcomes(entry, &demo).is_ok(), "{entry}: the demo case is inside every range");
        for value in [0.0, -1.0, 1.0e-6, 1.0e9, f64::MAX, f64::NAN] {
            let refused = evaluate_outcomes(entry, &demo.clone().with_n(key, value));
            assert!(refused.as_ref().is_err_and(|refusal| refusal.fields == [key]), "{entry} {key} = {value}: {:?}", refused.err());
        }
        let rows = evaluate_case(entry, &demo.with_n(key, 1.0e9));
        assert!(!rows.is_empty() && rows.iter().all(|r| open_and_naming(r, key)), "{entry} {key}");
    }
    assert!(evaluate_outcomes("A-13", &demo_input("A-13").with_n("steps", 60.5)).is_err_and(|refusal| refusal.code == "input.whole-number"));
    assert!(started.elapsed().as_secs() < 60, "{:?}", started.elapsed());
}

#[test]
fn the_ranges_of_the_evaluators_are_the_ranges_of_the_input_vocabulary() {
    use semio_s_plugin_norm_compliance::design_case::spec;
    let declared = [
        ("A-13", "steps", model_range::STEPS),
        ("A-13", "kappa_points", model_range::KAPPA_POINTS),
        ("A-13", "bisect", model_range::BISECT),
        ("S-04", "points", model_range::POINTS),
        ("S-11", "points", model_range::POINTS),
        ("S-06", "step_deg", model_range::STEP_DEG),
        ("R-02", "t_min", model_range::FIRE_MINUTES),
        ("R-03", "t_min", model_range::FIRE_MINUTES),
        ("R-02", "b", model_range::FIRE_SIDE),
        ("R-03", "b", model_range::FIRE_SIDE),
        ("R-02", "h", model_range::FIRE_SIDE),
        ("R-03", "h", model_range::FIRE_SIDE),
        ("ST-04", "member_i.0", model_range::TRUSS_NODE),
        ("ST-04", "member_j.0", model_range::TRUSS_NODE),
        ("ST-04", "support_node.0", model_range::TRUSS_NODE),
        ("ST-04", "support_dof.0", model_range::TRUSS_DOF),
        ("D-03", "structural_class", class_range::STRUCTURAL),
        ("PR-05", "relax_class", class_range::RELAXATION),
        ("LQ-01", "class", class_range::TIGHTNESS),
        ("LQ-03", "class", class_range::TIGHTNESS),
    ];
    for (entry, key, range) in declared {
        assert_eq!(spec::<En1992Cases>(entry, key).and_then(|row| row.range), Some(range), "{entry} {key}");
    }
    assert_eq!(model_range::FIRE_SIDE, (fire_field::SIDE_RANGE.0 * 1000.0, fire_field::SIDE_RANGE.1 * 1000.0));
    assert_eq!(model_range::FIRE_MINUTES.1, fire_field::MINUTES_MAX);
}

/// 🩹️ Whether a refused row is open, reads in both languages and offers a remedy on the input `key`.
fn open_and_naming(row: &semio_s_plugin_norm_compliance::CheckResult, key: &str) -> bool {
    row.status == CheckStatus::UnverifiedBasis && row.explanation.en != row.explanation.de && row.remedies.iter().any(|remedy| remedy.target.path.ends_with(&format!("[id={key}].value")))
}

/// 🔢️ A class or a count is never cut to a whole number: the shared rules of the vocabulary fail a fraction and a class beyond the table before the evaluator runs, a count below 1 leaves the case open, and the input is named. A moment with the key of a count may have a fraction.
#[test]
fn a_class_or_a_count_with_a_fraction_is_refused_and_never_cut() {
    use semio_s_plugin_norm_compliance::design_case::{spec, CaseCatalogue, DesignCase};
    let seeded = |id: &str| -> DesignCase { demo_case(&En1992Cases::entries().into_iter().find(|entry| entry.id == id).expect("catalogue entry")) };
    let with = |id: &str, key: &str, value: f64| {
        let mut case = seeded(id);
        case.values = case.values.with_number("h", 300.0).with_number(key, value);
        if id != "LQ-01" && id != "LQ-03" {
            case.values.numbers.remove("h");
        }
        if id == "PR-03" {
            case.values = case.values.with_text("system", "post");
        }
        evaluate_design_case(&case, DE)
    };
    let (shared, own) = (("case.", CheckStatus::Fail), ("en1992.", CheckStatus::UnverifiedBasis));
    let refused = |rows: &[semio_s_plugin_norm_compliance::CheckResult], key: &str, (by, status): (&str, CheckStatus)| rows.len() == 1 && rows[0].id.starts_with(by) && rows[0].id.contains(".input.") && rows[0].status == status && rows[0].remedies.iter().any(|remedy| remedy.target.path.ends_with(&format!("[id={key}].value")));
    for (entry, key, (least, most)) in [("D-03", "structural_class", class_range::STRUCTURAL), ("PR-05", "relax_class", class_range::RELAXATION), ("LQ-01", "class", class_range::TIGHTNESS), ("LQ-03", "class", class_range::TIGHTNESS)] {
        for value in [least, most] {
            assert!(with(entry, key, value).iter().all(|row| !row.id.contains(".input.")), "{entry} {key} = {value}");
        }
        for value in [least + 0.5, most - 0.1, least - 1.0, most + 1.0] {
            let rows = with(entry, key, value);
            assert!(refused(&rows, key, shared), "{entry} {key} = {value}: {rows:?}");
            assert!(evaluate_outcomes(entry, &case_input(DE, &seeded(entry)).with_n("h", 300.0).with_n(key, value)).is_err_and(|refusal| refusal.fields == [key]), "{entry} {key} = {value}");
        }
    }
    for (entry, key) in [("D-03", "nb"), ("B-05", "nb"), ("A-03", "m"), ("A-14", "n_s"), ("PR-03", "n_tendons"), ("AJ-02", "n_bars")] {
        for value in [1.0, 3.0] {
            assert!(with(entry, key, value).iter().all(|row| !row.id.contains(".input.")), "{entry} {key} = {value}");
        }
        for value in [0.0, -1.0, 1.5, 2.999] {
            let rows = with(entry, key, value);
            assert!(refused(&rows, key, if value < 1.0 { own } else { shared }), "{entry} {key} = {value}: {rows:?}");
        }
    }
    assert!(refused(&with("DT-09", "bars", 4.5), "bars", shared));
    for key in ["member_i.0", "member_j.0", "support_node.0"] {
        assert!(spec::<En1992Cases>("ST-04", key).is_some_and(|row| row.whole), "{key}");
    }
    assert!(spec::<En1992Cases>("A-05", "m").is_some_and(|row| !row.whole) && spec::<En1992Cases>("A-03", "m").is_some_and(|row| row.whole));
}

#[test]
fn a_truss_with_lists_that_do_not_fit_is_refused_instead_of_read_past_its_end() {
    let truss = demo_input("ST-04");
    assert!(evaluate_outcomes("ST-04", &truss).is_ok());
    for key in ["member_i", "member_j", "support_node"] {
        for index in [3.0, 1.0e9, -1.0, 0.5, f64::NAN] {
            let mut entered = truss.list[key].clone();
            entered[0] = index;
            assert!(evaluate_outcomes("ST-04", &truss.clone().with_l(key, &entered)).is_err(), "{key} = {index}");
        }
    }
    for key in ["node_x", "node_y", "load_x", "load_y", "member_i", "member_j", "support_node", "support_dof"] {
        let short = &truss.list[key][1..];
        assert!(evaluate_outcomes("ST-04", &truss.clone().with_l(key, short)).is_err(), "{key} is one row short");
    }
    let loop_member = truss.clone().with_l("member_j", &truss.list["member_i"].clone());
    assert!(evaluate_outcomes("ST-04", &loop_member).is_err(), "a member from a node to itself");
}

/// 🕳️ An edge or a footing size that is not entered leaves the case open and is named; a nearer edge or a smaller footing never helps.
#[test]
fn a_near_edge_is_asked_for_and_never_raises_a_resistance() {
    use semio_s_plugin_norm_compliance::design_case::DesignCase;
    let demo = |id: &str| case_input(DE, &DesignCase::from(&catalogue_demo_cases().into_iter().find(|row| row.entry_id == id).expect("demo case")));
    for (id, keys) in [("FA-06", ["c2_left", "c2_right"]), ("P-06", ["footing_c1", "footing_c2"]), ("BR-07", ["e1", "e2"])] {
        let full = demo(id).with_n("sigma_gd", 0.0);
        for key in keys {
            let mut blank = full.clone();
            blank.num.remove(key);
            let rows = evaluate_case(id, &blank);
            assert!(rows.iter().any(|row| open_and_naming(row, key)), "{id} names {key}");
            assert!(rows.iter().all(|row| matches!(row.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis)), "{id} without {key}");
            let of = |value: f64| u(id, &full.clone().with_n(key, value), "util");
            assert!((9..60).all(|i| of(f64::from(i) * 50.0) >= of(f64::from(i + 1) * 50.0) - 1e-9), "{id} {key}");
        }
    }
    assert!(evaluate_outcomes("P-06", &demo("P-06").with_n("footing_c1", 300.0)).is_err_and(|refusal| refusal.fields == ["c1", "footing_c1"]));
    assert!(evaluate_outcomes("BR-07", &demo("BR-07").with_n("e1", -1.0)).is_err_and(|refusal| refusal.fields == ["e1"]));
}

/// ⚓️ The concrete checks of a document anchor name the second edge and the member thickness that no field holds, and none of them is a compliant verdict.
#[test]
fn an_anchor_names_the_edge_and_the_thickness_the_document_does_not_hold() {
    let document = semio_s_artifact_norm_en1992_model::En1992Snapshot::default();
    let rows = evaluate_anchor_unsolved(&document, &document.anchors[0]);
    for part in ["cone", "splitting", "pryout", "edge", "interaction"] {
        let row = rows.iter().find(|row| row.id.starts_with(&format!("en1992-4.{part}."))).expect(part);
        assert!(matches!(row.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis), "{part}");
        assert!(row.explanation.en.contains("second edge distance c2") && row.explanation.de.contains("Bauteildicke h"), "{part}: {}", row.explanation.de);
    }
}

/// ⚖️ The neutral axis found in a dozen steps balances the normal force over the whole range of the section, and none is found beyond it.
#[test]
fn the_neutral_axis_balances_every_normal_force_the_section_can_carry() {
    let document = semio_s_artifact_norm_en1992_model::En1992Snapshot::compliant_office_frame();
    let section = member_section_in(&document, &document.members[0], 35.0e6, 500.0e6, 200.0e9, DE, false);
    let (least, most) = (section.state(std::f64::consts::FRAC_PI_2, 1.0e-3 * 1000.0 * document.members[0].height).0, section.n_compression());
    for share in [0.01, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99] {
        let n = least + share * (most - least);
        let x = section.solve_x(std::f64::consts::FRAC_PI_2, n).unwrap_or_else(|| panic!("{share}: {n} N"));
        assert!((section.state(std::f64::consts::FRAC_PI_2, x).0 - n).abs() < 1.0e-6 * (most - least), "{share}: x = {x} mm");
    }
    assert!(section.solve_x(std::f64::consts::FRAC_PI_2, 1.1 * most).is_none() && section.solve_x(std::f64::consts::FRAC_PI_2, 1.1 * least).is_none());
}

/// 🔎️ What reads as English in a German text: a number with a decimal point, except the number of a clause, equation, table or figure, or an English word.
fn english_in(text: &str) -> Option<String> {
    let words = [" the ", " of ", " with ", " and ", " from ", " at ", " for ", " to ", "demand", "provided", "required", "governing", "Table ", "Eq. ", "Fig. ", "false", "true"];
    if let Some(word) = words.iter().find(|word| text.contains(**word)) {
        return Some((*word).to_string());
    }
    let tokens: Vec<&str> = text.split(|c: char| c.is_whitespace() || "=≤≥<>±/·^|".contains(c)).filter(|token| !token.is_empty()).collect();
    let before_a_number = |token: &str| ["Gl.", "Gln.", "Tab.", "Tabelle", "Bild", "Abschnitt", "Anhang", "EN", "NA"].contains(&token) || token.contains("1992-");
    tokens.windows(2).find_map(|pair| {
        let number = pair[1].trim_matches(|c: char| "(),;:[]%".contains(c));
        (number.trim_end_matches('.').contains('.') && number.parse::<f64>().is_ok() && !before_a_number(pair[0].trim_start_matches(['(', '[']))).then(|| format!("{} {}", pair[0], pair[1]))
    })
}

/// 🇩🇪️ Every stored case, demo case and example document gives German titles, steps and advice: no English word, the decimal comma in every number.
#[test]
fn every_german_check_text_reads_as_german() {
    use semio_s_plugin_norm_compliance::{design_case::DesignCase, CheckResult};
    let vectors: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(vectors_path()).expect("vectors")).expect("vector json");
    let mut rows: Vec<CheckResult> = Vec::new();
    for (index, stored) in vectors["cases"].as_array().expect("cases").iter().enumerate() {
        let id = stored["id"].as_str().expect("id");
        let mut case = Case::new(&format!("vector-{index}"), if stored["annex"] == "En" { EN } else { DE });
        case.num.extend(stored["num"].as_object().expect("num").iter().map(|(key, value)| (key.clone(), value.as_f64().expect("number"))));
        case.text.extend(stored["text"].as_object().expect("text").iter().map(|(key, value)| (key.clone(), value.as_str().expect("text").to_owned())));
        case.list.extend(stored["list"].as_object().expect("list").iter().map(|(key, value)| (key.clone(), value.as_array().expect("list").iter().filter_map(serde_json::Value::as_f64).collect())));
        rows.extend(evaluate_case(id, &case));
    }
    for annex in [EN, DE] {
        rows.extend(catalogue_demo_cases().iter().flat_map(|row| evaluate_case(&row.entry_id, &case_input(annex, &DesignCase::from(row)))));
    }
    let examples = vectors_path().ancestors().nth(4).expect("family").join("🧪️tests/🧫️fixtures/🚦️check-outcome");
    for example in std::fs::read_dir(examples).expect("examples") {
        let text = std::fs::read_to_string(example.expect("example").path().join("🔣️.json")).expect("document");
        let mut document: semio_s_artifact_norm_en1992_model::En1992Snapshot = serde_json::from_str(&text).expect("snapshot");
        document.members.iter_mut().skip(1).for_each(|member| member.fire = None);
        rows.extend(document.members.iter().flat_map(|member| evaluate_member_unsolved(&document, member)));
        rows.extend(document.anchors.iter().flat_map(|anchor| evaluate_anchor_unsolved(&document, anchor)));
    }
    let found: std::collections::BTreeSet<String> = rows
        .iter()
        .flat_map(|row| [&row.title.de, &row.explanation.de].into_iter().chain(row.remedies.iter().map(|remedy| &remedy.action.de)).filter_map(move |text| english_in(text).map(|what| format!("{} “{what}”: {text}", row.id.rsplit_once('.').map_or(row.id.as_str(), |(family, _)| family)))))
        .collect();
    assert!(found.is_empty(), "{} German texts with English parts: {found:#?}", found.len());
    assert_eq!(english_in("β = 1.15, u_1 = 2513,2").as_deref(), Some("β 1.15,"));
    assert_eq!(english_in("v_Ed nach Gl. 6.2 und 6.2.2(1), Tabelle 3.1"), None);
    assert_eq!(english_in("β=1,33 [Gl. 6.39], Ausmitte e_0 der Last 1. Ordnung"), None);
    assert_eq!(english_in("β = [1.33], Last 1.5 kN").as_deref(), Some("β [1.33],"));
}

/// 📏️ The control perimeter is the shortest one: led straight to a near slab edge, closed around the column only where that is shorter, and never longer because an edge comes nearer.
#[test]
fn the_control_perimeter_never_grows_towards_a_slab_edge() {
    use std::f64::consts::PI;
    let column = Case::new("c", EN).with_n("c1", 400.0).with_n("c2", 300.0).with_n("d", 200.0);
    let edge = column.clone().with_s("position", "edge");
    near(v("P-01", &edge.clone().with_n("e1", 390.0), "u1") * 1e3, 300.0 + 800.0 + 400.0 * PI + 780.0, 1e-9, "edge at 390 mm");
    near(v("P-01", &column.clone().with_n("e1", 100.0), "u1") * 1e3, 300.0 + 800.0 + 400.0 * PI + 200.0, 1e-9, "an interior column with a near edge");
    for (position, key) in [("interior", "e1"), ("edge", "e1"), ("corner", "e1"), ("corner", "e2")] {
        let of = |e: f64| v("P-01", &column.clone().with_s("position", position).with_n(key, e), "u1");
        assert!((0..60).all(|i| of(f64::from(i) * 25.0) <= of(f64::from(i + 1) * 25.0) + 1e-12), "{position} {key}");
    }
    let head = |e: f64| evaluate_outcomes("P-01", &edge.clone().with_n("capital_l", 200.0).with_n("e1", e));
    assert!(head(100.0).is_err_and(|refusal| refusal.fields == ["capital_l", "e1"]) && head(200.0).is_ok());
}

/// 🕳️ An opening nearer than the control perimeter shades more than its own width, and a clear distance that its position contradicts is refused.
#[test]
fn an_opening_shades_the_perimeter_between_its_tangents() {
    let slab = Case::new("c", DE).with_n("c1", 400.0).with_n("c2", 400.0).with_n("d", 200.0);
    let opened = slab.clone().with_n("opening_w", 300.0).with_n("opening_a", 350.0).with_n("opening_clear", 150.0);
    assert!(v("P-01", &slab, "u1") - v("P-01", &opened, "u1") > 0.3);
    let refused = |key: &str, value: f64| evaluate_outcomes("P-01", &opened.clone().with_n(key, value)).err().expect("refused").fields;
    assert_eq!(refused("opening_clear", 5000.0), ["opening_clear", "opening_a"]);
    assert_eq!(refused("opening_a", 0.0), ["opening_a"]);
}

/// 🎯️ A corner column with calculated β carries no more than its reduced perimeter u₁* allows (Eq. 6.46).
#[test]
fn the_calculated_beta_of_a_corner_column_uses_the_reduced_perimeter() {
    let case = Case::new("c", DE).with_n("c1", 400.0).with_n("c2", 300.0).with_n("d", 200.0).with_n("m_ed", 2.0e7).with_n("v_ed", 3.0e5).with_n("beta_computed", 1.0).with_s("position", "corner").with_n("fck", 30.0).with_n("rho_ly", 0.01).with_n("rho_lz", 0.01);
    let reduced = 200.0 + 150.0 + 200.0 * std::f64::consts::PI;
    near(v("P-02", &case, "beta"), (700.0 + 200.0 * std::f64::consts::PI) / reduced, 1e-9, "β");
    near(v("P-03", &case, "v_ed") / 1e6, 3.0e5 / (reduced * 200.0), 1e-9, "v_Ed");
}

/// 📐️ A loaded width beyond the width its force spreads to is refused instead of giving a splitting force of zero or less.
#[test]
fn a_loaded_width_beyond_its_spread_is_refused() {
    let bearing = Case::new("c", DE).with_n("fck", 30.0).with_n("ac0", 40000.0).with_n("ac1", 90000.0).with_n("f_ed", 3.0e5).with_n("h", 500.0);
    let anchorage = Case::new("c", DE).with_n("pmax", 1.0e6).with_n("h", 500.0).with_n("as_provided", 10.0);
    let footing = Case::new("c", DE).with_n("n_ed", 5.0e5).with_n("d", 450.0).with_n("b", 500.0).with_n("as_provided", 10.0);
    for (id, case, wide) in [("PA-01", bearing, "h"), ("PR-09", anchorage, "h"), ("DT-12", footing, "b")] {
        assert!(evaluate_outcomes(id, &case.clone().with_n("a", 600.0)).is_err_and(|refusal| refusal.fields == ["a", wide]), "{id}");
        assert!(evaluate_outcomes(id, &case.with_n("a", 200.0)).is_ok(), "{id}");
    }
}

/// ⚓️ Two anchors far apart carry no more than two single ones, and an anchor outside the concrete is refused.
#[test]
fn anchors_far_apart_or_outside_the_concrete_gain_nothing() {
    let blowout = Case::new("c", DE).with_n("fck", 30.0).with_n("c1", 60.0).with_n("hef", 200.0).with_n("dh", 30.0).with_n("d", 16.0);
    let edge = Case::new("c", DE).with_n("fck", 30.0).with_n("c1", 100.0).with_n("h", 400.0).with_n("d_nom", 16.0).with_n("hef", 100.0).with_n("c2_left", 1000.0).with_n("c2_right", 1000.0);
    for (id, case, key) in [("FA-06", blowout, "n_rk_cb"), ("FA-09", edge, "v_rk_c")] {
        near(v(id, &case.clone().with_n("s2", 5000.0), key), 2.0 * v(id, &case, key), 1e-9, id);
    }
    let group = Case::new("c", DE).with_n("fck", 30.0).with_n("hef", 100.0).with_l("ax", &[0.0, 200.0]).with_l("ay", &[0.0, 0.0]);
    assert!(evaluate_outcomes("FA-03", &group.clone().with_n("x_max", 150.0)).is_err_and(|refusal| refusal.fields == ["ax", "x_max"]));
    assert!(evaluate_outcomes("FA-03", &group.with_n("x_max", 200.0)).is_ok());
}

/// ⚓️ Without an edge distance an anchor under tension stays open and shows no concrete failure as verified.
#[test]
fn an_anchor_without_an_edge_distance_is_not_verified_against_concrete_failure() {
    let document = semio_s_artifact_norm_en1992_model::En1992Snapshot::default();
    let mut anchor = document.anchors[0].clone();
    anchor.c1 = 0.0;
    anchor.actions.iter_mut().for_each(|action| action.t_k = 0.0);
    let rows = evaluate_anchor_unsolved(&document, &anchor);
    assert!(rows.iter().any(|row| row.id.starts_with("en1992-4.edge-distance.") && row.status == CheckStatus::UnverifiedBasis && row.remedies.iter().any(|remedy| remedy.target.path.ends_with(".c1"))));
    assert!(rows.iter().filter(|row| ["cone", "splitting", "pryout", "edge", "interaction"].iter().any(|part| row.id.starts_with(&format!("en1992-4.{part}.")))).all(|row| row.status == CheckStatus::Fail));
}

/// 🪞️ A section heated alike from opposite sides is solved in one half or quarter: far from a corner cut off by one cell, which leaves nothing to mirror, the whole section has the same temperatures, for even and odd numbers of cells.
#[test]
fn the_mirrored_fire_field_is_the_field_of_the_whole_section() {
    let all = (true, true, true, true);
    for side in [0.3, 0.303] {
        let half = side / 2.0;
        let cut = [(-half, -half), (half, -half), (half, half - 0.006), (half - 0.006, half), (-half, half)];
        let mirrored = fire_field::solve(side, side, all, 60.0, fire_field::MOISTURE_DEFAULT).expect("inside the range");
        let whole = fire_field::solve_outline(&cut, all, 60.0, fire_field::MOISTURE_DEFAULT).expect("inside the range");
        for (y, z) in [(0.0, 0.0), (-0.1, 0.0), (0.0, -0.1), (-0.1, -0.1), (-0.14, -0.05), (0.05, -0.14), (-0.145, -0.145)] {
            let (a, b) = (mirrored.at(y, z), whole.at(y, z));
            assert!((a - b).abs() < 0.5, "side {side} at ({y}, {z}): {a} and {b} °C");
        }
        for (y, z) in [(0.1, 0.02), (0.13, 0.07)] {
            assert!([(-y, z), (y, -z), (-y, -z)].iter().all(|p| (mirrored.at(p.0, p.1) - mirrored.at(y, z)).abs() < 1e-9), "side {side} is symmetric");
        }
    }
}

#[test]
fn the_fire_field_ends_for_every_section_and_refuses_those_it_cannot_resolve() {
    let started = std::time::Instant::now();
    let all = (true, true, true, true);
    for (width, height, minutes) in [(1.0e-6, 0.3, 30.0), (0.3, 0.019, 30.0), (0.0, 0.3, 30.0), (-0.3, 0.3, 30.0), (0.3, f64::NAN, 30.0), (2.6, 0.3, 30.0), (0.3, 1.0e9, 30.0), (0.3, 0.3, 241.0), (0.3, 0.3, -1.0), (0.3, 0.3, f64::INFINITY)] {
        assert!(fire_field::solve(width, height, all, minutes, fire_field::MOISTURE_DEFAULT).is_none(), "{width} x {height}, {minutes} min");
    }
    let (least, most) = fire_field::SIDE_RANGE;
    for (width, height, faces) in [(least, least, all), (most, least, all), (1000.0, 0.2, (false, false, true, false))] {
        let field = fire_field::solve(width, height, faces, 30.0, fire_field::MOISTURE_DEFAULT).unwrap_or_else(|| panic!("{width} x {height} is inside the range"));
        assert!(field.isotherm_ring(fire_field::LEVEL_500, 72).iter().all(|p| p.0.is_finite() && p.1.is_finite()), "{width} x {height}");
    }
    assert!(started.elapsed().as_secs() < 60, "{:?}", started.elapsed());
}
