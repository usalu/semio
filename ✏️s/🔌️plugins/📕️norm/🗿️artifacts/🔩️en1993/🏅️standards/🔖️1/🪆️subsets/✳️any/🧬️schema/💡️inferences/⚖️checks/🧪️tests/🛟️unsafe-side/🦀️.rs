//! 🛟️ The cases in which a check once gave a result on the unsafe side, each against the independent calculation of `🔮️oracles/🛟️unsafe-side`.

use crate::check_full_steel_structure;
use crate::clauses::fasteners::{self, Kind};
use semio_s_artifact_norm_en1993_model::{ColdFormedMember, En1993Snapshot, FabricationToleranceClass, JointKind, LoadApplication, MomentDiagram, SectionKind, SteelJoint, SteelMemberType, SteelSection, WarpingSupport};
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckResult, CheckStatus};
use serde_json::Value;

/// 🔢️ The partial factor of the only load case, taken out of every entered force.
const PERMANENT: f64 = 1.35;

fn oracle() -> Value {
    let mut dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = loop {
        let candidate = dir.join("🔮️oracles/🛟️unsafe-side/🐍️.py");
        if candidate.is_file() {
            break candidate;
        }
        assert!(dir.pop(), "oracle script not found above the manifest dir");
    };
    let out = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).output().expect("spawn oracle");
    assert!(out.status.success(), "oracle failed: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("oracle JSON")
}

fn wanted(oracle: &Value, case: &str) -> f64 {
    oracle[case].as_f64().unwrap_or_else(|| panic!("no case {case}"))
}

fn close(found: f64, right: f64, tolerance: f64, case: &str) {
    assert!((found - right).abs() <= tolerance * right.abs(), "{case}: {found} instead of {right}");
}

/// 🔝️ The largest utilisation among the checks of a family; a check above 1 fails.
fn worst<'r>(report: &'r CheckReport, family: &str) -> &'r CheckResult {
    let found = report.checks.iter().filter(|c| c.id.starts_with(family)).max_by(|a, b| a.utilization.total_cmp(&b.utilization)).unwrap_or_else(|| panic!("no check {family}"));
    assert_eq!(found.status == CheckStatus::Fail, found.utilization > 1.0, "{family} {}", found.utilization);
    found
}

/// 🧱️ One member of S235 under one permanent action, everything else of the frame left out: `n`, `my`, `mz`, `t`, `vz` are the design values of 6.10.
fn member(kind: SteelMemberType, length: f64, n: f64, my: f64, mz: f64, t: f64, vz: f64, shape: impl Fn(&mut En1993Snapshot)) -> CheckReport {
    let mut d = En1993Snapshot::compliant_heb240_frame();
    d.annex = AnnexChoice::En;
    d.members.truncate(1);
    d.sections.truncate(1);
    d.joints.clear();
    d.fatigue_details.clear();
    d.cold_formed_members.clear();
    d.plated_panels.clear();
    d.silo_shells.clear();
    d.tension_components.clear();
    d.bridge_fatigue.clear();
    d.tower_legs.clear();
    d.piles.clear();
    d.crane_runways.clear();
    d.member_actions.truncate(1);
    let action = &mut d.member_actions[0].action;
    (action.n, action.vy, action.vz, action.my, action.mz, action.t) = (n / PERMANENT, 0.0, vz / PERMANENT, my / PERMANENT, mz / PERMANENT, t / PERMANENT);
    for material in &mut d.materials {
        (material.fy, material.fu) = (235.0e6, 360.0e6);
    }
    let m = &mut d.members[0];
    (m.member_type, m.length, m.buckling_length_y, m.buckling_length_z, m.ltb_length, m.ltb_restraint_spacing) = (kind, length, length, length, length, 0.0);
    (m.moment_diagram, m.end_moment_ratio_psi, m.load_application, m.warping_support) = (MomentDiagram::Uniform, 1.0, LoadApplication::ShearCenter, WarpingSupport::Fork);
    shape(&mut d);
    check_full_steel_structure(&d)
}

fn heb240() -> SteelSection {
    En1993Snapshot::compliant_heb240_frame().sections[0].clone()
}

