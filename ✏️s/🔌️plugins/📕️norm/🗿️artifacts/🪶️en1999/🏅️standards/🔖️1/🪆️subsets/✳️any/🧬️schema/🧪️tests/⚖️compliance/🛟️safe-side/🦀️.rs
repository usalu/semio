//! 🛟️ The review of 24 December 2026 for results on the unsafe side: each case is ordinary input that was shown too low, with the value by hand. The Python oracle recomputes the same documents. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_checks::joints;
use semio_s_artifact_norm_en1999_model::{ActionCategory, ActionKind, AluminiumSection, ConnectionKind, SectionKind};
use semio_s_plugin_norm_compliance::CheckResult;

fn purlin(change: impl FnOnce(&mut En1999Snapshot)) -> En1999Snapshot {
    let mut document = En1999Snapshot::compliant_roof_purlin();
    change(&mut document);
    document
}

fn row(document: &En1999Snapshot, id: &str) -> CheckResult {
    evaluate_structure(document).checks.into_iter().find(|check| check.id == format!("en1999.{id}")).unwrap_or_else(|| panic!("no row {id}"))
}

fn by_hand(found: f64, expected: f64, what: &str) {
    assert!((found - expected).abs() <= 5e-3 * expected.abs(), "{what}: {found} instead of {expected}");
}

fn narrow(document: &mut En1999Snapshot) { document.sections[0].width = 0.040; }

fn fitted_narrow(document: &mut En1999Snapshot) {
    narrow(document);
    for plate in document.sections[0].elements.iter_mut().filter(|plate| plate.outstand) { plate.width = 0.016; }
}

fn compressed(document: &mut En1999Snapshot) { for action in &mut document.members[0].actions { action.n_k = -20.0 * action.n_k.abs(); } }

fn hollow(document: &mut En1999Snapshot) {
    let section = &mut document.sections[0];
    *section = AluminiumSection { kind: SectionKind::Rhs, height: 0.2, width: 0.06, flange_thickness: 0.002, web_thickness: 0.002, ..section.clone() };
    for (plate, (id, width)) in section.elements.iter_mut().zip([("flange-top", 0.056), ("flange-bot", 0.056), ("web", 0.196)]) {
        (plate.id, plate.width, plate.thickness, plate.outstand, plate.welded) = (id.to_owned(), width, 0.002, false, false);
    }
    document.fatigue_details.clear();
    for action in &mut document.members[0].actions { action.m_z_k = 300.0; }
}

fn crossed(document: &mut En1999Snapshot) {
    let post = document.members.iter_mut().find(|member| member.id == "post-chs").expect("the tube");
    (post.transverse_weld, post.transverse_weld_offset) = (true, 0.5);
    for action in &mut post.actions { action.n_k = action.n_k.abs(); }
}

/// 📚️ The documents of this review for the oracle parity test.
pub(super) fn variants() -> Vec<(&'static str, En1999Snapshot)> {
    vec![
        ("narrow flange", purlin(narrow)),
        ("compressed", purlin(compressed)),
        ("hollow section bent about z", purlin(hollow)),
        ("transverse weld", purlin(crossed)),
        ("wind in fire", purlin(|d| (d.members[0].actions[1].kind, d.members[0].actions[1].category) = (ActionKind::Wind, ActionCategory::Wind))),
        ("three bolts per row", purlin(|d| { d.connections[0].bolts.bolts_per_row = 3; d.connections[0].bolts.gauge = 0.034; })),
        ("high shear", purlin(|d| for action in &mut d.members[0].actions { action.v_z_k = 26_000.0; })),
    ]
}

#[test]
fn a_plate_that_did_not_follow_its_section_is_calculated_in_the_section_it_has() {
    let (left, right) = (purlin(narrow), purlin(fitted_narrow));
    for id in ["6.2.3.n.purlin-1", "6.2.5.m.purlin-1", "6.2.5.mz.purlin-1", "6.3.2.ltb.purlin-1", "6.3.3.int.purlin-1"] {
        let (stale, fitted) = (row(&left, id).utilization, row(&right, id).utilization);
        assert!(stale >= fitted * (1.0 - 1e-9), "{id}: {stale} with the old plate width, {fitted} with the one that fits");
    }
    assert!(row(&left, "6.2.5.m.purlin-1").utilization > 1.3 * row(&purlin(|_| {}), "6.2.5.m.purlin-1").utilization, "a flange of 40 instead of 70 mm");
}

