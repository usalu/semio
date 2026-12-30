//! 🧭️ Every compressed member of EN 1999, cold, welded, on a free outline and in fire, is checked about both flexural axes with their own second moment and length and in torsion. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_model::{En1999Snapshot, SectionKind};
use semio_s_plugin_norm_compliance::{CheckResult, CheckStatus};

/// 🧱️ The first member of the example on a section of `kind`, compressed by 10 kN only, with the lengths `[L_y, L_z, L_T]` [m].
fn column(kind: SectionKind, lengths: [f64; 3]) -> En1999Snapshot {
    let mut doc = En1999Snapshot::compliant_roof_purlin();
    let member = &mut doc.members[0];
    [member.buckling_length_y, member.buckling_length_z, member.buckling_length_t] = lengths;
    member.actions.iter_mut().for_each(|a| (a.g_k_line, a.q_k_line, a.n_k, a.v_y_k, a.v_z_k, a.m_y_k, a.m_z_k) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0));
    member.actions[0].n_k = -10_000.0;
    let section = member.section_id.clone();
    doc.sections.iter_mut().filter(|s| s.id == section).for_each(|s| s.kind = kind);
    doc
}

fn utilisation(checks: &[CheckResult], id: &str) -> f64 {
    checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing")).utilization
}

#[test]
fn a_longer_length_about_either_axis_raises_every_row_that_reads_it() {
    let short = column(SectionKind::ExtrudedI, [1.0, 1.0, 1.0]);
    let (member, fire) = (short.members[0].id.clone(), short.fire_scenarios[0].id.clone());
    let (y, z, cold, hot) = (format!("en1999.6.3.1.fb.{member}"), format!("en1999.6.3.1.fb.z.{member}"), format!("en1999.6.3.3.int.{member}"), format!("en1999.1-2.fire.buckling.{fire}"));
    let base = evaluate_structure(&short).checks;
    for (lengths, raised, kept) in [([20.0, 1.0, 1.0], &y, &z), ([1.0, 8.0, 1.0], &z, &y)] {
        let long = evaluate_structure(&column(SectionKind::ExtrudedI, lengths)).checks;
        assert!(utilisation(&long, raised) > 1.5 * utilisation(&base, raised), "{raised}");
        assert_eq!(utilisation(&long, kept), utilisation(&base, kept), "{kept}");
        for id in [&cold, &hot] {
            assert!(utilisation(&long, id) > 1.2 * utilisation(&base, id), "{id} with {lengths:?}: {} against {}", utilisation(&long, id), utilisation(&base, id));
        }
    }
    let twisted = evaluate_structure(&column(SectionKind::ExtrudedI, [0.2, 0.2, 20.0])).checks;
    let held = evaluate_structure(&column(SectionKind::ExtrudedI, [0.2, 0.2, 0.2])).checks;
    assert!(utilisation(&twisted, &hot) > utilisation(&held, &hot), "torsional buckling counts in fire");
}

#[test]
fn an_angle_buckles_about_its_minor_principal_axis_with_the_longer_length() {
    let doc = column(SectionKind::Angle, [3.0, 1.0, 3.0]);
    let section = AluminiumSection { height: 0.1, width: 0.1, flange_thickness: 0.01, web_thickness: 0.01, ..doc.sections.iter().find(|s| s.id == doc.members[0].section_id).expect("section").clone() };
    let [(major, l_major), (minor, l_minor)] = flexure(&doc.members[0], &section);
    assert!((major - 2_865_833.3e-12).abs() < 1e-6 * major && (minor - 734_254.4e-12).abs() < 1e-6 * minor, "sectionproperties: 2865833.3 and 734254.4 mm⁴, here {major:e} and {minor:e}");
    assert_eq!((l_major, l_minor), (3.0, 3.0));
    let (area, i_y, i_z, ..) = part_1_1::section_geometry(&section);
    assert!(minor < i_y.min(i_z));
    let euler = std::f64::consts::PI.powi(2) * na_de::E_PA * minor / 9.0;
    assert!(n_cr_twist(&doc.members[0], &section, area, 3.0) <= euler * (1.0 + 1e-9), "the coupled load lies below the flexural one");
    let member = &doc.members[0].id;
    let rows: Vec<_> = evaluate_structure(&doc).checks.into_iter().filter(|c| c.id.starts_with("en1999.6.3.") && c.id.ends_with(member.as_str())).collect();
    assert!(rows.len() >= 5 && rows.iter().all(|c| c.status != CheckStatus::Pass && c.explanation.en.contains("principal axes of an angle are inclined") && c.explanation.de.contains("Hauptachsen eines Winkels")));
}

#[test]
fn the_twist_of_a_channel_couples_with_bending_and_enters_the_interaction() {
    let doc = column(SectionKind::Channel, [3.0, 1.0, 3.0]);
    let member = &doc.members[0];
    let section = doc.sections.iter().find(|s| s.id == member.section_id).expect("section");
    let (area, i_y, i_z, _, _, i_t, i_w) = part_1_1::section_geometry(section);
    let alone = part_1_1::n_cr_torsional(area, i_t, i_w, i_y, i_z, part_1_1::shear_centre_offset(section), 3.0);
    assert!(n_cr_twist(member, section, area, 3.0) < alone);
    let checks = evaluate_structure(&doc).checks;
    let of = |family: &str| utilisation(&checks, &format!("en1999.6.3.{family}.{}", member.id));
    assert!(of("3.int") >= of("1.tb") - 1e-12 && of("1.tb") > 0.0);
}

#[test]
fn a_compressed_sheet_says_that_its_buckling_over_the_span_is_not_checked() {
    let id = En1999Snapshot::compliant_roof_purlin().cold_formed[0].id.clone();
    for (n_k, open) in [(-100.0, true), (100.0, false)] {
        let mut doc = En1999Snapshot::compliant_roof_purlin();
        doc.cold_formed[0].actions.iter_mut().for_each(|a| a.n_k = n_k);
        for family in ["axial", "nm"] {
            let checks = evaluate_structure(&doc).checks;
            let row = checks.iter().find(|c| c.id == format!("en1999.1-4.{family}.{id}")).unwrap_or_else(|| panic!("{family}"));
            assert_eq!((row.explanation.en.contains("over its span is not"), row.explanation.de.contains("über seine Stützweite nicht")), (open, open), "{family}");
            assert!(!open || row.status != CheckStatus::Pass, "{family}");
        }
    }
}