#[test]
fn members_are_no_longer_on_the_unsafe_side() {
    let right = oracle();
    let square = |d: &mut En1993Snapshot| d.sections[0] = SteelSection { kind: SectionKind::Hss, h: 0.2, b: 0.2, tw: 0.008, tf: 0.008, r: 0.0, area: 0.005924, iy: 3.566e-5, iz: 3.566e-5, it: 5.66e-5, iw: 0.0, w_el_y: 3.566e-4, w_el_z: 3.566e-4, w_pl_y: 4.21e-4, w_pl_z: 4.21e-4, fabrication: semio_s_artifact_norm_en1993_model::HollowFabrication::HotFinished, ..heb240() };
    let torsion = member(SteelMemberType::Beam, 4.0, 0.0, 0.0, 0.0, 100.0e3, 0.0, square);
    close(worst(&torsion, "en1993.6.2.7.t.").utilization, wanted(&right, "hollow-torsion"), 1e-9, "hollow-torsion");
    for kind in [SteelMemberType::Beam, SteelMemberType::Tie, SteelMemberType::Brace, SteelMemberType::Column, SteelMemberType::BeamColumn] {
        let report = member(kind, 8.0, 1000.0e3, 0.0, 0.0, 0.0, 0.0, |_| {});
        close(worst(&report, "en1993.6.3.1.nb.").utilization, wanted(&right, "beam-in-compression"), 5e-3, "beam-in-compression");
        let report = member(kind, 8.0, 100.0e3, 180.0e3, 0.0, 0.0, 0.0, |_| {});
        close(worst(&report, "en1993.6.3.2.mb.").utilization, wanted(&right, "column-in-bending"), 5e-3, "column-in-bending");
        close(worst(&report, "en1993.6.3.3.intb.").utilization, wanted(&right, "column-interaction"), 5e-3, "column-interaction");
    }
    let weak = member(SteelMemberType::Beam, 6.0, 0.0, 0.0, 60.0e3 * PERMANENT, 0.0, 0.0, |d| d.members[0].moment_diagram = MomentDiagram::Parabolic);
    close(worst(&weak, "en1993.7.sls.").utilization, wanted(&right, "weak-axis-deflection"), 5e-3, "weak-axis-deflection");
    let sway = member(SteelMemberType::BeamColumn, 4.0, 600.0e3, 120.0e3, 0.0, 0.0, 0.0, |d| {
        let m = &mut d.members[0];
        (m.buckling_length_y, m.moment_diagram, m.end_moment_ratio_psi) = (8.0, MomentDiagram::Linear, 0.0);
    });
    close(worst(&sway, "en1993.6.3.3.intb.").utilization, wanted(&right, "sway-column"), 1e-2, "sway-column");
    let girder = member(SteelMemberType::Beam, 1.0, 0.0, 1000.0e3, 0.0, 0.0, 750.0e3, |d| {
        let (h, b, tw, tf) = (1.03, 0.2, 0.009, 0.015);
        let (area, iy) = (2.0 * b * tf + 1.0 * tw, tw / 12.0 + 2.0 * b * tf * 0.5075_f64.powi(2));
        d.sections[0] = SteelSection { kind: SectionKind::WeldedI, h, b, tw, tf, r: 0.0, area, shear_area_z: tw, iy, w_el_y: iy / 0.515, w_pl_y: b * tf * 1.015 + tw / 4.0, ..heb240() };
    });
    close(worst(&girder, "en1993.1-5.5.vbw.").utilization, wanted(&right, "bending-with-shear-buckling"), 1e-2, "bending-with-shear-buckling");
    let cantilever = member(SteelMemberType::Beam, 10.0, 0.0, 205.0e3, 0.0, 0.0, 0.0, |d| {
        let m = &mut d.members[0];
        (m.moment_diagram, m.end_moment_ratio_psi, m.load_application, m.warping_support) = (MomentDiagram::Linear, 0.0, LoadApplication::TopFlange, WarpingSupport::Cantilever);
    });
    close(worst(&cantilever, "en1993.6.3.2.mb.").utilization, wanted(&right, "cantilever"), 2e-2, "cantilever");
}

/// 🔥️ The coefficients and both sums of the worked example of New Steel Construction, Nov/Dec 2025 (203 UC 60, S355, 500 °C), as printed.
#[test]
fn the_fire_interaction_reproduces_the_printed_example() {
    use crate::clauses::fatigue_fire::{bending_axial_fire, beta_m_end_moments, k_fire, mu_lt_fire, mu_y_fire, mu_z_fire};
    let beta = beta_m_end_moments(0.0);
    let (mu_y, mu_z, mu_lt) = (mu_y_fire(beta, 0.585, 0.667 / 0.585), mu_z_fire(beta, 1.148), mu_lt_fire(1.148, beta));
    for (mu, printed) in [(mu_y, 0.149), (mu_z, 0.024), (mu_lt, 0.16)] {
        assert!((mu - printed).abs() < 1.0e-3, "{mu} instead of {printed}");
    }
    let (n, n_y, n_z, unit) = (650.0, 1410.0, 893.0, 0.78 * 355.0e-6);
    let factor = |mu: f64, resistance: f64, cap: f64| k_fire(mu, n, 1.0, resistance, 1.0, 1.0, 1.0, cap);
    let (k_y, k_z, k_lt) = (factor(mu_y, n_y, 3.0), factor(mu_z, n_z, 3.0), factor(mu_lt, n_z, 1.0));
    let weak = k_z * 10.0 / (305.0e3 * unit);
    let plain = bending_axial_fire(n, n_z, n_z, 40.0, 656.0e3 * unit, k_y, k_lt, weak).0;
    let lateral = bending_axial_fire(n, n_z, n_z, 40.0, 0.678 * 656.0e3 * unit, k_y, k_lt, weak).1;
    close(plain, 1.049, 2e-3, "4.21a");
    close(lateral, 1.131, 2e-3, "4.21b");
}

fn joints_only(change: impl Fn(&mut SteelJoint), shear: f64) -> CheckReport {
    let mut d = En1993Snapshot::compliant_heb240_frame();
    d.annex = AnnexChoice::En;
    let joint = &mut d.joints[0];
    (joint.kind, joint.bolt_class, joint.bolt_diameter, joint.shear_planes, joint.plate_fu) = (JointKind::Bolted, "8.8".into(), 0.02, 1, 360.0e6);
    joint.actions.truncate(1);
    (joint.actions[0].shear, joint.actions[0].tension) = (shear / PERMANENT, 0.0);
    change(joint);
    check_full_steel_structure(&d)
}

