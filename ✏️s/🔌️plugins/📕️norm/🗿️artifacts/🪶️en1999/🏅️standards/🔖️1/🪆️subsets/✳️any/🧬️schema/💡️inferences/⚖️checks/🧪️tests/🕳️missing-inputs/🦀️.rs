//! 🕳️ Missing, empty and zero inputs of EN 1999: each one is refused or named, never passed as a demand of zero. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_model::{ActionKind, ConnectionKind, En1999Snapshot, FatigueCategory, FireInsulation, PatchLoad, PatchLoadPosition, RingStiffener, SectionKind, SheetProfile, SupportCondition, WeldDirection, WeldProcess, WeldRun};
use semio_s_plugin_norm_compliance::{CheckResult, CheckStatus};

fn checks_after(change: impl FnOnce(&mut En1999Snapshot)) -> Vec<CheckResult> {
    let mut doc = En1999Snapshot::compliant_roof_purlin();
    change(&mut doc);
    evaluate_structure(&doc).checks
}

fn assert_named(checks: &[CheckResult], id: &str, status: CheckStatus, field: &str) {
    let check = checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    assert_eq!(check.status, status, "{id}");
    assert!(check.subject.path.ends_with(field), "{id} names {}", check.subject.path);
    let remedy = check.remedies.first().unwrap_or_else(|| panic!("{id} has no remedy"));
    assert!(!remedy.applicable && !remedy.action.en.is_empty() && !remedy.action.de.is_empty(), "{id} proposes no value but says what to enter");
}

#[test]
fn a_complete_document_names_no_missing_input() {
    let checks = checks_after(|_| {});
    let named: Vec<_> = checks.iter().filter(|c| ["en1999.ref.actions.", "en1999.ref.input.", "en1999.ref.unread."].iter().any(|p| c.id.starts_with(p))).map(|c| &c.id).collect();
    assert!(named.is_empty(), "{named:?}");
}

#[test]
fn a_part_without_actions_fails_instead_of_passing_with_zero_effects() {
    let checks = checks_after(|d| {
        d.members[0].actions.clear();
        d.cold_formed[0].actions.clear();
        d.shells[0].actions.clear();
    });
    let doc = En1999Snapshot::compliant_roof_purlin();
    for id in [&doc.members[0].id, &doc.cold_formed[0].id, &doc.shells[0].id] {
        assert_named(&checks, &format!("en1999.ref.actions.{id}"), CheckStatus::Fail, ".actions");
    }
}

#[test]
fn actions_of_zero_or_of_fire_alone_count_as_missing() {
    let id = En1999Snapshot::compliant_roof_purlin().members[0].id.clone();
    let zero = checks_after(|d| for a in &mut d.members[0].actions {
        (a.g_k_line, a.q_k_line, a.n_k, a.v_y_k, a.v_z_k, a.m_y_k, a.m_z_k, a.torsion_k, a.local_load_k) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    });
    assert_named(&zero, &format!("en1999.ref.actions.{id}"), CheckStatus::Fail, ".actions");
    let fire = checks_after(|d| for a in &mut d.members[0].actions { a.kind = ActionKind::Fire; });
    assert_named(&fire, &format!("en1999.ref.actions.{id}"), CheckStatus::Fail, ".actions");
}

#[test]
fn a_connection_without_own_actions_takes_those_of_its_member() {
    let id = En1999Snapshot::compliant_roof_purlin().connections[0].id.clone();
    let checks = checks_after(|d| d.connections[0].actions.clear());
    assert!(!checks.iter().any(|c| c.id == format!("en1999.ref.actions.{id}")));
    for family in ["en1999.8.5.bolt", "en1999.8.6.weld"] {
        let check = checks.iter().find(|c| c.id == format!("{family}.{id}")).unwrap_or_else(|| panic!("{family}"));
        assert!(check.utilization > 0.0 && check.explanation.en.contains("has no actions of its own") && check.explanation.de.contains("hat keine eigenen Einwirkungen"), "{family}: {}", check.explanation.en);
    }
    let own = checks_after(|_| {});
    assert!(!own.iter().any(|c| c.explanation.en.contains("has no actions of its own")));
}

