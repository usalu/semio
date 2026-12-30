//! 🔭️ Wiring tests: the special-part clause functions run per entity inside the EN 1993 evaluation with their check ids, remedies and incremental units.

use crate::undeclared_reads_tests::undeclared_reads;
use crate::{check_full_steel_structure, En1993Units};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, UnitSource};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus};
use std::collections::BTreeSet;

const SHOWCASE_IDS: &[&str] = &[
    "en1993.1-3.5.5.dist.cf-1",
    "en1993.1-3.6.1.5.cf-1",
    "en1993.1-3.6.1.7.cf-1",
    "en1993.1-3.6.1.9.cf-1",
    "en1993.1-3.6.1.11.cf-1",
    "en1993.1-3.10.1.5.cf-1",
    "en1993.1-4.5.5.member-ss",
    "en1993.1-4.fire.fire-ss",
    "en1993.1-10.t.member-b1",
    "en1993.1-10.t.member-ss",
    "en1993.1-5.4.5.pp-1",
    "en1993.1-5.3.sl.pp-1",
    "en1993.1-5.6.a.pp-1",
    "en1993.1-5.7.2.pp-1",
    "en1993.1-5.7.1.pp-1",
    "en1993.1-5.9.3.pp-1",
    "en1993.1-5.9.2.pp-1",
    "en1993.1-7.lateral.pp-1",
    "en1993.1-5.8.pp-1",
    "en1993.1-5.10.pp-1",
    "en1993.1-6.8.thin.silo-1",
    "en1993.1-6.8.5.x.silo-1",
    "en1993.1-6.8.5.theta.silo-1",
    "en1993.1-6.8.5.tau.silo-1",
    "en1993.1-6.8.5.int.silo-1",
    "en1993.1-6.6.2.vm.silo-1",
    "en1993.4-1.5.2.ph.silo-1",
    "en1993.4-1.5.2.nx.silo-1",
    "en1993.4-2.6.silo-1",
    "en1993.4-3.5.t.pipe-1",
    "en1993.4-3.5.vm.pipe-1",
    "en1993.4-3.5.pcr.pipe-1",
    "en1993.1-8.6.3.mj.joint-ep",
    "en1993.1-8.5.2.sj.joint-ep",
    "en1993.1-8.6.2.base.joint-bp",
    "en1993.1-11.6.2.cable.ten-1",
    "en1993.1-8.3.6.rod.ten-1",
    "en1993.1-8.3.13.pin.ten-1",
    "en1993.1-8.3.13.pinb.ten-1",
    "en1993.2.9.5.br-1",
    "en1993.3-1.5.lambda.tw-1",
    "en1993.3-2.vortex.tw-1",
    "en1993.3-2.ovalling.tw-1",
    "en1993.5.5.2.m.pile-1",
    "en1993.5.5.2.v.pile-1",
    "en1993.5.5.2.il.pile-1",
    "en1993.6.5.7.vm.crane-1",
    "en1993.6.9.fat.crane-1",
];

const NEW_ONLY_PREFIXES: &[&str] = &["en1993.1-3.5.5.", "en1993.1-3.6.1.", "en1993.1-3.10.", "en1993.1-4.5.5.", "en1993.1-4.fire.", "en1993.1-5.4.5", "en1993.1-5.3.", "en1993.1-5.6.", "en1993.1-5.7.", "en1993.1-5.8.", "en1993.1-5.9.", "en1993.1-5.10.", "en1993.1-6.8.", "en1993.4-1.5.2.", "en1993.4-2.", "en1993.4-3.", "en1993.1-8.6.", "en1993.1-8.5.2.", "en1993.1-11.6.2.", "en1993.1-8.3.13.", "en1993.1-8.3.6.rod.", "en1993.2.9.5.", "en1993.3-1.5.", "en1993.3-2.", "en1993.5.5.2.", "en1993.6.5.7.", "en1993.6.9."];

fn showcase() -> CheckReport {
    check_full_steel_structure(&En1993Snapshot::special_parts_showcase())
}

fn find<'a>(report: &'a CheckReport, id: &str) -> &'a CheckResult {
    report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing check {id}"))
}

fn close(a: f64, b: f64, rel: f64, what: &str) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-12), "{what}: {a} vs {b}");
}

#[test]
fn every_special_part_check_is_present_for_the_showcase_subject() {
    let report = showcase();
    let ids: BTreeSet<&str> = report.checks.iter().map(|c| c.id.as_str()).collect();
    for id in SHOWCASE_IDS {
        assert!(ids.contains(id), "missing {id}");
    }
    assert_eq!(ids.len(), report.checks.len(), "check ids are unique");
}

#[test]
fn special_part_results_are_finite_and_every_failure_carries_a_remedy() {
    for check in showcase().checks.iter().filter(|c| SHOWCASE_IDS.contains(&c.id.as_str())) {
        assert!(check.utilization.is_finite() && check.utilization >= 0.0, "{}: {}", check.id, check.utilization);
        assert!(!check.explanation.en.is_empty() && !check.explanation.de.is_empty(), "{}", check.id);
        if check.status == CheckStatus::Fail {
            assert!(!check.remedies.is_empty(), "{} fails without a remedy", check.id);
        }
    }
}

#[test]
fn unverified_clause_values_block_a_compliant_verdict() {
    let report = showcase();
    assert!(report.unverified().count() > 0);
    assert!(!report.complies());
    for id in ["en1993.1-3.5.5.dist.cf-1", "en1993.1-6.8.5.x.silo-1", "en1993.5.5.2.m.pile-1"] {
        assert!(find(&report, id).ndps().iter().all(|n| n.starts_with("ndp.en1993.")), "{id}");
    }
}

#[test]
fn default_subjects_emit_no_special_part_check() {
    for doc in [En1993Snapshot::compliant_heb240_frame(), En1993Snapshot::noncompliant_overloaded_frame()] {
        for check in check_full_steel_structure(&doc).checks {
            assert!(!NEW_ONLY_PREFIXES.iter().any(|p| check.id.starts_with(p)), "unexpected {}", check.id);
        }
    }
}

#[test]
fn brittle_fracture_uses_the_member_temperature_and_table_2_1() {
    let report = showcase();
    close(find(&report, "en1993.1-10.t.member-b1").utilization, 17.0 / 55.0, 1e-9, "S355 J2 at -20 degC");
    assert_eq!(find(&report, "en1993.1-10.t.member-ss").status, CheckStatus::UnverifiedBasis, "stainless steel is not listed in Table 2.1");
}

#[test]
fn tank_course_and_web_shear_match_hand_formulas() {
    let report = showcase();
    close(find(&report, "en1993.4-2.6.silo-1").utilization, (1000.0 * 9.81 * 4.0 * 3.0 / 235.0e6) / 0.008, 1e-9, "tank course");
    let lambda_w: f64 = 0.346 * 150.0 / 3.0 * (350.0_f64 / 210000.0).sqrt();
    assert!(lambda_w <= 0.83);
    close(find(&report, "en1993.1-3.6.1.5.cf-1").utilization, 6000.0 / (150.0 * 3.0 * 0.58 * 350.0), 1e-9, "cold-formed web shear");
}

#[test]
fn cold_formed_axial_bending_adds_the_two_utilisations() {
    let report = showcase();
    let axial = find(&report, "en1993.1-3.cf.cf-1").utilization;
    close(find(&report, "en1993.1-3.6.1.9.cf-1").utilization, axial + 800.0 / 3000.0, 1e-9, "N_Ed/N_c,Rd + M_Ed/M_c,Rd");
}