#[test]
fn joints_are_no_longer_on_the_unsafe_side() {
    let right = oracle();
    let lap = joints_only(|j| (j.bolt_rows, j.bolts_per_row, j.end_distance, j.edge_distance, j.gauge, j.pitch, j.plate_thickness) = (1, 2, 0.06, 0.04, 0.06, 0.0, 0.008), 130.0e3);
    let bearing = worst(&lap, "en1993.1-8.3.6.bearing.");
    assert!(bearing.utilization >= wanted(&right, "single-lap") * 0.995 && bearing.explanation.en.contains("single lap"), "{} {}", bearing.utilization, bearing.explanation.en);
    let long = joints_only(|j| (j.bolt_rows, j.bolts_per_row, j.end_distance, j.edge_distance, j.gauge, j.pitch, j.plate_thickness) = (8, 1, 0.06, 0.04, 0.0, 0.09, 0.03), 700.0e3);
    close(worst(&long, "en1993.1-8.3.6.shear.").utilization, wanted(&right, "long-joint"), 5e-3, "long-joint");

    let mut d = full_showcase();
    d.annex = AnnexChoice::En;
    let fin = d.joint_plates.iter().position(|p| p.id == "plate-fin").expect("fin plate");
    d.joint_plates = vec![d.joint_plates[fin].clone()];
    let p = &mut d.joint_plates[0];
    (p.plate_thickness, p.plate_fu, p.plate_fy, p.bolt_rows, p.bolts_per_row, p.pitch, p.end_distance, p.edge_distance, p.eccentricity) = (0.01, 360.0e6, 235.0e6, 2, 1, 0.07, 0.05, 0.03, 0.06);
    (p.weld_throat, p.weld_fu, p.weld_beta_w, p.plate_height) = (0.004, 360.0e6, 0.8, 0.22);
    let id = p.joint_id.clone();
    let load = |d: &mut En1993Snapshot, shear: f64, tension: f64| {
        let joint = d.joints.iter_mut().find(|j| j.id == id).expect("joint");
        joint.actions.truncate(1);
        (joint.actions[0].shear, joint.actions[0].tension) = (shear / PERMANENT, tension / PERMANENT);
    };
    load(&mut d, 90.0e3, 0.0);
    close(worst(&check_full_steel_structure(&d), "en1993.1-8.3.6.plate.").utilization, wanted(&right, "fin-plate-bearing"), 1e-2, "fin-plate-bearing");
    load(&mut d, 100.0e3, 300.0e3);
    close(worst(&check_full_steel_structure(&d), "en1993.1-8.4.5.plateweld.").utilization, wanted(&right, "fin-plate-weld"), 1e-2, "fin-plate-weld");

    let mut d = full_showcase();
    d.annex = AnnexChoice::En;
    let id = d.foundation_blocks[0].joint_id.clone();
    let joint = d.joints.iter_mut().find(|j| j.id == id).expect("base plate");
    (joint.bolt_to_web, joint.edge_distance, joint.plate_thickness, joint.plate_fy, joint.anchor_length) = (0.05, 0.06, 0.02, 235.0e6, 0.3);
    let stub = crate::plate_checks::tension_stub(&d.foundation_blocks[0], d.joints.iter().find(|j| j.id == id).expect("base plate"), 1.0, 1.25).expect("stub");
    close(stub.0.ft_rd, wanted(&right, "anchors-stretch"), 1e-3, "anchors-stretch");

    let screw = |t1: f64, t2: f64, d: f64, fu: f64| fasteners::bearing(Kind::Screw, t1 * 1e-3, t2 * 1e-3, d * 1e-3, fu * 1e6, 1.25);
    close(screw(3.0, 3.0, 4.8, 390.0), wanted(&right, "screw-equal-sheets"), 1e-9, "screw-equal-sheets");
    close(screw(0.75, 3.0, 5.5, 360.0), wanted(&right, "screw-thin-sheet"), 1e-9, "screw-thin-sheet");
}

/// 🔗️ A row below a row that carries more than 1.9 F_t,Rd stays on the line to the centre of compression (6.2.7.2(9)).
#[test]
fn a_strong_first_row_limits_the_rows_below_it() {
    let limited = |strong: f64| {
        let mut forces = [282.0e3, 282.0e3, 100.0e3];
        crate::clauses::joint_components::limit_rows_below(&mut forces, &[0.4, 0.3, 0.2], &[strong; 3]);
        forces
    };
    assert_eq!(limited(268.0e3), [282.0e3, 282.0e3 * 0.75, 100.0e3]);
    assert_eq!(limited(300.0e3), [282.0e3, 282.0e3, 100.0e3]);
}