#[test]
fn a_zero_that_removes_a_check_is_refused() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let (member, connection, sheet, shell) = (&doc.members[0].id, &doc.connections[0].id, &doc.cold_formed[0].id, &doc.shells[0].id);
    let (fire, detail) = (&doc.fire_scenarios[0].id, &doc.fatigue_details[0].id);
    let checks = checks_after(|d| {
        d.members[0].length = 0.0;
        d.members[0].c1 = 0.0;
        d.members[0].restrained_ltb = false;
        d.connections[0].kind = ConnectionKind::Combined;
        d.connections[0].bolts.rows = 0;
        d.connections[0].bolts.bolts_per_row = 0;
        d.connections[0].welds.beta_w = 0.0;
        d.cold_formed[0].span = 0.0;
        d.shells[0].length = 0.0;
        d.shells[0].radius = 0.0;
        d.fire_scenarios[0].duration_s = 0.0;
        d.fatigue_details[0].n_cycles = 0.0;
        d.fatigue_details[0].delta_sigma_ed = 0.0;
    });
    for (tag, owner, field) in [
        ("length", member, ".length"), ("c1", member, ".c1"), ("bolt-rows", connection, ".bolts.rows"), ("bolts-per-row", connection, ".bolts.boltsPerRow"), ("beta-w", connection, ".welds.betaW"),
        ("span", sheet, ".span"), ("length", shell, ".length"), ("radius", shell, ".radius"), ("duration", fire, ".durationS"), ("cycles", detail, ".nCycles"), ("stress-range", detail, ".deltaSigmaEd"),
    ] {
        assert_named(&checks, &format!("en1999.ref.input.{tag}.{owner}"), CheckStatus::Fail, field);
    }
}

#[test]
fn a_negative_length_is_refused_under_its_field_name() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let checks = checks_after(|d| (d.members[0].length, d.cold_formed[0].span, d.shells[0].length) = (-2.0, -1.0, -1.0));
    for (tag, owner, field) in [("length", &doc.members[0].id, ".length"), ("span", &doc.cold_formed[0].id, ".span"), ("length", &doc.shells[0].id, ".length")] {
        assert_named(&checks, &format!("en1999.ref.input.{tag}.{owner}"), CheckStatus::Fail, field);
    }
}

#[test]
fn a_length_above_its_schema_bound_is_refused_once_under_its_field_name() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let checks = checks_after(|d| (d.members[0].length, d.cold_formed[0].span) = (10_001.0, 10_001.0));
    for (field, owner) in [("length", &doc.members[0].id), ("span", &doc.cold_formed[0].id)] {
        let id = format!("en1999.ref.input.{field}.{owner}");
        assert_named(&checks, &id, CheckStatus::Fail, &format!(".{field}"));
        assert_eq!(checks.iter().filter(|c| c.id == id).count(), 1, "{id}");
    }
}

#[test]
fn a_load_that_no_check_reads_is_named() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let checks = checks_after(|d| {
        for a in [&mut d.connections[0].actions[0], &mut d.cold_formed[0].actions[0], &mut d.shells[0].actions[0]] {
            a.torsion_k = 100.0;
            a.local_load_k = 200.0;
        }
        d.connections[0].kind = ConnectionKind::Pinned;
        d.connections[0].actions[0].m_y_k = 300.0;
        d.connections[0].load_eccentricity = 0.02;
    });
    for (owner, action) in [(&doc.connections[0].id, &doc.connections[0].actions[0].id), (&doc.cold_formed[0].id, &doc.cold_formed[0].actions[0].id), (&doc.shells[0].id, &doc.shells[0].actions[0].id)] {
        assert_named(&checks, &format!("en1999.ref.unread.torsion.{owner}.{action}"), CheckStatus::UnverifiedBasis, ".torsionK");
        assert_named(&checks, &format!("en1999.ref.unread.local-load.{owner}.{action}"), CheckStatus::UnverifiedBasis, ".localLoadK");
    }
    let (connection, action) = (&doc.connections[0].id, &doc.connections[0].actions[0].id);
    assert_named(&checks, &format!("en1999.ref.unread.moment-y.{connection}.{action}"), CheckStatus::UnverifiedBasis, ".mYK");
    assert_named(&checks, &format!("en1999.ref.unread.eccentricity.{connection}"), CheckStatus::UnverifiedBasis, ".loadEccentricity");
}