#[test]
fn the_web_of_a_hollow_section_bent_about_z_is_evenly_compressed() {
    let web = row(&purlin(hollow), "6.1.4.class.purlin-1.web");
    let epsilon = (250.0f64 / 250.0).sqrt();
    assert!(web.computed.value > 0.4 * 98.0 / epsilon * 1.05, "β/ε = {} is that of pure bending about y", web.computed.value);
}

#[test]
fn a_transverse_weld_reduces_the_cross_section_it_crosses() {
    let (plain, welded) = (row(&purlin(|_| {}), "6.2.3.n.post-chs"), row(&purlin(crossed), "6.2.3.n.post-chs"));
    let area = std::f64::consts::PI / 4.0 * (0.1683f64.powi(2) - 0.1583f64.powi(2));
    by_hand(welded.limit.value, area * 0.64 * 290.0e6 / 1.25, "N_t,Rd = A·ρ_u,haz·f_u/γ_M2");
    assert!(welded.limit.value < plain.limit.value);
}

#[test]
fn the_heat_of_a_weld_reaches_both_ends_of_the_web_and_the_junctions() {
    let section = &En1999Snapshot::compliant_roof_purlin().sections[0];
    let area = |haz_rho: Option<f64>| part_1_1::props(section, &part_1_1::EffCtx { f_o_pa: 260.0e6, class_a: true, eta_web: 1.0, local: false, haz_rho, haz_extents: &[] }).a;
    let heated = 4.0 * 0.031 * 0.010 + (0.035 + 0.025) * 0.008 + 2.0 * 0.008 * 0.010;
    by_hand(area(None) - area(Some(0.48)), 0.52 * heated, "area lost beside the welds");
}

#[test]
fn compression_and_bending_add_up_with_the_exponent_of_the_standard() {
    let document = purlin(compressed);
    let (n, m, mz, both) = (row(&document, "6.3.1.fb.z.purlin-1").utilization, row(&document, "6.3.2.ltb.purlin-1").utilization, row(&document, "6.2.5.mz.purlin-1").utilization, row(&document, "6.3.3.int.purlin-1").utilization);
    assert!(n > 0.02 && both > n + m, "{both} against {n} + {m}");
    assert!(both <= n.powf(0.8) + m + mz.powf(0.8) + 1e-6);
}

#[test]
fn a_high_shear_force_reduces_the_interaction_of_axial_force_and_bending() {
    let nm = |v: f64| row(&purlin(|d| for action in &mut d.members[0].actions { action.v_z_k = v; }), "6.2.9.nm.purlin-1").utilization;
    assert!(nm(26_000.0) > nm(200.0) * 1.01);
}

#[test]
fn joints_carry_what_the_closed_forms_say() {
    let (metal, _) = joints::weld_resistance_per_length(0.005, 0.63, 190.0e6, 310.0e6, 0.6, 1.25, 1.25);
    by_hand(metal, 190.0e6 * 0.005 / (3.0f64.sqrt() * 1.25), "weld metal in shear");
    let group = |rows: u32, per_row: u32| purlin(|d| {
        let c = &mut d.connections[0];
        c.kind = ConnectionKind::Bolted;
        (c.bolts.rows, c.bolts.bolts_per_row, c.bolts.pitch, c.bolts.gauge) = (rows, per_row, 0.070, 0.040);
        for (action, m_z) in c.actions.iter_mut().zip([1_000.0, 0.0]) { (action.n_k, action.m_y_k, action.m_z_k, action.g_k_line, action.q_k_line) = (0.0, 0.0, m_z, 0.0, 0.0); }
    });
    by_hand(row(&group(4, 2), "8.5.tension.support-weld").computed.value, 1_000.0 * 1.35 * 6.25, "M_z over the gauge of 4 × 2 bolts");
}