#[test]
fn special_parts_are_no_longer_on_the_unsafe_side() {
    let right = oracle();
    let mut d = full_showcase();
    d.annex = AnnexChoice::En;
    let j = &mut d.hollow_joints[0];
    (j.chord_width, j.chord_height, j.chord_thickness, j.chord_stress) = (0.15, 0.15, 0.006, -284.0e6);
    (j.brace1_width, j.brace1_height, j.brace2_width, j.brace2_height, j.brace1_force, j.brace2_force, j.gap) = (0.09, 0.09, 0.09, 0.09, 300.0e3, 300.0e3, 0.04);
    let s = &mut d.silo_shells[0];
    (s.thickness, s.radius, s.length, s.fy, s.fabrication_class) = (0.004, 2.0, 4.0, 355.0e6, FabricationToleranceClass::C);
    (s.meridional_stress, s.shell_shear_stress, s.hoop_stress) = (50.0e6, 25.0e6, 0.0);
    let shell = s.id.clone();
    let t = &mut d.tower_legs[0];
    (t.diameter, t.shell_thickness, t.strouhal, t.mean_wind_speed, t.ring_mode) = (2.0, 0.008, 0.18, 30.0, 2.0);
    let tower = t.id.clone();
    let p = &mut d.plated_panels[0];
    (p.a, p.b, p.thickness, p.fy, p.stiffener_inertia, p.stiffener_spacing, p.longitudinal_offset, p.shear_force, p.flange_moment) = (2.0, 2.0, 0.008, 355.0e6, 5.0e-5, 0.0, 0.0, 2000.0e3, 0.0);
    let panel = p.id.clone();
    for (index, reaction) in [(0, 0.0), (1, 1.0)] {
        let c: &mut ColdFormedMember = &mut d.cold_formed_members[index];
        (c.bending_moment, c.moment_resistance, c.support_reaction) = (1.2 * 3000.0, 3000.0, reaction);
    }
    let bent: Vec<String> = d.cold_formed_members[..2].iter().map(|c| c.id.clone()).collect();
    let block = &d.foundation_blocks[0];
    let (block, joint) = (block.id.clone(), block.joint_id.clone());
    let base = d.joints.iter_mut().find(|j| j.id == joint).expect("base plate");
    base.actions.truncate(1);
    base.actions[0].shear = 100.0e3 / PERMANENT;
    let report = check_full_steel_structure(&d);
    for (id, case, tolerance) in [
        (format!("en1993.1-8.7.4.gap.{}", d.hollow_joints[0].id), "chord-in-compression", 1e-6),
        (format!("en1993.1-6.8.5.x.{shell}"), "shell-meridional", 1e-3),
        (format!("en1993.1-6.8.5.tau.{shell}"), "shell-shear", 1e-3),
        (format!("en1993.3-2.ovalling.{tower}"), "ovalling", 1e-3),
        (format!("en1993.1-5.5.panel.{panel}"), "sub-panel", 1e-3),
        (format!("en1993.1-3.6.1.11.{}", bent[0]), "cold-formed-bending", 1e-9),
        (format!("en1993.1-3.6.1.11.{}", bent[1]), "cold-formed-bending", 1e-9),
    ] {
        close(worst(&report, &id).utilization, wanted(&right, case), tolerance, &id);
    }
    let pulled = worst(&report, &format!("en1993.1-8.6.2.anchorv.{block}"));
    let per_anchor = report.checks.iter().find(|c| c.id == format!("en1993.1-8.6.2.anchort.{block}"));
    let tension = per_anchor.map_or(0.0, |c| c.utilization);
    let shear_alone = 100.0e3 / (2.0 * (0.44 - 0.0003 * 640.0) * 800.0 * 353.0 / 1.25);
    close(pulled.utilization, shear_alone + tension / 1.4, 1e-3, "anchors-shear-and-tension");
}

/// 🪜️ Two UPN 200 as chords of a battened member: the chord beside a support carries half the axial force and the local moment V a/4 (6.4.3.1), and it buckles between the battens by curve c (Table 6.2).
#[test]
fn the_chords_of_a_battened_member_carry_their_local_moment() {
    let right = oracle();
    let chord = |axial: f64, moment: f64| {
        let mut d = full_showcase();
        d.annex = AnnexChoice::En;
        let r = &mut d.built_up_members[0];
        (r.kind, r.chord_shape, r.chord_depth, r.chord_width, r.chord_flange_thickness, r.chord_web_thickness) = (semio_s_artifact_norm_en1993_model::BuiltUpKind::Battened, semio_s_artifact_norm_en1993_model::ChordShape::Channel, 0.2, 0.075, 0.0115, 0.0085);
        (r.chord_area, r.chord_inertia, r.chord_distance, r.panel_spacing, r.planes, r.batten_inertia) = (3220.0e-6, 148.0e-8, 0.3, 1.5, 2, 6.67e-6);
        (r.design_axial, r.design_moment) = (axial, moment);
        let (id, member) = (r.id.clone(), r.member_id.clone());
        let member = d.members.iter_mut().find(|m| m.id == member).expect("member");
        (member.length, member.buckling_length_y, member.buckling_length_z) = (8.0, 8.0, 8.0);
        let material = member.material_id.clone();
        d.materials.iter_mut().filter(|m| m.id == material).for_each(|m| m.fy = 235.0e6);
        let report = check_full_steel_structure(&d);
        worst(&report, &format!("en1993.1-1.6.4.chord.{id}")).clone()
    };
    close(chord(400.0e3, 80.0e3).utilization, wanted(&right, "battened-end-panel"), 1e-2, "battened-end-panel");
    let buckling = chord(900.0e3, 0.0);
    assert!(buckling.utilization >= wanted(&right, "battened-chord-curve") && buckling.explanation.en.contains("battens and their connections"), "{} {}", buckling.utilization, buckling.explanation.en);
}

#[test]
fn the_side_of_the_load_does_not_change_a_symmetric_weld_group() {
    let right = wanted(&oracle(), "weld-group");
    for eccentricity in [0.2, -0.2] {
        let mut d = full_showcase();
        d.annex = AnnexChoice::En;
        let g = &mut d.weld_groups[0];
        (g.pattern, g.width, g.depth, g.throat, g.steel_fu, g.beta_w, g.shear_force, g.eccentricity) = (semio_s_artifact_norm_en1993_model::WeldPattern::TwoLines, 0.1, 0.2, 0.004, 360.0e6, 0.8, 90.0e3, eccentricity);
        let id = g.id.clone();
        close(worst(&check_full_steel_structure(&d), &format!("en1993.1-8.4.5.group.{id}")).utilization, right, 1e-3, "weld-group");
    }
}