#[test]
fn cold_formed_web_crippling_bending_and_restraint_follow_the_clause_functions() {
    use crate::clauses::cold_formed::*;
    let report = showcase();
    let (alpha, la) = web_crippling_alpha(2, 50.0);
    let rw = web_crippling_rd(alpha, 3.0, 350.0, 210000.0, 4.0, la, 90.0, 1.0);
    let u7 = find(&report, "en1993.1-3.6.1.7.cf-1").utilization;
    assert!(u7 * rw / 4000.0 >= 1.0 - 1e-12, "gamma_M1 applies to R_w,Rd");
    close(find(&report, "en1993.1-3.6.1.11.cf-1").utilization, bending_crippling_utilisation(800.0, 3000.0, 4000.0, 4000.0 / u7), 1e-9, "M + F");
    let c_d = c_d_series(4000.0, c_d_web_bending(210000.0, 3.0, 150.0));
    close(find(&report, "en1993.1-3.10.1.5.cf-1").utilization, 1000.0 / c_d, 1e-9, "C_D");
}

#[test]
fn v906_the_thin_shell_checks_name_their_scope_of_one_twentieth() {
    let report = showcase();
    let gate = find(&report, "en1993.1-6.8.thin.silo-1");
    close(gate.computed.value, 8.0 / 3000.0, 1e-9, "t/r");
    assert_eq!((gate.status, gate.utilization), (CheckStatus::Info, 0.0));
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.silo_shells.iter_mut().find(|s| s.id == "silo-1").expect("silo row").thickness = 0.3;
    let report = check_full_steel_structure(&doc);
    let thick = find(&report, "en1993.1-6.8.thin.silo-1");
    assert_eq!(thick.status, CheckStatus::UnverifiedBasis);
    assert_eq!(thick.remedies.len(), 1);
    assert!(report.checks.iter().filter(|c| c.id.starts_with("en1993.1-6.") && c.id.ends_with(".silo-1")).all(|c| c.status != CheckStatus::Pass), "no shell check passes outside the scope");
}

#[test]
fn v903_v904_v905_special_part_checks_run_for_their_subjects() {
    let report = showcase();
    for id in ["en1993.1-7.lateral.pp-1", "en1993.5.5.2.m.pile-1", "en1993.5.5.2.v.pile-1", "en1993.5.5.2.il.pile-1", "en1993.4-3.5.t.pipe-1", "en1993.4-3.5.vm.pipe-1", "en1993.4-3.5.pcr.pipe-1"] {
        assert!(find(&report, id).utilization.is_finite(), "{id}");
    }
}

#[test]
fn v902_high_strength_bending_runs_for_materials_from_s460() {
    let mut doc = En1993Snapshot::compliant_heb240_frame();
    assert!(!check_full_steel_structure(&doc).checks.iter().any(|c| c.id.starts_with("en1993.1-12.hss.")));
    doc.materials[0].fy = 460.0e6;
    doc.materials[0].fu = 550.0e6;
    assert!(check_full_steel_structure(&doc).checks.iter().any(|c| c.id == "en1993.1-12.hss.member-b1"));
}

#[test]
fn sheet_pile_corrosion_uses_the_interpolated_loss_of_both_faces() {
    let report = showcase();
    let t_net: f64 = 12.0 - 2.0 * 1.5;
    close(find(&report, "en1993.5.5.2.il.pile-1").utilization, 400.0 / (0.8 * 355.0 * t_net / 3.0_f64.sqrt()), 1e-9, "interlock shear");
}

#[test]
fn the_ordered_fold_of_units_equals_the_full_evaluation_for_the_showcase() {
    let doc = En1993Snapshot::special_parts_showcase();
    assert_eq!(evaluate_units::<En1993Units>(&doc), check_full_steel_structure(&doc));
}

#[test]
fn every_unit_declares_the_reads_of_the_special_part_checks() {
    let doc = En1993Snapshot::special_parts_showcase();
    assert_eq!(undeclared_reads(&<En1993Units as UnitSource>::units(&doc), &doc), Vec::<String>::new());
}

#[test]
fn storey_checks_follow_the_hand_formulas_of_en_1993_1_1_section_5() {
    let report = showcase();
    let alpha = find(&report, "en1993.1-1.5.2.alpha.storey-1");
    close(alpha.utilization, 10.0 / 100.0, 1e-9, "alpha_cr 100 gives 10/100");
    assert_eq!(alpha.status, CheckStatus::UnverifiedBasis, "Eq. 5.2 alone cannot prove its validity conditions");
    let phi = 0.005 * (0.5_f64 * 1.5).sqrt();
    let sway = find(&report, "en1993.1-1.5.3.2.sway.storey-1");
    assert_eq!(sway.status, CheckStatus::Info);
    close(sway.computed.value, phi * 4.0e5, 1e-9, "equivalent horizontal force");
    assert!(sway.explanation.en.contains("0.00433") && sway.explanation.de.contains("0,00433"));
}

#[test]
fn a_soft_storey_fails_with_drift_and_load_remedies_and_bracing_is_checked() {
    let mut doc = En1993Snapshot::special_parts_showcase();
    let storey = &mut doc.storeys[0];
    storey.drift = 0.1;
    storey.bracing_load = 1.0e6;
    storey.bracing_length = 6.0;
    storey.bracing_deflection = 0.02;
    let report = check_full_steel_structure(&doc);
    let alpha = find(&report, "en1993.1-1.5.2.alpha.storey-1");
    assert_eq!(alpha.status, CheckStatus::Fail);
    close(alpha.utilization, 10.0 / 2.0, 1e-9, "alpha_cr 2 gives 10/2");
    assert_eq!(alpha.remedies.len(), 2);
    let bracing = find(&report, "en1993.1-1.5.3.3.bracing.storey-1");
    close(bracing.utilization, 0.02 / (6.0 / 500.0), 1e-9, "bracing deflection against L/500");
    assert_eq!(bracing.status, CheckStatus::Fail);
}

#[test]
fn a_storey_without_a_frame_model_needs_the_limit_of_its_analysis_type() {
    for (drift, plastic, limit, alpha_cr) in [(0.04, 0, 10.0, 5.0), (0.016, 0, 10.0, 12.5), (0.016, 1, 15.0, 12.5), (0.0125, 1, 15.0, 16.0)] {
        let mut doc = En1993Snapshot::special_parts_showcase();
        (doc.storeys[0].drift, doc.storeys[0].plastic_analysis) = (drift, plastic);
        let report = check_full_steel_structure(&doc);
        let check = find(&report, "en1993.1-1.5.2.alpha.storey-1");
        close(check.utilization, limit / alpha_cr, 1e-9, "Eq. 5.1 of 5.2.1(3)");
        assert_eq!(check.status, if alpha_cr >= limit { CheckStatus::UnverifiedBasis } else { CheckStatus::Fail });
        assert_eq!(check.explanation.en.contains("First-order analysis alone is not sufficient"), alpha_cr < limit);
    }
}