#[test]
fn a_fatigue_site_without_a_stress_range_fails() {
    let member = En1999Snapshot::compliant_roof_purlin().members[0].id.clone();
    let checks = checks_after(|d| {
        d.fatigue_details.clear();
        d.fatigue_categories = vec![FatigueCategory { id: "site".into(), member_id: member, element_id: String::new(), detail_category: "71".into(), detail_type: semio_s_artifact_norm_en1999_model::DetailType::ButtWeld, location_x: 1.0, m1: 4.3, m2: 6.3 }];
    });
    assert_named(&checks, "en1999.1-3.fat.category.site", CheckStatus::Fail, ".detailCategory");
}

#[test]
fn a_value_outside_its_schema_bound_fails_under_its_field_name() {
    let insulation = |field: &str, value: f64| {
        let mut row = FireInsulation { id: "ins-1".into(), fire_id: En1999Snapshot::compliant_roof_purlin().fire_scenarios[0].id.clone(), thickness: 0.02, conductivity: 0.2, specific_heat: 1700.0, density: 800.0 };
        match field { "thickness" => row.thickness = value, "conductivity" => row.conductivity = value, "specificHeat" => row.specific_heat = value, _ => row.density = value }
        row
    };
    let profile = |field: &str, value: f64| {
        let mut row = SheetProfile { id: "prof-1".into(), sheet_id: En1999Snapshot::compliant_roof_purlin().cold_formed[0].id.clone(), pitch: 0.2, top_flange: 0.06, bottom_flange: 0.06, web_height: 0.04 };
        match field { "pitch" => row.pitch = value, "topFlange" => row.top_flange = value, "bottomFlange" => row.bottom_flange = value, _ => row.web_height = value }
        row
    };
    for field in ["thickness", "conductivity", "specificHeat", "density"] {
        for value in [0.0, -1.0, 100_001.0] {
            let checks = checks_after(|d| d.fire_insulations = vec![insulation(field, value)]);
            assert_named(&checks, "en1999.1-2.insulation.ins-1", CheckStatus::Fail, &format!(".{field}"));
        }
    }
    for field in ["pitch", "topFlange", "bottomFlange", "webHeight"] {
        for value in [0.0, -1.0, 10_001.0] {
            let checks = checks_after(|d| d.sheet_profiles = vec![profile(field, value)]);
            assert_named(&checks, "en1999.1-4.profile.prof-1", CheckStatus::Fail, &format!(".{field}"));
        }
    }
    let valid = checks_after(|d| {
        d.fire_insulations = vec![insulation("density", 800.0)];
        d.sheet_profiles = vec![profile("pitch", 0.2)];
    });
    for id in ["en1999.1-2.insulation.ins-1", "en1999.1-4.profile.prof-1"] {
        assert_eq!(valid.iter().find(|c| c.id == id).map(|c| c.status), Some(CheckStatus::Info), "{id}");
    }
}

#[test]
fn an_entered_row_outside_the_scope_of_its_rule_is_unverified() {
    let checks = checks_after(|d| {
        d.sections.iter_mut().for_each(|s| s.kind = SectionKind::Chs);
        d.patch_loads = vec![PatchLoad { id: "patch-1".into(), subject_id: d.members[0].id.clone(), position: PatchLoadPosition::Interior, x: 1.0, bearing_length: 0.05, web_height: 0.0, web_angle: 0.0, corner_radius: 0.0, load: 1.0e3 }];
    });
    assert_eq!(checks.iter().find(|c| c.id == "en1999.6.7.5.web.patch-1").map(|c| c.status), Some(CheckStatus::UnverifiedBasis));
    let id = En1999Snapshot::compliant_roof_purlin().fire_scenarios[0].id.clone();
    let fire = checks_after(|d| d.sections.iter_mut().for_each(|s| s.kind = SectionKind::Free));
    assert_eq!(fire.iter().find(|c| c.id == format!("en1999.1-2.fire.{id}")).map(|c| c.status), Some(CheckStatus::UnverifiedBasis));
}