/// 🔥️ HEA 220 in S355 is class 2 at 20 °C and class 3 in fire, the web of an IPE 330 in S235 under compression class 2 and class 4 (EN 1993-1-2 4.2.2).
#[test]
fn the_section_class_in_fire_uses_the_reduced_epsilon() {
    use crate::part_1_1::{section_class_fire, section_class_rolled_i};
    let hea = SteelSection { h: 0.21, b: 0.22, tw: 0.007, tf: 0.011, r: 0.018, ..heb240() };
    let ipe = SteelSection { h: 0.33, b: 0.16, tw: 0.0075, tf: 0.0115, r: 0.018, ..heb240() };
    assert_eq!([section_class_rolled_i(&hea, 355.0e6), section_class_fire(&hea, 355.0e6)], [2, 3]);
    assert_eq!([section_class_rolled_i(&ipe, 235.0e6), section_class_fire(&ipe, 235.0e6)], [2, 4]);
}

/// 🪶️ C_1 between end moments is never above the finite-element solution, for a section with much and one with little warping stiffness.
#[test]
fn the_moment_factor_between_end_moments_is_not_above_the_exact_solution() {
    use crate::clauses::mcr_fe::{mcr_fe, BeamProps, Load, Restraints, Support};
    for (length, iz, it, iw) in [(10_000.0, 2.142e7, 8.93e5, 1.249e12), (4_000.0, 3.923e7, 1.037e6, 4.762e11), (20_000.0, 3.923e7, 1.037e6, 4.762e11)] {
        let props = BeamProps { l: length, e: 210_000.0, g: 81_000.0, iz, it, iw };
        let critical = |psi: f64| {
            let restraints = Restraints { supports: vec![Support::fork(0.0), Support::fork(length)], torsional_spring_per_length: 0.0, lateral_springs: Vec::new() };
            mcr_fe(&props, &Load { moment: &|x| 1.0 + (psi - 1.0) * x / length, line_load: &|_| 0.0, zg: 0.0 }, &restraints, 32).expect("a mode").lambda
        };
        let uniform = critical(1.0);
        for psi in [-1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75] {
            let (table, exact) = (crate::clauses::stability::c1_end_moments(psi), critical(psi) / uniform);
            assert!(table <= exact * 1.01, "psi {psi}, length {length}: {table} above {exact}");
        }
    }
}

/// ✂️ A welded I section of class 3 (flange c/t = 13.1) under 0.97 M_el and 0.95 V_pl: the shear force takes its share of the web from the bending resistance as in class 1 and 2 (6.2.8(3)).
#[test]
fn a_large_shear_force_reduces_the_bending_resistance_of_class_3() {
    let right = oracle();
    let (h, b, tw, tf, hw) = (0.4_f64, 0.27_f64, 0.008_f64, 0.01_f64, 0.38_f64);
    let iy = tw * hw.powi(3) / 12.0 + 2.0 * b * tf * ((h - tf) / 2.0).powi(2) + 2.0 * b * tf.powi(3) / 12.0;
    let (w_el, shear) = (iy / (h / 2.0), hw * tw * 235.0e6 / 3.0_f64.sqrt());
    let report = member(SteelMemberType::Beam, 1.0, 0.0, 0.97 * w_el * 235.0e6, 0.0, 0.0, 0.95 * shear, |d| {
        d.sections[0] = SteelSection { kind: SectionKind::WeldedI, h, b, tw, tf, r: 0.0, area: 2.0 * b * tf + hw * tw, shear_area_z: hw * tw, iy, w_el_y: w_el, w_pl_y: b * tf * (h - tf) + tw * hw * hw / 4.0, ..heb240() };
    });
    close(worst(&report, "en1993.6.2.5.my.").utilization, wanted(&right, "class-3-bending-beside-shear"), 1e-6, "class-3-bending-beside-shear");
}

/// 🧩️ The compliant frame with one fin plate at its joint under the ultimate shear force `v` (N), with everything else of the joint and the plate set by `shape`.
fn fin_plate(v: f64, shape: impl Fn(&mut semio_s_artifact_norm_en1993_model::JointPlate, &mut SteelSection)) -> CheckReport {
    let mut d = full_showcase();
    d.annex = AnnexChoice::En;
    d.materials.iter_mut().for_each(|m| (m.fy, m.fu) = (235.0e6, 360.0e6));
    d.joint_plates.retain(|p| p.role == "finPlate");
    d.joint_plates.truncate(1);
    let p = &mut d.joint_plates[0];
    (p.plate_height, p.plate_thickness, p.plate_count, p.plate_fy, p.plate_fu, p.eccentricity) = (0.22, 0.01, 1, 235.0e6, 360.0e6, 0.05);
    (p.bolt_class, p.bolt_diameter, p.hole_diameter, p.bolt_rows, p.bolts_per_row, p.pitch, p.gauge, p.end_distance, p.edge_distance, p.shear_planes) = ("8.8".into(), 0.02, 0.022, 3, 2, 0.07, 0.07, 0.04, 0.04, 1);
    let joint = p.joint_id.clone();
    let j = d.joints.iter_mut().find(|j| j.id == joint).expect("joint");
    let member = j.member_id.clone();
    j.actions.truncate(1);
    (j.actions[0].load_case_id, j.actions[0].shear, j.actions[0].tension) = ("g-permanent".into(), v / PERMANENT, 0.0);
    let section = d.members.iter().find(|m| m.id == member).expect("member").section_id.clone();
    shape(&mut d.joint_plates[0], d.sections.iter_mut().find(|s| s.id == section).expect("section"));
    check_full_steel_structure(&d)
}