#[test]
fn storey_rows_alone_are_a_subject_and_default_frames_have_no_storey_check() {
    let doc = En1993Snapshot { members: Vec::new(), joints: Vec::new(), ..En1993Snapshot::special_parts_showcase() };
    assert!(check_full_steel_structure(&doc).checks.iter().any(|c| c.id.starts_with("en1993.1-1.5.2.alpha.")));
    for doc in [En1993Snapshot::compliant_heb240_frame(), En1993Snapshot::noncompliant_overloaded_frame()] {
        assert!(!check_full_steel_structure(&doc).checks.iter().any(|c| c.id.contains(".5.2.alpha.")));
    }
}

#[test]
fn restraint_mcr_by_finite_elements_matches_the_independent_galerkin_oracle() {
    let report = showcase();
    let check = find(&report, "en1993.1-1.6.3.2.mcrfe.restraint-1");
    close(check.utilization, 0.33349531573886737, 1.5e-2, "M_Ed/M_b,Rd with the FE M_cr of a UDL on a fork-fork HEB 240 over 4 m and W_pl,y of the class 1 section");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "the resisting-modulus rule is cited as an unverified registry entry");
    assert!(check.explanation.en.contains("finite elements") && check.explanation.de.contains("Finiten-Elementen"));
}

#[test]
fn a_load_on_the_top_flange_lowers_mcr_and_fails_with_a_spring_and_a_moment_remedy() {
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.restraints[0].load_height = 0.12;
    doc.restraints[0].design_moment = 300_000.0;
    let report = check_full_steel_structure(&doc);
    let check = find(&report, "en1993.1-1.6.3.2.mcrfe.restraint-1");
    close(check.utilization, 1.057569338227297, 2e-2, "top flange loading");
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(check.remedies.len(), 2);
}

#[test]
fn the_general_method_equals_the_lateral_torsional_check_for_pure_bending() {
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.restraints[0].general_method = 1;
    let report = check_full_steel_structure(&doc);
    close(find(&report, "en1993.1-1.6.3.4.general.restraint-1").utilization, find(&report, "en1993.1-1.6.3.2.mcrfe.restraint-1").utilization, 1e-6, "general method and 6.3.2.2 for N_Ed = 0");
}

#[test]
fn the_stable_length_next_to_a_plastic_hinge_follows_equation_6_67() {
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.restraints[0].hinge_to_restraint = 14.0;
    let report = check_full_steel_structure(&doc);
    let check = find(&report, "en1993.1-1.6.3.5.lm.restraint-1");
    close(check.utilization, 14000.0 / 10683.027469147002, 1e-3, "L_m of HEB 240 with C_1 = 2.55 (psi = -1), i_z = 60.8 mm");
    assert_eq!(check.status, CheckStatus::Fail);
}

#[test]
fn the_battened_chord_force_matches_the_independent_oracle() {
    let report = showcase();
    let check = find(&report, "en1993.1-1.6.4.chord.built-up-1");
    close(check.utilization, 0.13909696811377642, 1e-9, "N_ch,Ed / N_b,Rd of the battened showcase member");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    close(check.computed.value, 226755.4080169035, 1e-9, "chord design force");
}

#[test]
fn an_unstable_built_up_member_is_reported_and_closely_spaced_members_obey_table_6_9() {
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.built_up_members[0].design_axial = 5.0e7;
    let unstable = check_full_steel_structure(&doc);
    assert_eq!(find(&unstable, "en1993.1-1.6.4.chord.built-up-1").status, CheckStatus::Fail);
    let mut doc = En1993Snapshot::special_parts_showcase();
    let row = &mut doc.built_up_members[0];
    row.kind = semio_s_artifact_norm_en1993_model::BuiltUpKind::Closely;
    row.min_radius = 0.04;
    row.chain_spacing = 0.9;
    row.back_to_back = 1;
    let report = check_full_steel_structure(&doc);
    close(find(&report, "en1993.1-1.6.4.4.spacing.built-up-1").utilization, 0.9 / (15.0 * 0.04), 1e-12, "Table 6.9 angles back to back");
    assert!(report.checks.iter().all(|c| c.id != "en1993.1-1.6.4.chord.built-up-1"));
}

#[test]
fn the_eccentric_weld_group_follows_the_elastic_vector_method() {
    let report = showcase();
    let check = find(&report, "en1993.1-8.4.5.group.weld-group-1");
    close(check.utilization, 0.6840739159312241, 1e-9, "F_w,Ed / F_w,Rd of two 200 mm lines at 100 mm, e = 150 mm");
    close(check.computed.value, 860.113898485164, 1e-9, "resultant force per length in N/mm");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.weld_groups[0].eccentricity = 0.4;
    let failing = check_full_steel_structure(&doc);
    let check = find(&failing, "en1993.1-8.4.5.group.weld-group-1");
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(check.remedies.len(), 2);
}

#[test]
fn parametric_section_properties_match_the_polygon_oracle_and_the_catalogue_row() {
    let report = showcase();
    let check = find(&report, "en1993.sections.param.param-1");
    close(check.computed.value, 0.7169811320754717 * 0.05, 1e-9, "largest deviation (area, root radii)");
    assert_eq!(check.status, CheckStatus::Info);
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.parametric_sections[0].flange_thickness = 0.012;
    let failing = check_full_steel_structure(&doc);
    let check = find(&failing, "en1993.sections.param.param-1");
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(check.remedies.len(), 1);
}

#[test]
fn the_rhs_gap_joint_matches_the_independent_formulas_and_flags_the_validity_range() {
    let report = showcase();
    let check = find(&report, "en1993.1-8.7.4.gap.hollow-1");
    close(check.utilization, 0.11492077502989248, 1e-9, "chord face failure governs the showcase K joint");
    assert!(check.explanation.en.contains("inside the validity range"));
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.hollow_joints[0].gap = 0.2;
    doc.hollow_joints[0].brace1_force = 600000.0;
    let failing = check_full_steel_structure(&doc);
    let check = find(&failing, "en1993.1-8.7.4.gap.hollow-1");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.explanation.en.contains("OUTSIDE the validity range"));
    assert_eq!(check.remedies.iter().filter(|r| r.applicable).count(), 2, "{:?}", check.remedies);
}

#[test]
fn the_fixed_base_portal_eigenvalue_replaces_the_horne_formula_and_matches_the_blessed_cases() {
    use crate::clauses::global::{alpha_cr_portal_fixed, horne_excess};
    for (ib, horne, eigen) in [(8e-4, 11.70, 9.97), (6e-5, 7.19, 6.39)] {
        let got = alpha_cr_portal_fixed(210e9, 8e-5, ib, 4.0, 6.0, 1.0e6).unwrap();
        close(got, eigen, 2e-2, "closed-form sway eigenvalue against the blessed scipy and PyNite P-Delta value");
        assert!(horne_excess(horne, got) > 0.05, "Eq. 5.2 overshoots the eigenvalue of the portal by more than 5 %");
    }
}

fn frame_report() -> CheckReport {
    check_full_steel_structure(&En1993Snapshot::frame_portal_showcase())
}

#[test]
fn the_frame_model_check_reports_the_kernel_eigenvalue_and_the_required_analysis() {
    let doc = En1993Snapshot::frame_portal_showcase();
    let report = frame_report();
    let check = find(&report, "en1993.1-1.5.2.frame.bar-1");
    let alpha = crate::frame_eigen::alpha_cr(&doc).unwrap();
    close(check.utilization, 10.0 / alpha, 1e-9, "utilisation is the elastic limit of Eq. 5.1 over the computed alpha_cr");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "the bounds of alpha_cr are unverified");
    assert!(check.explanation.en.contains("Kernel eigenvalue of 4 nodes and 3 bars") && check.explanation.de.contains("Kern-Eigenwert mit 4 Knoten und 3 Stäben"));
}