#[test]
fn buckling_in_fire_takes_the_cold_slenderness_and_the_creep_factor() {
    let fire = |theta: f64| purlin(|d| {
        compressed(d);
        d.fire_insulations.clear();
        (d.fire_scenarios[0].theta_a, d.fire_scenarios[0].duration_s) = (theta, 1.0);
    });
    let (cold, hot) = (row(&fire(20.0), "1-2.fire.buckling.fire-1").utilization, row(&fire(200.0), "1-2.fire.buckling.fire-1").utilization);
    assert!(hot >= cold / part_1_2::k_theta(200.0) * 0.98, "{hot} at 200 °C against {cold} at 20 °C: the strength halves and the slenderness never helps");
    assert!(cold > row(&fire(20.0), "1-2.fire.fire-1").utilization, "buckling with bending is worse than the cross-section");
}

/// 📏️ Tables 3.2a and 3.2b as `(alloy, form, t [m], f_o, f_u [MPa])`, `None` where the table ends or lists no such product.
#[test]
fn a_wall_beyond_the_thickness_table_has_no_strength() {
    use semio_s_artifact_norm_en1999_model::ProductForm as F;
    for (alloy, form, t, strengths) in [
        ("aw6060-t6", F::ExtrudedProfile, 0.015, Some((140.0, 170.0))), ("aw6060-t6", F::ExtrudedProfile, 0.016, None), ("aw6060-t6", F::DrawnTube, 0.020, Some((160.0, 215.0))), ("aw6060-t6", F::Sheet, 0.005, None),
        ("aw6060-t66", F::ExtrudedTube, 0.003, Some((160.0, 215.0))), ("aw6060-t66", F::ExtrudedTube, 0.004, None), ("aw6060-t66", F::ExtrudedProfile, 0.004, Some((150.0, 195.0))),
        ("aw6082-t6", F::ExtrudedProfile, 0.015, Some((260.0, 310.0))), ("aw6082-t6", F::ExtrudedProfile, 0.016, None), ("aw6082-t6", F::ExtrudedBar, 0.016, Some((250.0, 295.0))),
        ("aw6082-t6", F::DrawnTube, 0.010, Some((240.0, 310.0))), ("aw6082-t6", F::Sheet, 0.010, Some((255.0, 300.0))), ("aw6082-t6", F::Sheet, 0.020, Some((240.0, 295.0))),
        ("aw5083-h111", F::Sheet, 0.050, Some((125.0, 275.0))), ("aw5083-h111", F::Sheet, 0.060, Some((115.0, 270.0))), ("aw5083-h111", F::Sheet, 0.081, None), ("aw5083-o", F::ExtrudedProfile, 0.010, Some((110.0, 270.0))),
    ] {
        assert_eq!(part_1_1::resolve_alloy_for_thickness(alloy, form, t).map(|a| (a.f_o_pa / 1.0e6, a.f_u_pa / 1.0e6)), strengths, "{alloy} {form:?} {t}");
    }
}

/// 🔥️ The footnote of Table 3.2: 6xxx lose 0.8 for TIG and 0.8 beyond the covered thickness, 5083-H111 0.9 beyond it, 5083-O nothing.
#[test]
fn haz_strengths_fall_for_tig_and_beyond_their_thickness() {
    use semio_s_artifact_norm_en1999_model::ProductForm as F;
    for (alloy, form, t, tig, factor) in [
        ("aw6061-t6", F::ExtrudedProfile, 0.015, false, 1.0), ("aw6061-t6", F::ExtrudedProfile, 0.016, false, 0.8), ("aw6061-t6", F::ExtrudedProfile, 0.006, true, 0.8), ("aw6061-t6", F::ExtrudedProfile, 0.008, true, 0.64),
        ("aw5083-h111", F::Sheet, 0.006, true, 1.0), ("aw5083-h111", F::Sheet, 0.008, true, 0.9), ("aw5083-h111", F::Sheet, 0.016, false, 0.9), ("aw5083-o", F::Sheet, 0.016, true, 1.0),
    ] {
        let base = part_1_1::resolve_alloy(alloy, form).expect("alloy");
        let beside = base.beside_a_weld(t, tig);
        assert!((beside.rho_o_haz - base.rho_o_haz * factor).abs() < 1e-12 && (beside.rho_u_haz - base.rho_u_haz * factor).abs() < 1e-12, "{alloy} {t} {tig}");
        assert_eq!((beside.f_o_pa, beside.f_u_pa), (base.f_o_pa, base.f_u_pa));
    }
    let doc = En1999Snapshot::compliant_roof_purlin();
    let mut section = doc.sections[0].clone();
    section.elements.iter_mut().for_each(|e| (e.welded, e.weld_process) = (true, semio_s_artifact_norm_en1999_model::WeldProcess::Mig));
    let mig = part_1_1::resolve_alloy_for_section("aw6082-t6", F::ExtrudedProfile, &section).expect("alloy");
    section.elements[0].weld_process = semio_s_artifact_norm_en1999_model::WeldProcess::Tig;
    let tig = part_1_1::resolve_alloy_for_section("aw6082-t6", F::ExtrudedProfile, &section).expect("alloy");
    assert!(tig.rho_o_haz <= 0.8 * mig.rho_o_haz + 1e-12, "one TIG weld lowers the HAZ strength of the section");
}