/// 🧊 A fin plate with two lines of bolts tears out across both lines to its free edge with one shear face, not between the lines with two (EN 1993-1-8 3.10.2).
#[test]
fn a_fin_plate_with_two_lines_of_bolts_tears_out_to_its_edge() {
    let right = wanted(&oracle(), "fin-plate-two-lines");
    let use_at = |v: f64| worst(&fin_plate(v, |_, _| {}), "en1993.1-8.3.10.plateblock.").utilization;
    close(use_at(250.0e3), right, 1e-3, "fin-plate-two-lines");
    assert!(use_at(300.0e3) > 1.0 && use_at(150.0e3) < 1.0);
}

/// 🔗 The thinner web of the beam carries the same bolts as the plate (Table 3.4).
#[test]
fn the_web_of_the_beam_is_checked_for_the_bolts_of_the_plate() {
    let right = wanted(&oracle(), "fin-plate-web-bearing");
    let report = |v: f64| fin_plate(v, |p, s| ((p.bolts_per_row, p.gauge, p.eccentricity, p.edge_distance, p.plate_thickness), s.tw) = ((1, 0.0, 0.0, 0.05, 0.012), 0.0062));
    let row = report(250.0e3);
    close(worst(&row, "en1993.1-8.3.6.part.").utilization, right, 1e-3, "fin-plate-web-bearing");
    assert!(worst(&row, "en1993.1-8.3.6.plate.").utilization < right);
    assert!(worst(&report(400.0e3), "en1993.1-8.3.6.part.").utilization > 1.0);
}

/// 🧾️ The plate itself carries the shear force over its gross and net height (EN 1993-1-1 6.2.6).
#[test]
fn the_fin_plate_itself_is_checked_in_shear() {
    let right = wanted(&oracle(), "fin-plate-shear");
    let row = fin_plate(200.0e3, |p, _| (p.bolts_per_row, p.gauge, p.eccentricity, p.plate_thickness) = (1, 0.0, 0.0, 0.008));
    close(worst(&row, "en1993.1-1.6.2.8.platesection.").utilization, right, 1e-3, "fin-plate-shear");
}

/// 🕳️ Two holes of 22 mm in the flange of a HEB 240 in S235 reduce its bending resistance (6.2.5(4)).
#[test]
fn holes_in_the_flange_below_a_cover_plate_count() {
    let right = wanted(&oracle(), "flange-holes");
    let mut d = full_showcase();
    d.annex = AnnexChoice::En;
    d.materials.iter_mut().for_each(|m| (m.fy, m.fu) = (235.0e6, 360.0e6));
    d.joint_plates.retain(|p| p.role == "flangeCover");
    d.joint_plates.truncate(1);
    let p = &mut d.joint_plates[0];
    (p.hole_diameter, p.bolts_per_row) = (0.022, 2);
    let joint = p.joint_id.clone();
    let j = d.joints.iter_mut().find(|j| j.id == joint).expect("joint");
    let member = j.member_id.clone();
    let section = d.members.iter().find(|m| m.id == member).expect("member").section_id.clone();
    let (s, heb) = (d.sections.iter_mut().find(|s| s.id == section).expect("section"), heb240());
    *s = SteelSection { id: section, ..heb };
    (j.moment_demand, j.actions) = (0.97 * s.w_pl_y * 235.0e6, Vec::new());
    close(worst(&check_full_steel_structure(&d), "en1993.1-1.6.2.5.flangenet.").utilization, right, 1e-3, "flange-holes");
}

/// ↔️ Bending about the weak axis beside a large shear force along it loses resistance as about the strong axis (6.2.8).
#[test]
fn a_large_shear_force_along_the_weak_axis_reduces_its_bending_resistance() {
    let right = wanted(&oracle(), "weak-axis-beside-shear");
    let section = heb240();
    let report = member(SteelMemberType::Beam, 1.0, 0.0, 0.0, 0.97 * section.w_pl_z * 235.0e6, 0.0, 0.0, |d| d.member_actions[0].action.vy = 0.95 * section.shear_area_y * 235.0e6 / 3.0_f64.sqrt() / PERMANENT);
    close(worst(&report, "en1993.6.2.5.mz.").utilization, right, 1e-6, "weak-axis-beside-shear");
}

/// 📐️ A HEB 240 whose height alone is lowered to 200 mm keeps its old I_y; the section says so with both numbers and stays open, the untouched one says nothing.
#[test]
fn section_values_that_do_not_follow_the_dimensions_leave_the_section_open() {
    let right = wanted(&oracle(), "lower-section-iy") / 1e12;
    let rows = |h: f64| {
        let mut d = En1993Snapshot::compliant_heb240_frame();
        d.sections[0].h = h;
        let id = d.sections[0].id.clone();
        check_full_steel_structure(&d).checks.into_iter().find(|c| c.id == format!("en1993.input.sections.{id}.values"))
    };
    assert_eq!(rows(0.24), None);
    let row = rows(0.2).expect("a row");
    assert!(row.status == semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis && row.explanation.en.contains(&format!("{:.1}", right * 1e8)), "{} {}", right * 1e8, row.explanation.en);
}