#[test]
fn a_dimension_of_zero_is_refused_under_its_field_name() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let section = doc.members[0].section_id.clone();
    let at = |d: &En1999Snapshot| d.sections.iter().position(|s| s.id == section).expect("section of the member");
    let plate = doc.sections[at(&doc)].elements[0].id.clone();
    let checks = checks_after(|d| {
        let i = at(d);
        (d.sections[i].height, d.sections[i].width, d.sections[i].flange_thickness, d.sections[i].web_thickness) = (0.0, 0.0, 0.0, 0.0);
        (d.sections[i].elements[0].width, d.sections[i].elements[0].thickness) = (0.0, 0.0);
        (d.cold_formed[0].thickness, d.cold_formed[0].width, d.shells[0].thickness) = (0.0, 0.0, 0.0);
        d.ring_stiffeners = vec![RingStiffener { id: "ring-0".into(), shell_id: d.shells[0].id.clone(), x: 0.5 * d.shells[0].length, depth: 0.0, thickness: 0.0, internal: false }];
    });
    let (sheet, shell) = (&doc.cold_formed[0].id, &doc.shells[0].id);
    for (id, field) in [
        (format!("height.{section}"), ".height"), (format!("width.{section}"), ".width"), (format!("flange-thickness.{section}"), ".flangeThickness"), (format!("web-thickness.{section}"), ".webThickness"),
        (format!("element-width.{plate}.{section}"), ".width"), (format!("element-thickness.{plate}.{section}"), ".thickness"),
        (format!("thickness.{sheet}"), ".thickness"), (format!("width.{sheet}"), ".width"), (format!("thickness.{shell}"), ".thickness"),
        ("ring-depth.ring-0".into(), ".depth"), ("ring-thickness.ring-0".into(), ".thickness"),
    ] {
        assert_named(&checks, &format!("en1999.ref.input.{id}"), CheckStatus::Fail, field);
    }
}

#[test]
fn a_section_without_the_plate_elements_of_its_shape_stays_unverified() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let section = doc.members[0].section_id.clone();
    let id = format!("en1999.6.1.4.unclassified.{section}");
    for outstand in [false, true] {
        let checks = checks_after(|d| d.sections.iter_mut().filter(|s| s.id == section).for_each(|s| s.elements.retain(|e| e.outstand != outstand)));
        assert_named(&checks, &id, CheckStatus::UnverifiedBasis, ".elements");
        let text = &checks.iter().find(|c| c.id == id).expect("row").explanation;
        assert!(text.en.contains(if outstand { "outstand" } else { "internal" }) && text.de.contains(if outstand { "auskragende" } else { "beidseitig gestützte" }), "{}", text.de);
    }
    assert!(!checks_after(|_| {}).iter().any(|c| c.id == id));
}

#[test]
fn no_row_of_a_member_passes_on_the_class_of_plates_that_are_not_entered() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let (member, section, fire) = (&doc.members[0].id, &doc.members[0].section_id, &doc.fire_scenarios[0].id);
    let rows = [format!("en1999.6.2.5.m.{member}"), format!("en1999.6.3.1.fb.{member}"), format!("en1999.6.3.2.ltb.{member}"), format!("en1999.7.2.stress.{member}"), format!("en1999.1-2.fire.{fire}")];
    let named = |checks: &[CheckResult], id: &str| {
        let text = &checks.iter().find(|c| c.id == *id).unwrap_or_else(|| panic!("{id} is missing")).explanation;
        (text.en.contains(&format!("section '{section}' has no internal plate element")), text.en.contains(&format!("section '{section}' has no outstand plate element")), text.de.contains(&format!("der Querschnitt '{section}' hat keine")))
    };
    for (internal, outstand) in [(true, true), (true, false), (false, true)] {
        let checks = checks_after(|d| d.sections.iter_mut().filter(|s| s.id == *section).for_each(|s| s.elements.retain(|e| if e.outstand { !outstand } else { !internal })));
        for id in &rows {
            assert_eq!(named(&checks, id), (internal, outstand, true), "{id}");
        }
        let passed: Vec<_> = checks.iter().filter(|c| c.status == CheckStatus::Pass && (c.id.ends_with(&format!(".{member}")) || c.id.starts_with("en1999.1-2.fire."))).map(|c| &c.id).collect();
        assert!(passed.is_empty(), "{passed:?}");
    }
    let complete = checks_after(|_| {});
    assert!(rows.iter().all(|id| named(&complete, id) == (false, false, false)));
}