/// 🔥️ Table 8.8: the weld metal follows the filler and the parent alloy, and a pair the table leaves out fails with its own row.
#[test]
fn the_weld_metal_follows_the_parent_alloy() {
    for (filler, alloy, f_w) in [("5356", "aw5083-o", Some(240.0)), ("4043", "aw5083-o", None), ("5183", "aw6082-t6", Some(210.0)), ("4043", "aw6082-t6", Some(190.0)), ("5356", "aw6060-t66", Some(160.0)), ("4043", "aw6063-t6", Some(150.0)), ("5356", "aw6061-t6", Some(190.0)), ("other", "aw6061-t6", Some(170.0))] {
        assert_eq!(joints::filler_fw_pa(filler, alloy).map(|f| f / 1.0e6), f_w, "{filler} on {alloy}");
    }
    let mut doc = En1999Snapshot::compliant_roof_purlin();
    let weld = doc.connections.iter().position(|c| matches!(c.kind, ConnectionKind::Welded | ConnectionKind::Combined)).expect("a weld");
    let material = doc.connections[weld].material_id.clone();
    doc.materials.iter_mut().filter(|m| m.id == material).for_each(|m| m.designation = "aw5083-o".into());
    let report = evaluate_structure(&doc);
    let id = &doc.connections[weld].id;
    assert!(report.checks.iter().any(|c| c.id == format!("en1999.8.6.filler.{id}") && c.status == CheckStatus::Fail && !c.remedies.is_empty()));
    assert!(!report.checks.iter().any(|c| c.id == format!("en1999.8.6.weld.{id}")));
}

/// 🪶️ A web plate of 4 mm in a section of 8 mm: the member rows take the thinner wall and an open row names both entries.
#[test]
fn a_plate_thinner_than_its_section_counts_with_its_own_thickness() {
    let thin = |section_too: bool| purlin(|d| {
        d.sections[0].elements[2].thickness = 0.004;
        if section_too { d.sections[0].web_thickness = 0.004; }
    });
    let (plate_only, both, base) = (thin(false), thin(true), purlin(|_| {}));
    for id in ["6.2.3.n.purlin-1", "6.2.5.m.purlin-1", "6.2.6.v.purlin-1"] {
        assert!((row(&plate_only, id).utilization - row(&both, id).utilization).abs() < 1e-12, "{id}");
        assert!(row(&plate_only, id).utilization > row(&base, id).utilization * 1.01, "{id}");
    }
    let open = row(&plate_only, "ref.input.plate-thickness.sec-i120.web");
    assert_eq!(open.status, CheckStatus::UnverifiedBasis);
    assert!(open.explanation.en.contains("4.0 mm") && open.explanation.de.contains("4,0 mm") && open.explanation.de.contains("8,0 mm"));
    assert!(evaluate_structure(&both).checks.iter().chain(&evaluate_structure(&base).checks).all(|c| !c.id.contains("plate-thickness")));
}