/// 🧯️ A protection that stores more than four times the heat of the steel leaves every fire check open; a light one does not.
#[test]
fn a_heavy_fire_protection_leaves_the_fire_checks_open() {
    let rows = |thickness: f64| {
        let mut d = En1993Snapshot::compliant_heb240_frame();
        let fire = &mut d.fire_exposures[0];
        (fire.section_factor, fire.protection_thickness, fire.protection_conductivity, fire.protection_density, fire.protection_specific_heat, fire.design_temperature) = (200.0, thickness, 0.12, 800.0, 1000.0, 20.0);
        let checks = check_full_steel_structure(&d).checks;
        checks.into_iter().filter(|c| c.id.starts_with("en1993.1-2.") && c.utilization <= 1.0 && c.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).collect::<Vec<_>>()
    };
    let (light, heavy) = (rows(0.03), rows(0.1));
    assert!(heavy.len() >= 3 && heavy.iter().all(|c| c.status == semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis && c.explanation.en.contains("the protection stores")), "{heavy:?}");
    assert!(light.iter().all(|c| !c.explanation.en.contains("4.2.5.2 give")));
}

/// 🪛️ Four screws in a thick support fail by pull-over at d_w t f_u/γ_M2 each, at half of it under wind; four blind rivets at the least end distance carry f_u e_1 t/(1.2 γ_M2) each (EN 1993-1-3 Tables 8.1 and 8.2).
#[test]
fn screws_pull_over_and_rivets_tear_to_the_edge() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let right = oracle();
    let report = |shape: &dyn Fn(&mut semio_s_artifact_norm_en1993_model::FastenedJoint)| {
        let mut d = full_showcase();
        d.annex = AnnexChoice::En;
        d.fastened_joints.truncate(1);
        shape(&mut d.fastened_joints[0]);
        check_full_steel_structure(&d)
    };
    let pulled = |share: f64| {
        let all = report(&|f| (f.base_thickness, f.shear_force, f.tension_force) = (0.01, 0.0, share * wanted(&right, "screw-pull-over")));
        worst(&all, "en1993.1-3.8.3.tension.").clone()
    };
    assert!((pulled(1.2).utilization - 1.2).abs() < 1e-9 && pulled(1.2).status == CheckStatus::Fail);
    assert!(pulled(0.7).status == CheckStatus::UnverifiedBasis && pulled(0.7).explanation.en.contains("wind halves") && !pulled(0.4).explanation.en.contains("wind halves"));
    let riveted = report(&|f| {
        (f.kind, f.diameter, f.head_thickness, f.base_thickness, f.head_strength, f.base_strength) = (semio_s_artifact_norm_en1993_model::FastenerKind::BlindRivet, 0.0048, 0.001, 0.003, 400.0e6, 400.0e6);
        (f.end_distance, f.shear_force, f.tension_force, f.shear_resistance) = (1.5 * 0.0048, 6000.0, 0.0, 0.0);
    });
    close(worst(&riveted, "en1993.1-3.8.3.shear.").utilization, wanted(&right, "rivet-near-the-edge"), 1e-6, "rivet-near-the-edge");
}

/// ⚖️ A HEB 240 whose height alone is lowered to 200 mm is checked with the plastic modulus of that height, not with the entered one.
#[test]
fn the_smaller_of_the_entered_and_the_calculated_section_value_counts() {
    let right = wanted(&oracle(), "lower-section-bending");
    let bent = |h: f64| worst(&member(SteelMemberType::Beam, 1.0, 0.0, 0.9 * 1.053e-3 * 235.0e6, 0.0, 0.0, 0.0, |d| d.sections[0].h = h), "en1993.6.2.5.my.").utilization;
    close(bent(0.24), 0.9, 1e-9, "as entered");
    close(bent(0.2), right, 1e-9, "lower-section-bending");
}

/// ⚖️ The web of a crane runway, the flange of a column base and the area of a chord entered larger than the section or the outline they belong to give the same results as the smaller value, and a warning names both numbers.
#[test]
fn a_second_entry_for_the_same_steel_never_raises_a_resistance() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut base = full_showcase();
    (base.built_up_members[0].chord_area, base.built_up_members[0].chord_inertia) = (0.02, 1.0e-4);
    let own = crate::governing_dimensions::governing(&base).into_owned();
    let ratings = |d: &En1993Snapshot| check_full_steel_structure(d).checks.into_iter().filter(|c| !c.id.starts_with("en1993.input.")).map(|c| (c.id, c.utilization)).collect::<Vec<_>>();
    let expected = ratings(&own);
    let cases: [(&str, fn(&mut En1993Snapshot)); 3] = [
        ("craneRunways", |d| d.crane_runways[0].web_thickness = 0.03),
        ("builtUpMembers", |d| (d.built_up_members[0].chord_area, d.built_up_members[0].chord_inertia) = (0.04, 2.0e-4)),
        ("joints", |d| d.joints.iter_mut().filter(|j| j.kind == semio_s_artifact_norm_en1993_model::JointKind::BasePlate).for_each(|j| j.column_flange_thickness = 0.05)),
    ];
    for (collection, enlarge) in cases {
        let mut d = own.clone();
        if collection == "joints" {
            assert!(d.joints.iter().any(|j| j.kind == semio_s_artifact_norm_en1993_model::JointKind::BasePlate));
        }
        enlarge(&mut d);
        let found = ratings(&d);
        for ((id, a), (other, b)) in found.iter().zip(&expected) {
            assert!(id == other && *a >= b - 1e-9, "{collection}: {id} {a} below {b}");
        }
        let report = check_full_steel_structure(&d);
        assert!(report.checks.iter().any(|c| c.id.starts_with(&format!("en1993.input.{collection}.")) && c.id.contains(".smaller.") && c.status == CheckStatus::Warning), "{collection}");
    }
}