#[test]
fn semi_rigid_beam_ends_take_the_secant_stiffness_of_the_end_plate_joint_of_their_member() {
    let mut doc = En1993Snapshot::frame_portal_showcase();
    let mut joint = En1993Snapshot::special_parts_showcase().joints.into_iter().find(|j| j.kind == semio_s_artifact_norm_en1993_model::JointKind::EndPlate).unwrap();
    joint.member_id = doc.frame_bars[1].member_id.clone();
    doc.joints.push(joint.clone());
    let secant = crate::joint_secant(&doc, &joint).expect("end plate joint has a component result");
    let summary = crate::joint_row_summary(&doc, &joint.id).unwrap();
    assert!(secant > 0.0 && secant <= summary.s_ini * (1.0 + 1e-12), "S_j = S_j,ini/mu never exceeds S_j,ini");
    let rigid = crate::frame_eigen::alpha_cr(&doc).unwrap();
    for bar in [1_usize] {
        doc.frame_bars[bar].release_start = semio_s_artifact_norm_en1993_model::FrameBarRelease::Pinned;
        doc.frame_bars[bar].release_end = semio_s_artifact_norm_en1993_model::FrameBarRelease::Pinned;
    }
    let pinned = crate::frame_eigen::alpha_cr(&doc).unwrap();
    for bar in [1_usize] {
        doc.frame_bars[bar].release_start = semio_s_artifact_norm_en1993_model::FrameBarRelease::SemiRigid;
        doc.frame_bars[bar].release_end = semio_s_artifact_norm_en1993_model::FrameBarRelease::SemiRigid;
    }
    let semi = crate::joint_frame::alpha_cr(&doc).unwrap();
    assert!(pinned < semi && semi <= rigid * (1.0 + 1e-6), "{pinned} < {semi} <= {rigid}");
    assert!(crate::frame_eigen::alpha_cr(&doc).is_err(), "without the joint stiffness a semi-rigid end is refused");
}

#[test]
fn a_slender_frame_fails_with_a_load_remedy_and_a_mechanism_fails() {
    let mut doc = En1993Snapshot::frame_portal_showcase();
    doc.frame_nodes.iter_mut().for_each(|n| n.load_z *= 20.0);
    let report = check_full_steel_structure(&doc);
    let check = find(&report, "en1993.1-1.5.2.frame.bar-1");
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(check.remedies.len(), 1);
    doc.frame_nodes.iter_mut().for_each(|n| n.support = semio_s_artifact_norm_en1993_model::FrameNodeSupport::Free);
    let mechanism = check_full_steel_structure(&doc);
    let check = find(&mechanism, "en1993.1-1.5.2.frame.bar-1");
    assert!(check.status == CheckStatus::Fail && !check.remedies.is_empty(), "{check:?}");
}

#[test]
fn the_storey_check_uses_the_frame_eigenvalue_and_the_frame_units_fold_to_the_full_evaluation() {
    let mut doc = En1993Snapshot::frame_portal_showcase();
    doc.storeys = En1993Snapshot::special_parts_showcase().storeys;
    let report = check_full_steel_structure(&doc);
    let frame = find(&report, "en1993.1-1.5.2.frame.bar-1").utilization;
    close(find(&report, "en1993.1-1.5.2.alpha.storey-1").utilization, frame, 1e-9, "storey alpha_cr is the frame sway eigenvalue");
    assert_eq!(evaluate_units::<En1993Units>(&doc), report);
    assert_eq!(undeclared_reads(&<En1993Units as UnitSource>::units(&doc), &doc), Vec::<String>::new());
}

#[test]
fn a_sway_sensitive_frame_gets_second_order_rows_with_the_imperfections_of_5_3_2() {
    let mut doc = En1993Snapshot::frame_portal_showcase();
    doc.frame_nodes.iter_mut().for_each(|n| n.load_z *= 6.0);
    let alpha = crate::frame_eigen::alpha_cr(&doc).unwrap();
    assert!(alpha < 10.0 && alpha > 3.0, "alpha_cr {alpha}");
    let report = check_full_steel_structure(&doc);
    for bar in ["bar-1", "bar-2", "bar-3"] {
        let check = find(&report, &format!("en1993.1-1.5.2.second-order.{bar}"));
        assert!(check.explanation.en.contains("5.2.2(3)c") && check.explanation.en.contains("sway imperfection φ=") && check.explanation.de.contains("Schiefstellung φ="));
    }
    let check = find(&report, "en1993.1-1.5.2.frame.bar-1");
    assert_eq!(check.status, CheckStatus::Info, "the second-order checks of the bars decide");
    close(check.computed.value, alpha, 1e-9, "the informative row reports alpha_cr");
    assert!(check.explanation.en.contains("second-order checks of the bars decide") && check.explanation.de.contains("Nachweise der Stäbe nach Theorie II. Ordnung"));
    assert_eq!(evaluate_units::<En1993Units>(&doc), report, "the anchor unit carries the rows of every bar");
    let mut storeyed = doc.clone();
    storeyed.storeys = En1993Snapshot::special_parts_showcase().storeys;
    assert_eq!(find(&check_full_steel_structure(&storeyed), "en1993.1-1.5.2.alpha.storey-1").status, CheckStatus::Info);
    storeyed.storeys[0].plastic_analysis = 1;
    let strict = check_full_steel_structure(&storeyed);
    assert_eq!(find(&strict, "en1993.1-1.5.2.alpha.storey-1").status, CheckStatus::Fail);
    let imperfect = find(&report, "en1993.1-1.5.2.second-order.bar-1").utilization;
    let plain = crate::frame_eigen::solve_second_order(&doc).unwrap();
    assert!(plain.bar("bar-1").unwrap().second.m > 0.0 && imperfect > 0.0);
    assert!(report.checks.iter().filter(|c| c.id.starts_with("en1993.1-1.5.2.member.")).all(|c| c.explanation.en.contains("5.2.2(3)b") && c.explanation.en.contains("6.3.3")));
}

#[test]
fn the_frame_units_declare_the_frame_actions_they_read() {
    let doc = En1993Snapshot::frame_cases_showcase();
    let units: Vec<_> = <En1993Units as UnitSource>::units(&doc).into_iter().filter(|u| format!("{:?}", u.id).contains("frameBars")).collect();
    assert!(!units.is_empty());
    assert_eq!(undeclared_reads(&units, &doc), Vec::<String>::new());
}