#[test]
fn a_zero_that_favours_a_check_stays_open_and_never_hides_a_proven_failure() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let (member, action, fire, sheet) = (&doc.members[0].id, &doc.members[0].actions[0].id, &doc.fire_scenarios[0].id, &doc.cold_formed[0].id);
    let patch = |id: &str, subject: &str| PatchLoad { id: id.into(), subject_id: subject.into(), position: PatchLoadPosition::Interior, x: 1.0, bearing_length: 0.05, web_height: 0.0, web_angle: 0.0, corner_radius: 0.0, load: 0.0 };
    let forget = |d: &mut En1999Snapshot| {
        let mut wind = d.members[0].actions[0].clone();
        wind.id = "forgotten".into();
        (wind.g_k_line, wind.q_k_line, wind.n_k, wind.v_y_k, wind.v_z_k, wind.m_y_k, wind.m_z_k, wind.torsion_k, wind.local_load_k) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        d.members[0].actions.push(wind);
        d.weld_runs.clear();
        (d.members[0].transverse_weld, d.members[0].transverse_weld_offset) = (true, 0.0);
        d.fire_scenarios[0].theta_a = 0.0;
        d.patch_loads = vec![patch("patch-web", member), patch("patch-rib", sheet)];
    };
    let checks = checks_after(forget);
    for (id, field) in [
        (format!("en1999.ref.input.action.{member}.forgotten"), "actions[id=forgotten]"),
        (format!("en1999.ref.input.transverse-weld-offset.{member}"), ".transverseWeldOffset"),
        (format!("en1999.ref.input.theta-a.{fire}"), ".thetaA"),
        ("en1999.ref.input.corner-radius.patch-rib".into(), ".cornerRadius"),
        ("en1999.6.7.5.web.patch-web".into(), ".load"),
        ("en1999.1-4.web-crippling.patch-rib".into(), ".load"),
    ] {
        assert_named(&checks, &id, CheckStatus::UnverifiedBasis, field);
    }
    let overloaded = checks_after(|d| {
        forget(d);
        d.members[0].actions.iter_mut().filter(|a| a.id == *action).for_each(|a| a.m_y_k = 1.0e6);
    });
    let bending = overloaded.iter().find(|c| c.id == format!("en1999.6.2.5.m.{member}")).expect("bending row");
    assert_eq!(bending.status, CheckStatus::Fail, "the entered values alone prove this failure");
}

#[test]
fn a_transverse_weld_run_at_position_zero_stays_open() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let section = doc.sections.iter().find(|s| s.id == doc.members[0].section_id).expect("section");
    let run = |start: f64| WeldRun { id: "run-0".into(), member_id: doc.members[0].id.clone(), element_id: section.elements[0].id.clone(), start, length: 0.0, offset: 0.0, throat: 0.004, process: WeldProcess::Mig, t_junction: false, direction: WeldDirection::Transverse, haz_extent: 0.0 };
    assert_named(&checks_after(|d| d.weld_runs = vec![run(0.0)]), "en1999.ref.weldrun.position.run-0", CheckStatus::UnverifiedBasis, ".start");
    assert!(!checks_after(|d| d.weld_runs = vec![run(1.0)]).iter().any(|c| c.id == "en1999.ref.weldrun.position.run-0"));
}

#[test]
fn a_row_of_entered_values_informs_and_never_passes() {
    let checks = checks_after(|d| d.fire_insulations.clear());
    for prefix in ["en1999.1-3.fat.site-location.", "en1999.6.7.6.web-position.", "en1999.1-5.stiffener-position.", "en1999.1-5.regime.", "en1999.1-2.insulation.", "en1999.1-4.profile."] {
        assert!(checks.iter().filter(|c| c.id.starts_with(prefix)).all(|c| c.status != CheckStatus::Pass), "{prefix}");
    }
}

#[test]
fn a_member_whose_effects_are_incomplete_passes_no_check() {
    let member = En1999Snapshot::compliant_roof_purlin().members[0].id.clone();
    let checks = checks_after(|d| d.members[0].actions.iter_mut().for_each(|a| if a.kind == ActionKind::Permanent { a.kind = ActionKind::Imposed }));
    let rated: Vec<_> = checks.iter().filter(|c| c.subject.entity_id == member && c.rated_utilisation().is_some()).collect();
    assert!(!rated.is_empty());
    assert!(rated.iter().all(|c| !matches!(c.status, CheckStatus::Pass)), "{:?}", rated.iter().find(|c| c.status == CheckStatus::Pass).map(|c| &c.id));
    assert!(rated.iter().any(|c| c.explanation.en.contains("self-weight") && c.explanation.de.contains("Eigengewicht")));
}