/// 🩹️ A wall that is raised only in the section leaves the members on the thinner plate, and the open row names the one entry that brings them along.
#[test]
fn the_open_row_brings_a_plate_along_that_did_not_follow_its_section() {
    let raised = |plate_too: bool| purlin(|d| {
        d.sections[0].web_thickness = 0.012;
        if plate_too { d.sections[0].elements[2].thickness = 0.012; }
    });
    let (stale, followed, base) = (raised(false), raised(true), purlin(|_| {}));
    let shear = |d: &En1999Snapshot| row(d, "6.2.6.v.purlin-1").utilization;
    assert!((shear(&stale) - shear(&base)).abs() < 1e-12 && shear(&followed) < shear(&base) * 0.9);
    let open = row(&stale, "ref.input.plate-thickness.sec-i120.web");
    assert!(open.remedies.iter().any(|r| r.applicable && r.target.path == "sections[id=sec-i120].elements[id=web].thickness" && (r.required.value - 0.012).abs() < 1e-12));
    assert!(evaluate_structure(&followed).checks.iter().all(|c| !c.id.contains("plate-thickness")));
}

/// 🕸️ The web remedy of an overloaded patch load names the section and its plate as one bundle with one thickness.
#[test]
fn the_web_remedy_raises_the_section_and_its_plate_together() {
    use semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json;
    let text = std::fs::read_to_string(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/web-panel-patch-fail/🔣️.json")).expect("fixture");
    let mut document = decode_en1999_snapshot_json(&text).expect("document");
    document.patch_loads[0].load = 300_000.0;
    let checks = evaluate_structure(&document).checks;
    let mut found = 0;
    for check in checks.iter().filter(|c| c.id.starts_with("en1999.6.7.5.web.")) {
        let webs: Vec<_> = check.remedies.iter().filter(|r| r.target.path.starts_with("sections[")).collect();
        if webs.is_empty() { continue; }
        found += 1;
        assert!(webs[0].target.path.ends_with(".webThickness") && webs.iter().any(|r| r.target.path.contains(".elements[")), "{}", check.id);
        let paths: Vec<_> = webs.iter().map(|r| r.target.path.clone()).collect();
        assert!(webs.iter().all(|r| r.options == paths && r.required.value == webs[0].required.value), "{}", check.id);
    }
    assert!(found > 0, "no patch load offers a thicker web");
}

/// 📏️ A remedy never asks for a wall Table 3.2 gives no strength, and makes up for a strength that falls with the thickness.
#[test]
fn a_thicker_plate_is_only_offered_where_the_table_gives_it_a_strength() {
    use semio_s_artifact_norm_en1999_model::ProductForm as F;
    assert_eq!(part_1_1::thickness_with_strength("aw6060-t6", F::ExtrudedProfile, false, 0.008, 0.012), Some(0.012));
    assert_eq!(part_1_1::thickness_with_strength("aw6060-t6", F::ExtrudedProfile, false, 0.008, 0.016), None);
    let heavier = part_1_1::thickness_with_strength("aw6061-t6", F::ExtrudedProfile, true, 0.014, 0.016).expect("within 25 mm");
    by_hand(heavier, 0.016 / 0.8, "the HAZ strength falls to 0.8 above 15 mm");
}

/// 🧱️ Above φ = 4 the stepwise temperature is too low, so the fire rows stay open and no thicker insulation is offered.
#[test]
fn a_heavy_insulation_leaves_the_fire_rows_open() {
    let with = |thickness: f64| {
        let mut doc = En1999Snapshot::compliant_roof_purlin();
        doc.fire_insulations = vec![semio_s_artifact_norm_en1999_model::FireInsulation { id: "ins-1".into(), fire_id: doc.fire_scenarios[0].id.clone(), thickness, conductivity: 0.2, specific_heat: 1700.0, density: 800.0 }];
        doc
    };
    for (thickness, heavy) in [(0.005, false), (0.060, true)] {
        let report = evaluate_structure(&with(thickness));
        for check in report.checks.iter().filter(|c| ["en1999.1-2.fire.fire-1", "en1999.1-2.fire.buckling.fire-1", "en1999.1-2.fire.ltb.fire-1"].contains(&c.id.as_str())) {
            assert_eq!(check.explanation.en.contains("insulation thickness"), heavy, "{}", check.id);
            assert_eq!(check.explanation.de.contains("Dicke der Bekleidung"), heavy, "{}", check.id);
            assert!(!heavy || check.status != CheckStatus::Pass, "{}", check.id);
            assert!(!heavy || !check.remedies.iter().any(|r| r.target.path.contains("fireInsulations")), "{}", check.id);
        }
    }
}