/// 📖️ Above 40 mm Table 3.1 gives S355 only 335 N/mm² (DIN EN 1993-1-1:2010-12, page 28): the entered 355 fail, at 40 mm they do not; f_u = 510 stays open and names 490.
#[test]
fn the_strength_of_a_grade_follows_the_thickest_wall() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let row = |tf: f64, fu: f64| {
        let mut d = En1993Snapshot::compliant_heb240_frame();
        d.sections[0].tf = tf;
        d.materials[0].fu = fu;
        worst(&check_full_steel_structure(&d), "en1993.3.2.1.grade.").clone()
    };
    assert!(row(0.06, 470.0e6).status == CheckStatus::Fail && (row(0.06, 470.0e6).utilization - 355.0 / 335.0).abs() < 1e-9);
    assert!(row(0.04, 490.0e6).utilization <= 1.0 && !row(0.04, 490.0e6).explanation.en.contains("corrigendum"));
    assert!(row(0.017, 510.0e6).status == CheckStatus::UnverifiedBasis && row(0.017, 510.0e6).explanation.en.contains("490 MPa"));
}

/// 🩹️ No remedy that can be applied asks for a steel thickness beyond the 40 mm up to which the entered strength holds.
#[test]
fn no_applicable_remedy_leaves_the_strength_table() {
    let steel = |path: &str| path.rsplit('.').next().is_some_and(|leaf| matches!(leaf, "tf" | "tw") || leaf.ends_with("hickness") && !matches!(leaf, "protectionThickness" | "groutThickness" | "surfacingThickness"));
    let mut advised = 0;
    for factor in [1.0, 30.0, 300.0] {
        let mut d = full_showcase();
        d.joints.iter_mut().for_each(|j| {
            j.actions.iter_mut().for_each(|a| (a.shear, a.tension) = (a.shear * factor, a.tension * factor));
            (j.moment_demand, j.base_moment) = (j.moment_demand * factor, j.base_moment * factor);
        });
        for remedy in check_full_steel_structure(&d).checks.iter().flat_map(|c| c.remedies.iter()).filter(|r| steel(&r.target.path)) {
            assert!(!(remedy.applicable && remedy.current.value <= 0.04 && remedy.required.value > 0.04), "{remedy:?}");
            advised += usize::from(!remedy.applicable && remedy.action.en.contains("Table 3.1"));
        }
    }
    assert!(advised > 0);
}

/// 🔥️ A section factor below the least one of the section leaves the fire checks open.
#[test]
fn a_section_factor_below_that_of_the_section_leaves_the_fire_checks_open() {
    let named = |factor: f64| {
        let mut d = En1993Snapshot::compliant_heb240_frame();
        d.fire_exposures[0].section_factor = factor;
        check_full_steel_structure(&d).checks.iter().filter(|c| c.id.starts_with("en1993.1-2.") && c.explanation.en.contains("entered section factor of")).count()
    };
    assert!(named(20.0) > 0 && named(150.0) == 0);
}

/// 🩹️ A larger crane web is offered together with the web of the section and both clear the check; a larger chord or section area alone is advice, because the smaller entry governs.
#[test]
fn a_remedy_raises_both_entries_for_the_same_steel_or_is_advice() {
    let mut d = full_showcase();
    d.crane_runways[0].actions.iter_mut().for_each(|action| action.force *= 12.0);
    let report = check_full_steel_structure(&d);
    let row = report.checks.iter().filter(|c| c.id == format!("en1993.6.crane.{}", d.crane_runways[0].id) && c.utilization > 1.0).find(|c| c.remedies.iter().any(|r| r.applicable && r.target.path.ends_with("].webThickness"))).expect("a web that is too thin");
    let web = row.remedies.iter().find(|r| r.target.path.ends_with("].webThickness")).expect("web");
    let peer = row.remedies.iter().find(|r| r.target.path.starts_with("sections[") && r.target.path.ends_with("].tw")).expect("section web");
    assert_eq!((&web.options, web.required.value), (&vec![web.target.path.clone(), peer.target.path.clone()], peer.required.value));
    let member = d.crane_runways[0].member_id.clone();
    let section = d.members.iter().find(|m| m.id == member).expect("member").section_id.clone();
    d.crane_runways[0].web_thickness = web.required.value;
    let after = |d: &En1993Snapshot| check_full_steel_structure(d).checks.into_iter().find(|c| c.id == row.id).expect("row").utilization;
    assert!(after(&d) > 1.0, "the runway web alone does not help");
    d.sections.iter_mut().filter(|s| s.id == section).for_each(|s| s.tw = web.required.value);
    assert!(after(&d) <= 1.0 + 1e-9, "both together do");
    for remedy in check_full_steel_structure(&En1993Snapshot::noncompliant_overloaded_frame()).checks.iter().flat_map(|c| c.remedies.iter()).filter(|r| r.applicable && r.target.path.starts_with("sections[") && r.target.path.ends_with("].area")) {
        assert!(remedy.required.value <= remedy.current.value * 1.06, "{remedy:?}");
    }
}