#[test]
fn a_shell_outside_the_medium_length_range_leaves_the_hoop_and_shear_rows_open() {
    let checks = checks_after(|d| d.shells.iter_mut().for_each(|s| s.length = 1.5 * (s.radius * s.thickness).sqrt()));
    for prefix in ["en1999.1-5.ring.", "en1999.1-5.shear.", "en1999.1-5.int."] {
        let check = checks.iter().find(|c| c.id.starts_with(prefix)).unwrap_or_else(|| panic!("{prefix}"));
        assert!(check.status != CheckStatus::Pass && check.explanation.en.contains("medium-length") && check.explanation.de.contains("mittlerer Länge"), "{}", check.id);
    }
    assert!(checks.iter().filter(|c| c.id.starts_with("en1999.1-5.regime.")).all(|c| c.status == CheckStatus::Info && c.rated_utilisation().is_none()));
}

#[test]
fn a_count_or_duration_outside_our_model_leaves_a_named_open_row_and_computes_nothing() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let (conn, fire) = (doc.connections[0].id.clone(), doc.fire_scenarios[0].id.clone());
    for count in [joints::MAX_FASTENER_LINES + 1, 1_000_000_000, u32::MAX] {
        let checks = checks_after(|d| (d.connections[0].kind, d.connections[0].bolts.rows, d.connections[0].bolts.bolts_per_row) = (ConnectionKind::Bolted, count, count));
        assert_named(&checks, &format!("en1999.ref.input.bolt-rows.{conn}"), CheckStatus::UnverifiedBasis, ".bolts.rows");
        assert_named(&checks, &format!("en1999.ref.input.bolts-per-row.{conn}"), CheckStatus::UnverifiedBasis, ".bolts.boltsPerRow");
        assert!(!checks.iter().any(|c| c.subject.entity_id == conn && c.status == CheckStatus::Pass), "{count}");
    }
    for duration in [1.0e9, f64::MAX] {
        let checks = checks_after(|d| d.fire_scenarios[0].duration_s = duration);
        assert_named(&checks, &format!("en1999.ref.input.duration.{fire}"), CheckStatus::UnverifiedBasis, ".durationS");
        assert!(!checks.iter().any(|c| c.subject.entity_id == fire && c.status == CheckStatus::Pass), "{duration}");
    }
    let largest = checks_after(|d| {
        (d.connections[0].kind, d.connections[0].bolts.rows, d.connections[0].bolts.bolts_per_row) = (ConnectionKind::Bolted, joints::MAX_FASTENER_LINES, 1);
        d.fire_scenarios[0].duration_s = part_1_2::MAX_FIRE_DURATION_S;
    });
    assert!(!largest.iter().any(|c| c.explanation.en.contains("outside the range of our model")));
}

/// 📏️ The first member of the example with its end conditions, axial force [N] and buckling lengths [m] (0: not entered).
fn column(support: SupportCondition, n_k: f64, m_z_k: f64, lengths: [f64; 3]) -> Vec<CheckResult> {
    checks_after(|d| {
        let member = &mut d.members[0];
        (member.support, member.buckling_length_y, member.buckling_length_z, member.buckling_length_t) = (support, lengths[0], lengths[1], lengths[2]);
        member.actions.iter_mut().for_each(|a| (a.n_k, a.m_z_k) = (0.0, 0.0));
        (member.actions[0].n_k, member.actions[0].m_z_k) = (n_k, m_z_k);
    })
}