/// 📖️ Every unit declares the document-wide choices it reads, and the joints and bolt rows behind frame-derived forces, so no edit leaves an old row or an old frame solution behind.
#[test]
fn every_unit_declares_the_document_choices_and_the_joint_stiffness_it_reads() {
    use semio_s_artifact_norm_en1993_model::{FrameBarRelease, JointKind};
    use semio_s_plugin_norm_compliance::{AnnexChoice, ReliabilityClass};
    let special = En1993Snapshot::special_parts_showcase();
    let mut framed = En1993Snapshot::frame_cases_showcase();
    let mut joint = special.joints.iter().find(|j| j.kind == JointKind::EndPlate).expect("end plate joint").clone();
    joint.member_id = framed.frame_bars[1].member_id.clone();
    framed.joint_rows.extend(special.joint_rows.iter().filter(|r| r.joint_id == joint.id).cloned());
    framed.joints.push(joint);
    (framed.frame_bars[1].release_start, framed.frame_bars[1].release_end) = (FrameBarRelease::SemiRigid, FrameBarRelease::SemiRigid);
    let (mut undeclared, mut moved) = (BTreeSet::new(), BTreeSet::new());
    for document in [special, framed] {
        let plate = document.joints.iter().position(|j| j.kind == JointKind::EndPlate).expect("end plate joint");
        let edited = |edit: &dyn Fn(&mut En1993Snapshot)| {
            let mut changed = document.clone();
            edit(&mut changed);
            changed
        };
        let changes = [
            ("annex", "annex".to_owned(), edited(&|d| d.annex = AnnexChoice::En)),
            ("annex", "annex".to_owned(), edited(&|d| d.annex = AnnexChoice::De)),
            ("reliabilityClass", "reliabilityClass".to_owned(), edited(&|d| d.reliability_class = ReliabilityClass::RC1)),
            ("reliabilityClass", "reliabilityClass".to_owned(), edited(&|d| d.reliability_class = ReliabilityClass::RC3)),
            ("joints", format!("joints.{plate}"), edited(&|d| d.joints[plate].column_web_thickness *= 0.5)),
            ("jointRows", "jointRows".to_owned(), edited(&|d| d.joint_rows.iter_mut().for_each(|r| r.bolt_to_web *= 1.5))),
        ];
        for unit in <En1993Units as UnitSource>::units(&document) {
            let rows = unit.execute(&document);
            for (name, path, changed) in &changes {
                if unit.execute(changed) != rows {
                    moved.insert(format!("{} {name}", unit.id.0));
                    if !unit.reads.covers(path) {
                        undeclared.insert(format!("{} reads {path}", unit.id.0));
                    }
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "{undeclared:#?}");
    for expected in ["annex", "reliabilityClass", "joints", "jointRows"] {
        assert!(moved.contains(&format!("members:member-b1 {expected}")), "{expected}: {moved:#?}");
    }
}

#[test]
fn a_frame_with_plastic_analysis_needs_fifteen_and_gets_the_second_order_rows_below_it() {
    let mut doc = En1993Snapshot::frame_portal_showcase();
    let stiff = crate::frame_eigen::alpha_cr(&doc).unwrap();
    doc.frame_nodes.iter_mut().for_each(|n| n.load_z *= stiff / 12.0);
    let alpha = crate::frame_eigen::alpha_cr(&doc).unwrap();
    assert!(alpha > 10.0 && alpha < 15.0, "alpha_cr {alpha}");
    let elastic = check_full_steel_structure(&doc);
    close(find(&elastic, "en1993.1-1.5.2.frame.bar-1").utilization, 10.0 / alpha, 1e-9, "elastic limit");
    assert!(!elastic.checks.iter().any(|c| c.id.contains("1.5.2.second-order")));
    let member = doc.frame_bars[1].member_id.clone();
    doc.members.iter_mut().find(|m| m.id == member).unwrap().analysis = semio_s_artifact_norm_en1993_model::AnalysisKind::Plastic;
    let plastic = check_full_steel_structure(&doc);
    let check = find(&plastic, "en1993.1-1.5.2.frame.bar-1");
    close(check.utilization, 15.0 / alpha, 1e-9, "plastic limit");
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(plastic.checks.iter().filter(|c| c.id.contains("1.5.2.second-order")).count(), 3);
}

#[test]
fn the_lateral_pressure_row_is_k_p_b_squared_over_t_squared() {
    let report = check_full_steel_structure(&En1993Snapshot::special_parts_showcase());
    let check = find(&report, "en1993.1-7.lateral.pp-1");
    close(check.computed.value, 0.5 * 0.02 * 600.0_f64.powi(2) / 12.0_f64.powi(2) * 1e6, 1e-9, "sigma = k p b^2/t^2 of 25 MPa");
    assert!(check.explanation.en.contains("not verified") && check.explanation.de.contains("ungeprüft"));
}

#[test]
fn the_stiffener_torsion_row_takes_it_ip_and_iw_from_the_outline() {
    let report = check_full_steel_structure(&En1993Snapshot::special_parts_showcase());
    let check = find(&report, "en1993.1-5.9.2.pp-1");
    assert!(check.explanation.en.contains("finite elements on the solid outline") && check.explanation.en.contains("I_w="));
    let mut doc = En1993Snapshot::special_parts_showcase();
    doc.plated_panels[0].stiffener_shape = semio_s_artifact_norm_en1993_model::StiffenerShape::None;
    assert!(check_full_steel_structure(&doc).checks.iter().all(|c| c.id != "en1993.1-5.9.2.pp-1"));
}

#[test]
fn the_rainflow_history_is_counted_into_the_damage_blocks() {
    let report = check_full_steel_structure(&semio_s_artifact_norm_en1993_showcase::full_showcase());
    let check = find(&report, "en1993.1-9.fat.fat-rf");
    assert!(check.explanation.en.contains("7 rainflow blocks of 11 history points"), "{}", check.explanation.en);
    let blocks = crate::clauses::fatigue_fire::rainflow(&[0.0, 80.0, 10.0, 60.0, 20.0, 70.0, 0.0, 90.0, 30.0, 50.0, 0.0]);
    let mut sorted = blocks.clone();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    assert_eq!(sorted, vec![(20.0, 1.0), (40.0, 1.0), (60.0, 1.0), (80.0, 0.5), (80.0, 0.5), (90.0, 0.5), (90.0, 0.5)]);
}

#[test]
fn the_hybrid_girder_is_classified_with_the_web_strength() {
    let report = check_full_steel_structure(&semio_s_artifact_norm_en1993_showcase::full_showcase());
    let check = find(&report, "en1993.1-1.5.5.hybrid.member-hybrid");
    assert!(check.explanation.en.contains("f_y,w=355") && check.explanation.en.contains("f_y,f=460"));
}

#[test]
fn the_bimoment_row_adds_the_warping_stress_to_the_bending_stress() {
    let report = check_full_steel_structure(&semio_s_artifact_norm_en1993_showcase::full_showcase());
    let check = report.checks.iter().find(|c| c.id.starts_with("en1993.6.2.7.w.")).expect("bimoment row");
    assert!(check.explanation.en.contains("B_Ed,max") && check.explanation.en.contains("not verified against the print"));
}

#[test]
fn the_warping_support_of_the_member_changes_the_bimoment_row() {
    let mut doc = semio_s_artifact_norm_en1993_showcase::full_showcase();
    let utilisation = |doc: &En1993Snapshot| check_full_steel_structure(doc).checks.iter().find(|c| c.id.starts_with("en1993.6.2.7.w.") && c.subject.entity_id == "member-torsion").map(|c| c.utilization).expect("bimoment row");
    let fixed = utilisation(&doc);
    doc.members.iter_mut().find(|m| m.id == "member-torsion").expect("member").warping_support = semio_s_artifact_norm_en1993_model::WarpingSupport::Cantilever;
    let cantilever = utilisation(&doc);
    doc.members.iter_mut().find(|m| m.id == "member-torsion").expect("member").warping_support = semio_s_artifact_norm_en1993_model::WarpingSupport::Fork;
    let fork = utilisation(&doc);
    assert!(fixed != fork && cantilever != fork && cantilever > fork, "fixed {fixed}, cantilever {cantilever}, fork {fork}");
}

#[test]
fn the_compression_zone_check_takes_the_least_of_web_compression_panel_shear_and_beam_resistance() {
    let doc = En1993Snapshot::special_parts_showcase();
    let joint = doc.joints.iter().find(|j| j.kind == semio_s_artifact_norm_en1993_model::JointKind::EndPlate && j.moment_demand != 0.0).expect("end plate joint with a design moment");
    let summary = crate::joint_row_summary(&doc, &joint.id).unwrap();
    close(summary.beam_compression, joint.beam_moment_resistance * 1e3 / (joint.compression_lever * 1e3), 1e-12, "F_c,fb,Rd = M_c,Rd/(h - t_fb)");
    close(summary.compression_cap, summary.column_web_compression.min(summary.panel_shear).min(summary.beam_compression), 1e-12, "cap is the least compression component");
    let report = check_full_steel_structure(&doc);
    let check = find(&report, &format!("en1993.1-8.6.2.comp.{}", joint.id));
    close(check.utilization, joint.moment_demand.abs() * 1e3 / (summary.z * 1e3) / summary.compression_cap, 1e-9, "F_c,Ed = M_j,Ed/z over the cap");
    close(find(&report, "en1993.1-8.6.2.row.row-1").utilization, 0.77363079437377, 1e-6, "independent oracle: F_tr,Ed = 205.1 kN over min(column flange, end plate, column web) = 265.2 kN");
    close(find(&report, "en1993.1-8.6.2.row.row-2").utilization, 0.4261645205053071, 1e-6, "independent oracle: F_tr,Ed = 136.8 kN over the column flange in bending 320.9 kN (T-stub mode 2)");
    close(check.utilization, 0.8535036680184495, 1e-6, "independent oracle: F_c,Ed = 347.7 kN over the beam flange and web in compression F_c,fb,Rd = 407.4 kN");
    close(summary.beam_compression, 407407.4074074074, 1e-9, "F_c,fb,Rd = 110 kNm / 270 mm");
    assert!(check.explanation.en.contains("governing") && check.explanation.de.contains("maßgebend"));
}

#[test]
fn the_plastic_analysis_gate_needs_class_1_a_restraint_at_the_hinge_and_the_stable_length() {
    let mut doc = En1993Snapshot::special_parts_showcase();
    let member = doc.restraints[0].member_id.clone();
    doc.members.iter_mut().find(|m| m.id == member).unwrap().analysis = semio_s_artifact_norm_en1993_model::AnalysisKind::Plastic;
    doc.restraints[0].hinge_to_restraint = 0.0;
    let id = format!("en1993.5.6.plastic.{member}");
    assert_eq!(find(&check_full_steel_structure(&doc), &id).status, CheckStatus::UnverifiedBasis, "no hinge distance, no verdict");
    doc.restraints[0].hinge_to_restraint = 14.0;
    let report = check_full_steel_structure(&doc);
    let gate = find(&report, &id);
    assert!(gate.utilization >= 14000.0 / 10683.027469147002 * (1.0 - 1e-3), "the stable length 6.3.5.3 governs: {}", gate.utilization);
    assert_eq!(gate.status, CheckStatus::Fail);
    assert_eq!(gate.remedies.len(), 1);
    doc.members.iter_mut().find(|m| m.id == member).unwrap().analysis = semio_s_artifact_norm_en1993_model::AnalysisKind::Elastic;
    assert!(check_full_steel_structure(&doc).checks.iter().all(|c| c.id != id), "elastic analysis has no plastic gate");
}

#[test]
fn w3_a_thin_beam_web_governs_the_row_and_the_independent_kernel_value_is_reproduced() {
    use crate::clauses::joint_components::{ft_wb_rd, RowComponent};
    let mut doc = En1993Snapshot::special_parts_showcase();
    let joint_id = doc.joints.iter().find(|j| j.kind == semio_s_artifact_norm_en1993_model::JointKind::EndPlate && j.moment_demand != 0.0).expect("end plate joint").id.clone();
    let before = crate::joint_row_summary(&doc, &joint_id).unwrap();
    assert!(before.component_forces.iter().all(|f| f[3].is_infinite()), "beam web not given: no fourth component");
    let joint = doc.joints.iter_mut().find(|j| j.id == joint_id).unwrap();
    joint.beam_web_thickness = 0.0025;
    joint.beam_web_fy = 355.0e6;
    let after = crate::joint_row_summary(&doc, &joint_id).unwrap();
    for (row, forces) in after.component_forces.iter().enumerate() {
        let b_eff = forces[3] * 1.0 / (2.5 * 355.0);
        close(ft_wb_rd(b_eff, 2.5, 355.0, 1.0), forces[3], 1e-12, "F_t,wb,Rd = b_eff t_wb f_y,wb / gamma_M0");
        assert!(forces[3] <= forces[0].max(forces[1]).max(forces[2]) || after.governing[row] == RowComponent::BeamWebTension);
        assert!(after.row_forces[row] <= forces[3] + 1e-6, "the plastic row force never exceeds the beam web in tension");
    }
    assert!(after.governing.contains(&RowComponent::BeamWebTension));
    let report = check_full_steel_structure(&doc);
    assert!(find(&report, "en1993.1-8.6.2.row.row-1").utilization > 0.77363079437377);
}

#[test]
fn a_stainless_member_without_a_positive_resistance_fails_with_the_reason() {
    let base = En1993Snapshot::special_parts_showcase();
    let member = base.members.iter().find(|m| m.id == "member-ss").expect("stainless member").clone();
    let id = "en1993.1-4.5.5.member-ss";
    let edits: [(&str, fn(&mut En1993Snapshot, &str, &str)); 8] = [
        ("fy 0", |d, _, m| d.materials.iter_mut().filter(|r| r.id == m).for_each(|r| r.fy = 0.0)),
        ("fy negative", |d, _, m| d.materials.iter_mut().filter(|r| r.id == m).for_each(|r| r.fy = -220.0e6)),
        ("area 0", |d, s, _| d.sections.iter_mut().filter(|r| r.id == s).for_each(|r| r.area = 0.0)),
        ("area negative", |d, s, _| d.sections.iter_mut().filter(|r| r.id == s).for_each(|r| r.area = -1.0e-3)),
        ("area below the lost strips", |d, s, _| d.sections.iter_mut().filter(|r| r.id == s).for_each(|r| (r.area, r.b, r.tf) = (1.0e-6, 2.0, 0.002))),
        ("inertia 0", |d, s, _| d.sections.iter_mut().filter(|r| r.id == s).for_each(|r| r.iz = 0.0)),
        ("inertia negative", |d, s, _| d.sections.iter_mut().filter(|r| r.id == s).for_each(|r| r.iz = -1.0e-6)),
        ("modulus negative", |d, s, _| d.sections.iter_mut().filter(|r| r.id == s).for_each(|r| r.w_el_y = -1.0e-4)),
    ];
    for (name, edit) in edits {
        for bending_only in [false, true] {
            let mut document = base.clone();
            edit(&mut document, &member.section_id, &member.material_id);
            if bending_only {
                document.member_actions.iter_mut().filter(|a| a.member_id == member.id).for_each(|a| a.action.n = 0.0);
            }
            let report = check_full_steel_structure(&document);
            let check = find(&report, id);
            assert_eq!(check.status, CheckStatus::Fail, "{name}");
            assert!(check.explanation.en.contains("no positive resistance") && check.explanation.de.contains("keine positive Tragfähigkeit"), "{name}: {}", check.explanation.en);
            assert!(!check.remedies.is_empty(), "{name}");
        }
    }
}

#[test]
fn a_weld_without_length_strength_or_throat_fails_and_the_search_for_a_throat_ends() {
    let mut base = En1993Snapshot::compliant_heb240_frame();
    let joint = &mut base.joints[0];
    joint.kind = semio_s_artifact_norm_en1993_model::JointKind::Welded;
    (joint.weld_throat, joint.weld_length, joint.weld_fu) = (0.005, 0.2, 490.0e6);
    (joint.weld_force_longitudinal, joint.weld_force_transverse) = (4.0e5, 3.0e5);
    let rows = [format!("en1993.1-8.4.5.simplified.{}", joint.id), format!("en1993.1-8.4.5.directional.{}", joint.id)];
    let throat = |report: &CheckReport, id: &str| find(report, id).remedies.iter().any(|r| r.target.path.ends_with("].weldThroat"));
    for (throat_m, length, fu, solvable) in [(0.005, 0.2, 490.0e6, true), (0.0, 0.2, 490.0e6, true), (0.005, 0.0, 490.0e6, false), (0.005, -0.2, 490.0e6, false), (0.005, 0.2, 0.0, false), (0.005, 0.2, -490.0e6, false), (0.0, 0.0, 0.0, false)] {
        let mut document = base.clone();
        (document.joints[0].weld_throat, document.joints[0].weld_length, document.joints[0].weld_fu) = (throat_m, length, fu);
        let report = check_full_steel_structure(&document);
        for id in &rows {
            assert_eq!(find(&report, id).status, CheckStatus::Fail, "{id} at {throat_m} {length} {fu}");
            assert_eq!(throat(&report, id), solvable, "{id} at {throat_m} {length} {fu}");
        }
    }
}

#[test]
fn the_remedy_for_bolts_in_shear_names_enough_rows_when_the_bolts_do_not_fill_the_last_one() {
    let mut document = En1993Snapshot::compliant_heb240_frame();
    let joint = &mut document.joints[0];
    joint.kind = semio_s_artifact_norm_en1993_model::JointKind::Bolted;
    (joint.bolt_rows, joint.bolts_per_row) = (1, 2);
    let id = format!("en1993.1-8.3.6.shear.{}", joint.id);
    let utilisation = |document: &En1993Snapshot| find(&check_full_steel_structure(document), &id).utilization;
    let scale = 2.25 / utilisation(&document);
    document.joints[0].actions.iter_mut().for_each(|action| action.shear *= scale);
    let report = check_full_steel_structure(&document);
    let remedy = find(&report, &id).remedies.iter().find(|r| r.target.path.ends_with("].boltRows")).expect("rows remedy");
    assert_eq!(remedy.required.value, 3.0);
    document.joints[0].bolt_rows = 3;
    assert!(utilisation(&document) <= 1.0);
}

#[test]
fn tension_in_the_bolts_lowers_the_slip_resistance_and_each_remedy_restores_it() {
    let base = semio_s_artifact_norm_en1993_showcase::full_showcase();
    let at = base.joints.iter().position(|j| j.id == "joint-b1").expect("slip-resistant joint");
    let id = "en1993.1-8.3.9.slip.joint-b1";
    let slip = |factor: f64, edit: &dyn Fn(&mut En1993Snapshot)| {
        let mut document = base.clone();
        document.joints[at].actions.iter_mut().for_each(|action| action.tension *= factor);
        edit(&mut document);
        find(&check_full_steel_structure(&document), id).clone()
    };
    let (without, with) = (slip(0.0, &|_| {}), slip(1.0, &|_| {}));
    assert!((without.utilization - 0.34392993804664723).abs() < 1e-9 && (with.utilization - 0.3750968799682035).abs() < 1e-9, "{} {}", without.utilization, with.utilization);
    assert!(with.ndps().iter().any(|row| *row == "ndp.en1993.1-8.3.9.tension-relief"));
    let failing = slip(9.0, &|_| {});
    assert_eq!(failing.status, CheckStatus::Fail);
    let rows = failing.remedies.iter().find(|r| r.target.path.ends_with("].boltRows")).expect("rows remedy").required.value;
    assert!(slip(9.0, &|document| document.joints[at].bolt_rows = rows as u32).utilization <= 1.0 + 1e-9);
    assert!(slip(9.0, &|document| document.joints[at].bolt_rows = rows as u32 - 1).utilization > 1.0);
}

#[test]
fn a_stainless_member_takes_the_factor_of_its_own_part_in_both_annexes() {
    use semio_s_plugin_norm_compliance::AnnexChoice;

    for annex in [AnnexChoice::De, AnnexChoice::En] {
        let mut document = semio_s_artifact_norm_en1993_showcase::full_showcase();
        document.annex = annex;
        let report = check_full_steel_structure(&document);
        let check = find(&report, "en1993.1-4.5.5.member-ss");
        assert!((check.utilization - 0.16822534243580023).abs() < 1e-3 * check.utilization, "{annex:?} {}", check.utilization);
        let cited = check.ndps();
        assert!(cited.iter().any(|row| *row == "ndp.en1993.1-4.5.1.gamma-m1") && cited.iter().all(|row| *row != "ndp.en1993.gamma-m1"), "{cited:?}");
    }
}

/// 🔩️ EN 1993-1-8 5.2.2.5: with K_b/K_c below 0.1 no joint of an unbraced frame is rigid, however stiff it is, and a semi-rigid assumption has no upper limit.
#[test]
fn slender_beams_of_an_unbraced_frame_rule_out_a_rigid_joint() {
    use semio_s_artifact_norm_en1993_model::StiffnessClass;
    let row = |ratio: f64, assumed: StiffnessClass| {
        let mut doc = En1993Snapshot::special_parts_showcase();
        let joint = doc.joints.iter_mut().find(|j| j.id == "joint-ep").expect("end plate joint");
        (joint.braced_frame, joint.stiffness_ratio, joint.assumed_class) = (0, ratio, assumed);
        (joint.beam_inertia, joint.beam_span) = (1.0e-7, 6.0);
        find(&check_full_steel_structure(&doc), "en1993.1-8.5.2.sj.joint-ep").clone()
    };
    let (stout, slender) = (row(0.2, StiffnessClass::Rigid), row(0.05, StiffnessClass::Rigid));
    assert!(stout.status != CheckStatus::Fail && stout.utilization < 1.0, "{}", stout.utilization);
    assert_eq!(slender.status, CheckStatus::Fail);
    close(slender.utilization, 2.0, 1e-9, "0.1 over K_b/K_c");
    assert_eq!(slender.remedies.iter().filter(|r| r.applicable).flat_map(|r| r.options.iter().map(String::as_str)).collect::<Vec<_>>(), ["SemiRigid"]);
    assert_ne!(row(0.05, StiffnessClass::SemiRigid).status, CheckStatus::Fail);
    let empty = row(0.0, StiffnessClass::Rigid);
    assert_eq!(empty.status, CheckStatus::UnverifiedBasis);
    assert!(empty.remedies.iter().any(|r| r.target.path.ends_with("].stiffnessRatio")), "an empty ratio is named");
    assert_eq!(row(0.2, StiffnessClass::SemiRigid).status, CheckStatus::Fail);
}

/// 🗼️ A tower leg and a column in fire buckle about the axis with the larger slenderness, whichever that is.
#[test]
fn both_axes_count_for_the_tower_leg_and_the_column_in_fire() {
    let row = |id: &str, l_y: f64, l_z: f64| {
        let mut doc = En1993Snapshot::special_parts_showcase();
        (doc.members[0].buckling_length_y, doc.members[0].buckling_length_z) = (l_y, l_z);
        find(&check_full_steel_structure(&doc), id).utilization
    };
    for id in ["en1993.3-1.tower.tw-1", "en1993.1-2.nfi.fire-1"] {
        let short = row(id, 2.0, 2.0);
        assert!(row(id, 12.0, 2.0) > 1.01 * short, "{id}: about y");
        assert!(row(id, 2.0, 12.0) > 1.01 * short, "{id}: about z");
    }
}

/// 🧯️ A protection that never keeps the steel cool enough fails at every thickness, also above the largest one offered, and no thickness is proposed.
#[test]
fn a_protection_that_cannot_hold_the_temperature_fails_at_every_thickness() {
    for thickness in [0.02, 0.08, 0.1] {
        let mut doc = En1993Snapshot::special_parts_showcase();
        let fire = doc.fire_exposures.iter_mut().find(|f| f.id == "fire-1").expect("fire row");
        (fire.rating, fire.section_factor, fire.mu0) = (semio_s_artifact_norm_en1993_model::FireRating::R120, 400.0, 0.85);
        (fire.protection_thickness, fire.protection_conductivity) = (thickness, 5.0);
        let report = check_full_steel_structure(&doc);
        for id in ["en1993.1-2.prot.fire-1", "en1993.1-2.theta.fire-1"] {
            let row = find(&report, id);
            assert_eq!(row.status, CheckStatus::Fail, "{id} at {thickness} m");
            assert!(row.utilization > 1.0 && !row.remedies.is_empty(), "{id} at {thickness} m");
            assert!(!row.remedies.iter().any(|r| r.applicable && r.target.path.ends_with("].protectionThickness")), "{id} at {thickness} m");
        }
    }
}

/// 🌡️ The proposed load level is the first of its series whose critical temperature suffices; above the highest critical temperature of Eq. 4.22 there is none.
#[test]
fn a_load_level_is_proposed_only_when_its_critical_temperature_suffices() {
    use crate::part_1_2::{critical_temperature_c, sufficient_load_level};
    let mu = sufficient_load_level(0.7, 650.0).expect("reachable");
    assert!(critical_temperature_c(mu) >= 650.0 && critical_temperature_c(mu / 0.95) < 650.0);
    assert_eq!(sufficient_load_level(0.7, critical_temperature_c(0.0) + 1.0), None);
}

/// 🔩️ Every change proposed for bolt bearing carries the load once it is made; where α_b cannot grow enough, neither the end distance nor the pitch is proposed.
#[test]
fn every_bearing_remedy_is_sufficient_and_an_unreachable_distance_is_not_offered() {
    let id = "en1993.1-8.3.6.bearing.joint-j1";
    let loaded = |factor: f64| {
        let mut doc = En1993Snapshot::compliant_heb240_frame();
        doc.joints[0].actions.iter_mut().for_each(|a| a.shear *= factor);
        doc
    };
    let base = find(&check_full_steel_structure(&loaded(1.0)), id).utilization;
    let mut distances = Vec::new();
    for overload in [1.05, 1.3, 2.0, 10.0] {
        let doc = loaded(overload / base);
        let row = find(&check_full_steel_structure(&doc), id).clone();
        assert_eq!(row.status, CheckStatus::Fail);
        let changes: Vec<_> = row.remedies.iter().filter(|r| r.applicable).collect();
        let beyond_the_table = row.remedies.iter().any(|r| !r.applicable && r.target.path.ends_with("].plateThickness") && r.action.en.contains("Table 3.1"));
        assert!(changes.is_empty() == beyond_the_table && beyond_the_table == (overload == 10.0), "{overload}");
        distances.push(changes.iter().filter(|r| !r.target.path.ends_with("].plateThickness")).count());
        for change in &changes {
            let mut changed = doc.clone();
            for part in changes.iter().filter(|r| r.target.path == change.target.path || change.options.contains(&r.target.path)) {
                let joint = &mut changed.joints[0];
                match part.target.path.rsplit('.').next().expect("leaf") {
                    "endDistance" => joint.end_distance = part.required.value,
                    "pitch" => joint.pitch = part.required.value,
                    "plateThickness" => joint.plate_thickness = part.required.value,
                    other => panic!("unexpected {other}"),
                }
            }
            assert!(find(&check_full_steel_structure(&changed), id).utilization <= 1.0, "{overload}: {}", change.target.path);
        }
    }
    assert_eq!(distances.last(), Some(&0), "ten times the load is beyond every distance");
}

/// 📐️ The second moment I_z of an angle is the principal value I_v: a geometric value from a table is larger, so every stability row that rests on it stays open and names the field.
#[test]
fn a_geometric_second_moment_of_an_angle_is_noticed() {
    let row = |factor: f64| {
        let mut doc = semio_s_artifact_norm_en1993_showcase::full_showcase();
        let id = doc.members.iter().find(|m| m.id == "member-tower-angle").expect("angle member").section_id.clone();
        doc.sections.iter_mut().find(|s| s.id == id).expect("angle").iz *= factor;
        find(&check_full_steel_structure(&doc), "en1993.3-1.tower.tw-angle").clone()
    };
    let asks = |check: &CheckResult| check.remedies.iter().any(|r| r.target.path.ends_with("].iz"));
    assert!(!asks(&row(1.0)));
    let geometric = row(2.45);
    assert!(asks(&geometric) && geometric.status != CheckStatus::Pass);
    assert!(geometric.explanation.en.contains("meant is the principal value I_v") && geometric.explanation.de.contains("gemeint ist der Hauptwert I_v"));
}

/// 🔥️ A short column in fire buckles with twist before it bends, and a cold-formed row says that the buckling over the span is not checked.
#[test]
fn twist_counts_in_fire_and_the_cold_formed_row_names_the_missing_check() {
    let row = |torsion: f64| {
        let mut doc = En1993Snapshot::special_parts_showcase();
        let section = &mut doc.sections[0];
        (section.it, section.iw) = (section.it * torsion, section.iw * torsion);
        find(&check_full_steel_structure(&doc), "en1993.1-2.nfi.fire-1").utilization
    };
    assert!(row(0.05) > 1.05 * row(1.0));
    let report = showcase();
    let cold = find(&report, "en1993.1-3.cf.cf-1");
    assert_ne!(cold.status, CheckStatus::Pass);
    assert!(cold.explanation.en.contains("over its span") && cold.explanation.de.contains("über seine Stützweite"));
    for id in ["en1993.1-1.6.4.chord.built-up-1", "en1993.1-2.4.2.3.int.fire-1"] {
        let row = find(&report, id);
        assert_ne!(row.status, CheckStatus::Pass, "{id}");
        assert!(row.explanation.en.contains("twist") && row.explanation.de.contains("Verdrehung"), "{id}");
    }
}