#[test]
fn a_row_on_an_assumed_favourable_buckling_length_is_open_and_names_its_field() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let (member, length, fire) = (doc.members[0].id.clone(), doc.members[0].length, doc.fire_scenarios[0].id.clone());
    let find = |checks: &[CheckResult], id: &str| checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing")).clone();
    let asked = |check: &CheckResult| check.remedies.iter().filter(|r| !r.applicable && r.target.path.contains("].bucklingLength")).map(|r| r.target.path.rsplit_once('.').expect("field").1.to_owned()).collect::<Vec<_>>();
    let rows = [
        (format!("en1999.6.3.1.fb.{member}"), vec!["bucklingLengthY"]),
        (format!("en1999.6.3.1.fb.z.{member}"), vec!["bucklingLengthZ"]),
        (format!("en1999.6.3.1.tb.{member}"), vec!["bucklingLengthT"]),
        (format!("en1999.6.3.3.int.{member}"), vec!["bucklingLengthY", "bucklingLengthZ"]),
        (format!("en1999.1-2.fire.buckling.{fire}"), vec!["bucklingLengthY", "bucklingLengthZ", "bucklingLengthT"]),
    ];
    let assumed = column(SupportCondition::Continuous, -100.0, 0.0, [0.0; 3]);
    let entered = column(SupportCondition::Continuous, -100.0, 0.0, [0.7 * length; 3]);
    let pinned = column(SupportCondition::SimplySupported, -100.0, 0.0, [0.0; 3]);
    let shown = format!("{:.2} m = 0.7·L", 0.7 * length);
    for (id, fields) in &rows {
        let row = find(&assumed, id);
        assert!(row.status != CheckStatus::Pass && row.utilization > 0.0, "{id}");
        assert!(row.explanation.en.contains(&shown) && row.explanation.en.contains("assumption") && row.explanation.de.contains(&shown.replace('.', ",")) && row.explanation.de.contains("Annahme"), "{id}: {}", row.explanation.de);
        assert_eq!(&asked(&row), fields, "{id}");
        let given = find(&entered, id);
        assert!((given.utilization - row.utilization).abs() < 1e-9 * row.utilization, "{id}: the assumption is the length shown");
        assert!(!given.explanation.en.contains("assumption") && asked(&given).is_empty(), "{id}");
        let held = find(&pinned, id);
        assert!(held.explanation.en.contains("= 1.0·L is an assumption") && held.explanation.de.contains("= 1,0·L ist eine Annahme") && asked(&held).is_empty(), "{id}: {}", held.explanation.en);
    }
}

#[test]
fn an_assumed_buckling_length_hides_no_failure_and_does_not_matter_in_tension() {
    let id = En1999Snapshot::compliant_roof_purlin().members[0].id.clone();
    let row = |checks: Vec<CheckResult>, family: &str| checks.into_iter().find(|c| c.id == format!("en1999.6.3.{family}.{id}")).unwrap_or_else(|| panic!("{family}"));
    let failed = row(column(SupportCondition::Continuous, -5.0e6, 0.0, [0.0; 3]), "1.fb.z");
    assert!(failed.status == CheckStatus::Fail && failed.explanation.en.contains("assumption") && failed.remedies.iter().any(|r| r.applicable));
    for (m_z_k, named) in [(0.0, false), (10.0, true)] {
        let pulled = || column(SupportCondition::Continuous, 100.0, m_z_k, [0.0; 3]);
        assert!(!row(pulled(), "1.fb.z").explanation.en.contains("is an assumption"));
        assert_eq!(row(pulled(), "3.int").explanation.en.contains("is an assumption"), named, "M_z,k = {m_z_k}");
    }
}

#[test]
fn torsional_buckling_of_a_free_outline_rests_on_all_three_lengths() {
    let mut doc = En1999Snapshot::full_showcase();
    let member = doc.members.iter_mut().find(|m| m.id == "purlin-free").expect("free outline member");
    (member.support, member.buckling_length_y, member.buckling_length_z, member.buckling_length_t) = (SupportCondition::Continuous, 0.0, 0.0, 0.0);
    member.actions.iter_mut().for_each(|a| a.n_k = -100.0);
    let checks = evaluate_structure(&doc).checks;
    for family in ["1.tb", "3.int"] {
        let check = checks.iter().find(|c| c.id == format!("en1999.6.3.{family}.purlin-free")).unwrap_or_else(|| panic!("{family}"));
        assert!(check.status != CheckStatus::Pass && check.explanation.en.contains("L_cr,y = L_cr,z = L_cr,T = "), "{}", check.explanation.en);
        assert_eq!(check.remedies.iter().filter(|r| r.target.path.contains("].bucklingLength")).count(), if check.status == CheckStatus::Fail { 0 } else { 3 }, "{family}");
    }
}

/// 🪝️ The checks of the example whose first member carries the end moment `m_y_k` [N·m] and the line load `g_k` [N/m] with the lateral-torsional length `ltb` [m] (0: not entered).
fn beam(support: SupportCondition, g_k: f64, m_y_k: f64, ltb: f64, held: bool) -> Vec<CheckResult> {
    checks_after(|d| {
        let member = &mut d.members[0];
        (member.support, member.ltb_length, member.restrained_ltb) = (support, ltb, held);
        member.actions.iter_mut().for_each(|a| (a.g_k_line, a.q_k_line, a.n_k, a.v_y_k, a.v_z_k, a.m_y_k, a.m_z_k, a.torsion_k, a.local_load_k) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0));
        (member.actions[0].g_k_line, member.actions[0].m_y_k) = (g_k, m_y_k);
    })
}

#[test]
fn an_assumed_lateral_torsional_length_is_named_and_opens_the_row_where_it_can_be_favourable() {
    use SupportCondition::{Cantilever, Continuous, SimplySupported};
    let doc = En1999Snapshot::compliant_roof_purlin();
    let (member, length, fire) = (doc.members[0].id.clone(), doc.members[0].length, doc.fire_scenarios[0].id.clone());
    let rows = [format!("en1999.6.3.2.ltb.{member}"), format!("en1999.6.3.3.int.{member}"), format!("en1999.1-2.fire.ltb.{fire}")];
    let field = format!("members[id={member}].ltbLength");
    let cases = [
        (Cantilever, 0.0, 10.0, 0.0, false, true, "one end is free"),
        (SimplySupported, 5.0, 0.0, 0.0, false, true, "the height at which the transverse load acts"),
        (Continuous, 5.0, 0.0, 0.0, false, true, "the height at which the transverse load acts"),
        (SimplySupported, 0.0, 10.0, 0.0, false, true, ""),
        (Cantilever, 0.0, 10.0, length, false, false, ""),
        (Cantilever, 0.0, 10.0, 0.0, true, false, ""),
    ];
    for (support, g_k, m_y_k, ltb, held, named, why) in cases {
        let checks = beam(support, g_k, m_y_k, ltb, held);
        for id in &rows {
            let row = checks.iter().find(|c| c.id == *id).unwrap_or_else(|| panic!("{id} is missing"));
            let (en, de) = (&row.explanation.en, &row.explanation.de);
            assert!(row.utilization > 0.0 && row.status != CheckStatus::Fail, "{id}: {}", row.utilization);
            assert_eq!(en.contains(&format!("L_LT = {length:.2} m = 1.0·L is an assumption")), named, "{id}: {en}");
            assert_eq!(de.contains("keine Gabellagerungslänge eingegeben"), named, "{id}: {de}");
            assert_eq!(row.remedies.iter().filter(|r| !r.applicable && r.target.path == field).count(), usize::from(!why.is_empty()), "{id}: {en}");
            assert!(en.contains(why) && (why.is_empty() || row.status == CheckStatus::UnverifiedBasis), "{id}: {en}");
        }
    }
    let failed = beam(Cantilever, 0.0, 1.0e6, 0.0, false).into_iter().find(|c| c.id == rows[0]).expect("row");
    assert!(failed.status == CheckStatus::Fail && failed.explanation.en.contains("is an assumption") && failed.remedies.iter().all(|r| r.applicable || r.target.path != field));
}

#[test]
fn a_round_tube_names_the_lateral_length_but_does_not_wait_for_it() {
    let doc = En1999Snapshot::compliant_roof_purlin();
    let tube = &doc.members[1];
    assert_eq!((tube.support, doc.sections.iter().find(|s| s.id == tube.section_id).expect("section").kind), (SupportCondition::Cantilever, SectionKind::Chs));
    let checks = checks_after(|d| (d.members[1].ltb_length, d.members[1].buckling_length_t) = (0.0, 0.0));
    let of = |family: &str| checks.iter().find(|c| c.id == format!("en1999.6.3.{family}.{}", tube.id)).unwrap_or_else(|| panic!("{family}"));
    assert!(of("2.ltb").explanation.en.contains("is an assumption") && of("2.ltb").remedies.is_empty());
    assert!(!of("1.tb").explanation.en.contains("is an assumption"), "a tube does not warp, so its torsional length has no effect");
}
