/// 🌐️ Entity laws: anchors, embedded walls, pile groups, laboratory series and layer water are catalogue cases of the document, so the snapshot reaches ANC, RW-07, PILE-06, GI-11/12 and HYD-01 and every result is bound to its entity row.

fn entity_checks<'a>(report: &'a semio_s_plugin_norm_compliance::CheckReport, collection: &str) -> Vec<&'a semio_s_plugin_norm_compliance::CheckResult> {
    report.checks.iter().filter(|c| c.subject.path.starts_with(&format!("{collection}[id="))).collect()
}

#[test]
fn compliant_demo_entities_are_checked_and_pass() {
    let report = check_project(&compliant_demo());
    for collection in ["anchors", "embeddedWalls", "pileGroups", "labTests", "layerWaters"] {
        let checks = entity_checks(&report, collection);
        assert!(!checks.is_empty(), "{collection} must raise checks");
        for check in checks {
            assert!(check.status != CheckStatus::Fail, "{collection}: {} failed ({})", check.id, check.explanation.en);
            assert!(!check.subject.entity_id.is_empty(), "{collection}: {} must be bound to its entity", check.id);
        }
    }
}

/// 🕳️ A comparison that rests on an entry the document cannot check is an unverified basis that says so in both languages; exceeded, it stays a fail without that sentence, and a comparison free of the entry is untouched.
#[test]
fn a_kept_limit_on_an_unchecked_entry_is_an_unverified_basis_and_an_exceeded_one_fails() {
    let mut doc = compliant_demo();
    let ids = ["en1997.anc-01.pullout.anchor-A1", "en1997.anc-02.pullout.anchor-A1", "en1997.anc-04.tendon.anchor-A1", "en1997.rw-07.embedment.ewall-E1", "en1997.rw-12.embedment.ewall-E1", "en1997.pile-06.block.group-G1", "en1997.10.hyd.upl-U1"];
    let row = |report: &semio_s_plugin_norm_compliance::CheckReport, id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}")).clone();
    let says = |check: &semio_s_plugin_norm_compliance::CheckResult| check.explanation.en.contains("not checked") && check.explanation.de.contains("nicht geprüft");
    let report = check_project(&doc);
    for id in ids {
        let check = row(&report, id);
        assert!(check.status == CheckStatus::UnverifiedBasis && says(&check), "{check:?}");
    }
    assert!(!says(&row(&report, "en1997.anc-04.free_length.anchor-A1")));
    doc.anchors[0].design_force *= 10.0;
    doc.uplift_cases[0].pore_pressure *= 10.0;
    let report = check_project(&doc);
    for id in ["en1997.anc-01.pullout.anchor-A1", "en1997.anc-04.tendon.anchor-A1", "en1997.10.hyd.upl-U1"] {
        let check = row(&report, id);
        assert!(check.status == CheckStatus::Fail && !says(&check) && !check.remedies.is_empty(), "{check:?}");
    }
}

/// 🎭️ An entry more favourable than the value the document itself gives never hides it: ξ_a below 1.10, a short minimum free length, a high group pile resistance and an interface angle above φ′ change nothing, and a declared strength above the soundings fails.
#[test]
fn a_favourable_entry_never_replaces_the_less_favourable_value() {
    let utilization = |doc: &semio_s_artifact_norm_en1997_model::En1997Snapshot, id: &str| check_project(doc).checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}")).utilization;
    let plain = compliant_demo();
    let mut hopeful = plain.clone();
    (hopeful.anchors[0].test_factor, hopeful.anchors[0].min_free_length) = (0.0, 0.5);
    for id in ["en1997.anc-01.pullout.anchor-A1", "en1997.anc-04.free_length.anchor-A1"] {
        assert_eq!(utilization(&plain, id), utilization(&hopeful, id), "{id}");
    }
    let group = "en1997.pile-06.max_pile.group-G1";
    hopeful.pile_groups[0].single_resistance = 1.0e9;
    let computed = utilization(&hopeful, group);
    hopeful.pile_groups[0].single_resistance = 1.0e10;
    assert_eq!(computed, utilization(&hopeful, group), "above the computed resistance the entry has no effect");
    hopeful.pile_groups[0].single_resistance = 1_000.0;
    assert!(utilization(&hopeful, group) > 100.0 * computed, "a lower entry governs");
    let sliding = "en1997.6.5.3.sliding.footing-F1.lc-bsP";
    let mut rough = plain.clone();
    rough.footings[0].base_interface_friction_deg = Some(60.0);
    assert_eq!(utilization(&plain, sliding), utilization(&rough, sliding), "{sliding}");
    rough.footings[0].base_interface_friction_deg = Some(20.0);
    assert!(utilization(&rough, sliding) > utilization(&plain, sliding), "a lower interface angle governs");
    let mut sounded = semio_s_artifact_norm_en1997_model::showcase_demo();
    let declared = format!("en1997.2.declared.phi.{}", sounded.layers[0].id);
    assert!(utilization(&sounded, &declared) <= 1.0);
    sounded.layers[0].phi_prime_deg = 48.0;
    let report = check_project(&sounded);
    let row = report.checks.iter().find(|c| c.id == declared).expect("declared strength");
    assert!(row.status == CheckStatus::Fail && !row.remedies.is_empty(), "{row:?}");
    let layer_id = sounded.layers[0].id.clone();
    sounded.characteristic_bases = vec![semio_s_artifact_norm_en1997_model::CharacteristicBasis { id: "basis-1".into(), layer_id, parameter: semio_s_artifact_norm_en1997_model::CharacteristicParameter::FrictionAngle, basis: semio_s_artifact_norm_en1997_model::ParameterBasis::Derived }];
    assert!(check_project(&sounded).checks.iter().all(|c| c.id != declared), "a derived basis has nothing declared to compare");
}

#[test]
fn reference_methods_of_the_entities_are_checks_of_their_rows() {
    let report = check_project(&compliant_demo());
    for (prefix, path) in [("en1997.geo-f03.", "footings[id=footing-F1]"), ("en1997.rw-03.", "embeddedWalls[id=ewall-E1]"), ("en1997.pile-09.", "piles[id=pile-P1]")] {
        let found: Vec<_> = report.checks.iter().filter(|c| c.id.starts_with(prefix)).collect();
        assert!(!found.is_empty(), "{prefix} raises no check");
        assert!(found.iter().all(|c| c.subject.path == path && c.status != CheckStatus::Fail && c.status != CheckStatus::NotApplicable), "{prefix}: {:?}", found.iter().map(|c| (&c.id, &c.status)).collect::<Vec<_>>());
    }
    let settlement = report.checks.iter().find(|c| c.id == "en1997.pile-09.s_total.pile-P1").expect("pile settlement");
    assert!(settlement.unverified_basis(), "E_c is an unverified registry row");
}

#[test]
fn noncompliant_demo_entities_fail_with_remedies() {
    let report = check_project(&noncompliant_demo());
    for (collection, id_fragment) in [("anchors", "anc-"), ("embeddedWalls", "rw-07"), ("pileGroups", "pile-06"), ("labTests", "gi-12"), ("layerWaters", "hyd-01")] {
        let failing: Vec<_> = entity_checks(&report, collection).into_iter().filter(|c| c.status == CheckStatus::Fail && c.id.contains(id_fragment)).collect();
        assert!(!failing.is_empty(), "{collection} must fail in the non-compliant demo");
        assert!(failing.iter().all(|c| !c.remedies.is_empty()), "{collection} failures need remedies");
    }
}

#[test]
fn embedded_wall_embedment_is_compared_with_the_required_depth() {
    let mut doc = compliant_demo();
    let long = check_project(&doc);
    let util = |report: &semio_s_plugin_norm_compliance::CheckReport| report.checks.iter().find(|c| c.id.contains("rw-07.embedment.")).map(|c| c.utilization).expect("embedment check");
    let before = util(&long);
    doc.embedded_walls[0].embedment = 2.0;
    assert!(util(&check_project(&doc)) > before, "a shorter wall raises the embedment utilisation");
    doc.embedded_walls[0].phi_deg = 24.0;
    assert!(util(&check_project(&doc)) > 0.0);
}

#[test]
fn dangling_entity_references_fail_with_a_one_of_remedy() {
    let mut doc = compliant_demo();
    doc.anchors[0].wall_id = "missing".into();
    doc.pile_groups[0].pile_id = "missing".into();
    doc.lab_tests[0].layer_id = "missing".into();
    doc.layer_waters[0].layer_id = "missing".into();
    let report = check_project(&doc);
    for field in ["wallId", "pileId", "layerId"] {
        let link = report.checks.iter().find(|c| c.id.contains(&format!("link.")) && c.id.contains(&format!(".{field}.")) && c.status == CheckStatus::Fail).unwrap_or_else(|| panic!("link check for {field}"));
        assert!(link.remedies.iter().any(|r| !r.options.is_empty()));
    }
}

#[test]
fn lab_series_phi_is_the_regression_slope() {
    let report = check_project(&compliant_demo());
    let phi = report.checks.iter().find(|c| c.id.contains("gi-12.phi_deg.")).expect("phi from the series");
    assert!(phi.explanation.en.contains("33"), "tan 33° slope reproduces φ′ = 33°: {}", phi.explanation.en);
}

#[test]
fn duplicate_ids_fail_for_the_new_collections() {
    let base = compliant_demo();
    for table in ["anchors", "tests", "embeddedWalls", "pileGroups", "labTests", "points", "layerWaters"] {
        let mut doc = base.clone();
        match table {
            "anchors" => doc.anchors.push(doc.anchors[0].clone()),
            "tests" => { let row = doc.anchors[0].tests[0].clone(); doc.anchors[0].tests.push(row) }
            "embeddedWalls" => doc.embedded_walls.push(doc.embedded_walls[0].clone()),
            "pileGroups" => doc.pile_groups.push(doc.pile_groups[0].clone()),
            "labTests" => doc.lab_tests.push(doc.lab_tests[0].clone()),
            "points" => { let row = doc.lab_tests[0].points[0].clone(); doc.lab_tests[0].points.push(row) }
            _ => doc.layer_waters.push(doc.layer_waters[0].clone()),
        }
        let report = check_project(&doc);
        let found = report.checks.iter().find(|c| c.id.contains(&format!("integrity.duplicate.{table}."))).unwrap_or_else(|| panic!("duplicate check for {table}"));
        assert_eq!(found.status, CheckStatus::Fail, "{table}");
    }
}

/// 🌀️ The search always runs: an entered circle adds a row and leaves the governing one unchanged, and a circle that cuts nothing leaves its own row unverified.
#[test]
fn an_entered_slip_circle_adds_a_row_and_never_replaces_the_search() {
    let mut doc = compliant_demo();
    let row = |doc: &En1997Snapshot, id: &str| check_project(doc).checks.into_iter().find(|c| c.id == id);
    let (searched, entered) = ("en1997.11.bishop.slope-S1", "en1997.11.bishop-entered.slope-S1");
    let alone = row(&doc, searched).expect("searched factor");
    assert!(row(&doc, entered).is_none(), "no circle is entered");
    (doc.slopes[0].circle_centre_x, doc.slopes[0].circle_centre_z, doc.slopes[0].circle_radius) = (3.0, 11.0, 13.0);
    let (governing, own) = (row(&doc, searched).expect("searched factor"), row(&doc, entered).expect("entered factor"));
    assert_eq!(governing.computed.value, alone.computed.value);
    assert!(own.computed.value.is_finite() && own.computed.value != governing.computed.value, "{} against {}", own.computed.value, governing.computed.value);
    assert!(own.title.en.contains("entered slip circle") && own.title.de.contains("eingegebener Gleitkreis") && governing.title.en.contains("search") && governing.title.de.contains("Suche"));
    assert!(governing.explanation.en.contains("This circle governs") && governing.explanation.de.contains("Dieser Kreis ist maßgebend"));
    (doc.slopes[0].circle_centre_z, doc.slopes[0].circle_radius) = (50.0, 0.2);
    let none = row(&doc, entered).expect("entered row");
    assert!(none.status == CheckStatus::UnverifiedBasis && !none.remedies.is_empty(), "a circle without a factor counts in the verdict");
    assert_eq!(row(&doc, searched).expect("searched factor").computed.value, alone.computed.value);
}

/// 🕵️ A favourable entered circle (utilisation 0.33) hides nothing: the search finds 5.73 on the same slope, plane and extruded.
#[test]
fn a_favourable_entered_circle_does_not_hide_the_failing_circle_of_the_search() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-entered-circle-favourable/🔣️.json")).expect("fixture");
    let report = check_project(&doc);
    let row = |id: &str| report.checks.iter().find(|c| c.id == format!("en1997.11.{id}.slope-S1")).unwrap_or_else(|| panic!("{id}"));
    for family in ["bishop", "bishop3d"] {
        let (governing, entered) = (row(family), row(&format!("{family}-entered")));
        assert!(governing.status == CheckStatus::Fail && (governing.utilization / 5.735 - 1.0).abs() < 1e-2, "{family}: {}", governing.utilization);
        assert!(entered.status == CheckStatus::UnverifiedBasis && (entered.utilization / 0.329_129_077 - 1.0).abs() < 1e-2, "{family} entered: {}", entered.utilization);
        assert!(entered.explanation.en.contains("does not verify the slope") && entered.explanation.de.contains("weist die Böschung nicht nach"));
    }
}

/// 🧱️ The worst extruded body can have another circle than the worst plane section: extruding only the plane one gives a factor of 1.608 instead of 1.554 for this slope.
#[test]
fn the_extruded_body_has_a_search_of_its_own() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-plane-fails-body-holds/🔣️.json")).expect("fixture");
    let slope = doc.slopes.iter().find(|s| s.id == "slope-S2").expect("slope");
    let search = |width: f64| part_1::slope_search(&doc.layers, &slope.governing_layer_id, slope.height, slope.angle_deg, slope.length, 0.0, doc.groundwater_level, 1.25, 1.25, width, &mut |_| true).expect("known layer");
    let (plane, body) = search(1.0);
    let (body, circle) = (body.expect("body"), plane.circle.expect("circle"));
    let same = part_1::slip_body(&doc.layers, slope.height, slope.angle_deg, slope.length, 0.0, doc.groundwater_level, plane.water, 1.25, 1.25, circle, 1.0).expect("body");
    assert!(body.circle != circle && body.extruded < same.extruded && body.extruded >= plane.factor, "{body:?} against {same:?}");
    let wide = search(1e6).1.expect("body");
    assert!((wide.extruded / plane.factor - 1.0).abs() < 1e-4, "{wide:?}");
    assert!(search(0.0).1.is_none());
}

/// ⚡️ A tried angle stops at its first circle below 1 and still gets the verdict of the whole search.
#[test]
fn a_tried_angle_has_the_verdict_of_the_whole_search() {
    let doc = compliant_demo();
    let slope = &doc.slopes[0];
    let verdicts = [10.0, 15.0, 20.0, 25.0, 27.0, 30.0, 40.0].map(|angle| {
        let whole = part_1::bishop_search(&doc.layers, &slope.governing_layer_id, slope.height, angle, slope.length, 0.0, doc.groundwater_level, 1.25, 1.25, &mut |_| true).expect("known layer").factor >= 1.0;
        let tried = part_1::slope_stands(&doc.layers, &slope.governing_layer_id, slope.height, angle, slope.length, 0.0, doc.groundwater_level, 1.25, 1.25, &mut |_| true);
        assert_eq!(tried, whole, "{angle}°");
        tried
    });
    assert!(verdicts.contains(&true) && verdicts.contains(&false));
    assert!(!part_1::slope_stands(&doc.layers, &slope.governing_layer_id, slope.height, 10.0, slope.length, 0.0, doc.groundwater_level, 1.25, 1.25, &mut |_| false), "a cancelled search verifies nothing");
}

/// 📐️ A body whose end faces hold it (0.62) does not lift the verdict of a slope that fails as a plane section (1.42).
#[test]
fn a_holding_slip_body_does_not_rescue_a_slope_that_fails_in_the_plane() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-plane-fails-body-holds/🔣️.json")).expect("fixture");
    let report = check_project(&doc);
    let status = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}")).status;
    assert_eq!(status("en1997.11.bishop.slope-S2"), CheckStatus::Fail);
    assert_eq!(status("en1997.11.bishop3d.slope-S2"), CheckStatus::UnverifiedBasis);
    assert!(!report.complies());
}

/// 🍰️ The plane factor of 60 slices comes closer to the independent scipy integral with more slices.
#[test]
fn the_slope_factor_converges_to_the_independent_integral_with_more_slices() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    for (text, expected) in [
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-extruded-pass/🔣️.json"), 0.321_657_366),
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-extruded-fail/🔣️.json"), 1.231_942_059),
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-extruded-layered/🔣️.json"), 0.299_085_326),
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-entered-circle-favourable/🔣️.json"), 0.329_129_077),
    ] {
        let doc = decode_en1997_snapshot_json(text).expect("fixture");
        let s = &doc.slopes[0];
        let error = |slices: usize| {
            let factor = part_1::circle_factor(&doc.layers, s.height, s.angle_deg, s.length, 0.0, doc.groundwater_level, part_1::SLOPE_WATER_TABLES[1], 1.25, 1.25, [s.circle_centre_x, s.circle_centre_z, s.circle_radius], slices).expect("factor");
            (1.0 / factor / expected - 1.0_f64).abs()
        };
        assert!(error(60) < 1e-2 && error(3840) < error(60) && error(3840) < 5e-4, "{expected}: {} with 60 slices, {} with 3840", error(60), error(3840));
    }
}

#[test]
fn slope_width_adds_the_extruded_slip_body_check_and_the_gain_falls_with_the_width() {
    let mut doc = compliant_demo();
    doc.layers[0].cohesion_effective = 10_000.0;
    let factor = |doc: &En1997Snapshot| check_project(doc).checks.iter().find(|c| c.id == "en1997.11.bishop3d.slope-S1").map(|c| c.computed.value);
    assert!(factor(&doc).is_none(), "width 0 stays plane strain");
    doc.slopes[0].width = 20.0;
    let narrow = factor(&doc).expect("extruded check");
    doc.slopes[0].width = 40.0;
    let wide = factor(&doc).expect("extruded check");
    assert!(narrow.is_finite() && wide.is_finite() && narrow > wide, "F3D {narrow} (20 m) must exceed {wide} (40 m)");
}

/// 🧱️ The slope of the layered 3D fixture with the ground given as `(depth to, φ' [°], c' [Pa])`.
fn slip_body_in(ground: &[(f64, f64, f64)], width: f64) -> part_1::SlipBody {
    let mut top = 0.0;
    let layers: Vec<_> = ground
        .iter()
        .enumerate()
        .map(|(index, &(bottom, phi, c))| {
            let layer = semio_s_artifact_norm_en1997_model::SoilLayer { id: format!("layer-{index}"), depth_top: top, depth_bottom: bottom, gamma: 19_000.0, gamma_prime: 10_000.0, phi_prime_deg: phi, cohesion_effective: c, ..compliant_demo().layers[0].clone() };
            top = bottom;
            layer
        })
        .collect();
    part_1::slip_body(&layers, 6.0, 20.0, 14.0, 0.0, 4.0, part_1::SLOPE_WATER_TABLES[1], 1.25, 1.25, [3.0, 11.0, 19.2], width).expect("slip body")
}

#[test]
fn the_extruded_slip_body_is_never_worse_than_the_plane_circle_and_approaches_it_with_the_width() {
    for ground in [&[(8.0, 32.0, 5e3), (20.0, 35.0, 0.0)][..], &[(8.0, 32.0, 0.0), (20.0, 20.0, 10e3)], &[(20.0, 32.0, 5e3)], &[(20.0, 32.0, 0.0)]] {
        let bodies: Vec<_> = [5.0, 20.0, 80.0, 1e6].iter().map(|width| slip_body_in(ground, *width)).collect();
        assert!(bodies.iter().all(|body| body.extruded >= body.plane && body.plane == bodies[0].plane), "{bodies:?}");
        assert!(bodies.windows(2).all(|pair| pair[1].extruded <= pair[0].extruded), "{bodies:?}");
        assert!((bodies[3].extruded / bodies[3].plane - 1.0).abs() < 1e-4, "{bodies:?}");
    }
}

#[test]
fn only_layers_with_cohesion_that_the_end_faces_cut_add_to_the_extruded_slip_body() {
    let gain = |ground: &[(f64, f64, f64)]| slip_body_in(ground, 20.0).gain;
    let (upper, lower, both) = (gain(&[(8.0, 32.0, 5e3), (20.0, 35.0, 0.0)]), gain(&[(8.0, 32.0, 0.0), (20.0, 35.0, 5e3)]), gain(&[(8.0, 32.0, 5e3), (20.0, 35.0, 5e3)]));
    assert!(upper > 0.0 && lower > 0.0 && (upper + lower - both).abs() < 1e-9, "{upper} + {lower} = {both}");
    assert_eq!(gain(&[(8.0, 32.0, 0.0), (20.0, 35.0, 0.0)]), 0.0);
    assert!((gain(&[(8.0, 32.0, 5e3), (15.0, 35.0, 0.0), (40.0, 35.0, 1e6)]) - upper).abs() < 1e-9, "a layer below the circle adds nothing");
}

#[test]
fn the_extruded_slip_body_in_homogeneous_ground_equals_the_catalogue_method() {
    use semio_s_artifact_norm_en1997_checks::catalogue::slopes::{bishop_extruded, Circle};
    let body = slip_body_in(&[(20.0, 32.0, 5e3)], 20.0);
    let circle = Circle { h: 6.0, beta_deg: 20.0, xc: 3.0, yc: 11.0, r: 19.2, gamma: 19_000.0, gamma_sat: 19_810.0, gwl_level: 2.0, water: part_1::SLOPE_WATER_TABLES[1], ru: 0.0, q: 0.0 };
    let (plane, extruded, gain, volume) = bishop_extruded(&circle, 32f64.to_radians().tan() / 1.25, 4e3, 20.0, 400).expect("catalogue");
    for (ours, theirs) in [(body.plane, plane), (body.extruded, extruded), (body.gain, gain), (body.volume, volume)] {
        assert!((ours / theirs - 1.0).abs() < 2e-3, "{ours} against {theirs}");
    }
}

#[test]
fn showcase_demo_has_a_water_head_at_the_embedded_wall_so_piping_is_reported() {
    assert!(!check_project(&compliant_demo()).checks.iter().any(|c| c.id.starts_with("en1997.hyd-02.")), "the compliant baseline has no head");
    let report = check_project(&semio_s_artifact_norm_en1997_model::showcase_demo());
    let piping = report.checks.iter().find(|c| c.id == "en1997.hyd-02.piping.ewall-E1").expect("HYD-02 on the embedded wall");
    assert!(piping.utilization > 0.0 && piping.utilization < 1.0, "piping {}", piping.utilization);
}

/// 🏗️ The three showcase footings with neighbours superposed: the expected utilisations come from the independent Python oracle (`🔮️oracles/⚖️compliance/🐍️.py`, `scipy.integrate.dblquad` of the Boussinesq stress and half-space displacement kernels, `numpy.linalg.lstsq` plane), agreement within 0.5 %.
#[test]
fn placed_footings_raise_angular_distortion_rotation_and_tilt_checks() {
    let report = check_project(&semio_s_artifact_norm_en1997_model::showcase_demo());
    for (id, expected) in [
        ("en1997.6.6.angular.oed.footing-F1.footing-F2", 0.117_356_376_540_260_9),
        ("en1997.6.6.angular.oed.footing-F1.footing-F3", 0.060_326_978_870_745_74),
        ("en1997.6.6.angular.oed.footing-F2.footing-F3", 0.040_325_873_816_024_65),
        ("en1997.6.6.angular.el.footing-F1.footing-F2", 0.120_748_825_753_536_53),
        ("en1997.6.6.angular.el.footing-F1.footing-F3", 0.061_824_634_463_552_75),
        ("en1997.6.6.angular.el.footing-F2.footing-F3", 0.041_665_695_235_934_6),
        ("en1997.6.6.tilt.oed", 0.065_977_010_196_770_1),
        ("en1997.6.6.tilt.el", 0.067_828_025_828_975_6),
    ] {
        let found = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!((found.utilization - expected).abs() <= 5e-3 * expected, "{id}: {} against the oracle {expected}", found.utilization);
    }
    for id in ["en1997.6.6.rotation.oed.footing-F1.footing-F2", "en1997.6.6.rotation.el.footing-F1.footing-F3"] {
        let found = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!(found.utilization < 1e-6, "three points define the plane exactly, so no relative rotation remains: {id} {}", found.utilization);
    }
    let bare = check_project(&compliant_demo());
    assert!(bare.checks.iter().any(|c| c.id == "en1997.6.6.pairs.na" && c.status == CheckStatus::NotApplicable), "no placements, no pairs");
}

#[test]
fn settlement_plane_is_exact_for_a_plane_and_a_pair_beyond_the_limit_fails_with_a_remedy() {
    let points = [(0.0, 0.0, 0.010), (10.0, 0.0, 0.012), (0.0, 10.0, 0.014), (10.0, 10.0, 0.016)];
    let (a, b, c) = semio_s_artifact_norm_en1997_checks::sls_pairs::settlement_plane(&points).expect("plane");
    assert!((a - 0.010).abs() < 1e-12 && (b - 0.0002).abs() < 1e-12 && (c - 0.0004).abs() < 1e-12);
    assert!(semio_s_artifact_norm_en1997_checks::sls_pairs::settlement_plane(&points[..2]).is_none());
    let mut doc = semio_s_artifact_norm_en1997_model::showcase_demo();
    let row = |doc: &En1997Snapshot, id: &str| check_project(doc).checks.into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
    let pair = "en1997.6.6.angular.oed.footing-F1.footing-F2";
    let place = |doc: &mut En1997Snapshot, x: f64| doc.placements.iter_mut().find(|p| p.id == "footing-F2").expect("placement").x = x;
    place(&mut doc, 0.5);
    assert!((row(&doc, pair).utilization - 0.227_463).abs() < 2e-3, "each of two overlapping footings settles the other one too, scipy gives 0.2275: {}", row(&doc, pair).utilization);
    let overlap = row(&doc, "en1997.6.6.overlap.footing-F1.footing-F2");
    assert!(overlap.status == CheckStatus::UnverifiedBasis && overlap.remedies.iter().any(|r| r.target.path.starts_with("placements[id=")), "{overlap:?}");
    place(&mut doc, 9.0);
    doc.footings.iter_mut().find(|f| f.id == "footing-F1").expect("footing").load_cases[0].vertical_permanent *= 12.0;
    let loaded = row(&doc, pair);
    assert!(loaded.status == CheckStatus::Fail && loaded.utilization > 1.0 && !loaded.remedies.is_empty(), "one footing with twelve times the load: {} ({:?}, {:?})", loaded.utilization, loaded.computed, loaded.limit);
}

fn midpoint_rectangle(b: f64, l: f64, px: f64, py: f64, kernel: impl Fn(f64, f64) -> f64) -> f64 {
    let n = 400;
    let (dx, dy) = (b / f64::from(n), l / f64::from(n));
    let mut sum = 0.0;
    for i in 0..n {
        for j in 0..n {
            let (x, y) = (-0.5 * b + (f64::from(i) + 0.5) * dx - px, -0.5 * l + (f64::from(j) + 0.5) * dy - py);
            sum += kernel(x, y) * dx * dy;
        }
    }
    sum
}

#[test]
fn corner_solutions_match_the_integrated_point_load_kernels_inside_and_outside_the_loaded_area() {
    use semio_s_artifact_norm_en1997_checks::catalogue::settlement as sl;
    let (q, b, l, z, nu, e): (f64, f64, f64, f64, f64, f64) = (100_000.0, 2.5, 4.0, 2.0, 0.3, 30e6);
    for (px, py) in [(0.0, 0.0), (0.7, -0.4), (3.0, 1.5), (-5.0, 2.0)] {
        let stress = midpoint_rectangle(b, l, px, py, |x, y| q * 3.0 * z.powi(3) / (2.0 * std::f64::consts::PI * (x * x + y * y + z * z).powf(2.5)));
        let exact = sl::sigma_z_rect_at(q, b, l, px, py, z);
        assert!((exact - stress).abs() <= 2e-3 * stress.abs().max(1.0), "sigma_z at ({px}, {py}): {exact} vs {stress}");
    }
    assert!((sl::sigma_z_rect_at(q, b, l, 0.0, 0.0, z) - sl::sigma_z_rect_centre(q, b, l, z)).abs() < 1e-9 * q);
    for (px, py) in [(3.0, 1.5), (-5.0, 2.0), (0.0, 4.0)] {
        let w = midpoint_rectangle(b, l, px, py, |x, y| q * (1.0 - nu * nu) / (std::f64::consts::PI * e * (x * x + y * y).sqrt()));
        let exact = sl::displacement_rect_at(q, b, l, px, py, nu, e);
        assert!((exact - w).abs() <= 2e-3 * w.abs(), "w at ({px}, {py}): {exact} vs {w}");
    }
}

#[test]
fn elastic_centre_settlement_follows_the_published_influence_factors_for_rectangles() {
    let (q, b, e) = (100_000.0, 2.0, 25e6);
    for (ratio, alpha) in [(1.0, 1.12), (2.0, 1.53), (5.0, 2.10)] {
        let s = part_1::elastic_settlement_m(q, b, ratio * b, 0.0, e);
        assert!((s / (q * b / e) - alpha).abs() < 0.01, "L/B = {ratio}: {}", s / (q * b / e));
    }
    assert!((part_1::elastic_settlement_m(q, 4.0, 2.0, 0.3, e) - part_1::elastic_settlement_m(q, 2.0, 4.0, 0.3, e)).abs() < 1e-12, "symmetric in the sides");
}

#[test]
fn neighbouring_footings_add_settlement_and_distant_ones_vanish() {
    use semio_s_artifact_norm_en1997_checks::sls_pairs::{footing_settlements, settlements_with_interaction};
    let doc = semio_s_artifact_norm_en1997_model::showcase_demo();
    let gwl = doc.groundwater_level;
    fn placed(doc: &En1997Snapshot) -> Vec<(&semio_s_artifact_norm_en1997_model::SpreadFoundation, &semio_s_artifact_norm_en1997_model::Placement)> {
        doc.footings.iter().filter_map(|f| doc.placements.iter().find(|p| p.id == f.id).map(|p| (f, p))).collect()
    }
    let near = settlements_with_interaction(&doc, &placed(&doc), gwl);
    assert!(near.len() >= 3);
    for ((footing, _), (oed, el)) in placed(&doc).into_iter().zip(&near) {
        let (alone_oed, alone_el) = footing_settlements(&doc, footing, gwl);
        assert!(*oed > alone_oed && *el > alone_el, "{}: neighbours must add settlement ({oed} vs {alone_oed}, {el} vs {alone_el})", footing.id);
    }
    let mut far = doc.clone();
    for (index, placement) in far.placements.iter_mut().enumerate() {
        placement.x += 1.0e6 * index as f64;
    }
    for ((footing, _), (oed, el)) in placed(&far).into_iter().zip(settlements_with_interaction(&far, &placed(&far), gwl)) {
        let (alone_oed, alone_el) = footing_settlements(&far, footing, gwl);
        let at = |id: &str| far.placements.iter().find(|p| p.id == id).map(|p| (p.x, p.y)).expect("placement");
        let (nu, e_m, _) = part_1::elastic_equivalent(&far.layers, footing.width, footing.embedment).expect("ground");
        let point_loads: f64 = far.footings.iter().filter(|other| other.id != footing.id).map(|other| {
            let ((x, y), (own_x, own_y)) = (at(&other.id), at(&footing.id));
            semio_s_artifact_norm_en1997_checks::service_pressure(other, far.annex) * other.width * other.length * (1.0 - nu * nu) / (std::f64::consts::PI * e_m * (x - own_x).hypot(y - own_y))
        }).sum();
        assert!((oed - alone_oed).abs() < 1e-9 * alone_oed && (el - alone_el - point_loads).abs() < 1e-3 * point_loads, "{} far apart: {oed} against {alone_oed}; {} against the point loads {point_loads}", footing.id, el - alone_el);
    }
}

/// 🪵️ PILE-04 and PILE-07 on the compliant pile: the head deflection of the finite pile (`scipy.integrate.solve_bvp` of the Winkler beam) and the critical load (`scipy.linalg.eigh` of the finite-difference beam) from the Python oracle, agreement within 0.5 %.
#[test]
fn lateral_pile_deflection_and_buckling_agree_with_the_scipy_oracle() {
    let report = check_project(&compliant_demo());
    for (id, expected) in [("en1997.pile-04.deflection.pile-P1", 0.292_770_124_055_693_47), ("en1997.pile-07.buckling.pile-P1", 0.008_308_401_762_252_256)] {
        let found = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!((found.utilization - expected).abs() <= 5e-3 * expected, "{id}: {} against the oracle {expected}", found.utilization);
        assert_eq!(found.subject.path, "piles[id=pile-P1]", "{id} is bound to the pile row");
    }
}

#[test]
fn a_soft_pile_fails_the_deflection_and_buckling_checks_with_stiffness_remedies() {
    let mut doc = compliant_demo();
    doc.piles[0].bending_stiffness_ei = 1.0e5;
    doc.piles[0].compression_permanent = 4_000_000.0;
    let report = check_project(&doc);
    for id in ["en1997.pile-04.deflection.pile-P1", "en1997.pile-07.buckling.pile-P1"] {
        let found = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!(found.utilization > 1.0 && found.status == CheckStatus::Fail, "{id}: {}", found.utilization);
        assert!(found.remedies.iter().any(|r| r.target.path.is_empty() || r.target.path.starts_with("piles[id=pile-P1]")), "{id} needs a remedy on the pile");
    }
    let mut stiff = doc.clone();
    let required = report.checks.iter().find(|c| c.id == "en1997.pile-04.deflection.pile-P1").and_then(|c| c.remedies.last()).map(|r| r.required.value).expect("EI remedy");
    stiff.piles[0].bending_stiffness_ei = required * 1.001;
    let after = check_project(&stiff);
    assert!(after.checks.iter().find(|c| c.id == "en1997.pile-04.deflection.pile-P1").is_some_and(|c| c.utilization <= 1.0), "the remedy EI must clear the deflection check");
    doc.piles[0].bending_stiffness_ei = 0.0;
    let open = check_project(&doc);
    for (id, status) in [("en1997.pile-04.deflection.pile-P1", CheckStatus::Fail), ("en1997.pile-07.buckling.pile-P1", CheckStatus::UnverifiedBasis)] {
        let found = open.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} disappeared"));
        assert!(found.status == status && found.remedies.iter().any(|r| r.target.path.ends_with(".bendingStiffnessEi")), "EI = 0 means not given: {id} is {:?}", found.status);
    }
}

/// 🌋 RW-08 on the showcase wall (k_h 0.15, k_v 0.05, full surcharge 10 kPa on the wedge): the base sliding utilisation comes from the independent Python oracle (`scipy.optimize.minimize_scalar` over the wedge force polygon), agreement within 0.5 %.
#[test]
fn seismic_wall_sliding_agrees_with_the_wedge_maximisation_oracle_and_carries_remedies() {
    let report = check_project(&semio_s_artifact_norm_en1997_model::showcase_demo());
    let sliding = report.checks.iter().find(|c| c.id == "en1998.5.7.3.seismic-sliding.wall-W1").expect("seismic sliding");
    let expected = 0.694_534_764_491_991_4;
    assert!((sliding.utilization - expected).abs() <= 5e-3 * expected, "{} against the oracle {expected}", sliding.utilization);
    assert!(report.checks.iter().any(|c| c.id.starts_with("en1997.rw-08.e_ae.wall-W1")), "the RW-08 reference accompanies the check");
    let quiet: Vec<CheckStatus> = check_project(&compliant_demo()).checks.iter().filter(|c| c.id.starts_with("en1998.5.7.3.")).map(|c| c.status).collect();
    assert_eq!(quiet, [CheckStatus::NotApplicable], "k_h = 0 has no seismic situation, and the row says so");
    let mut doc = semio_s_artifact_norm_en1997_model::showcase_demo();
    doc.retaining_walls[0].seismic_kh = 0.5;
    doc.retaining_walls[0].base_width = 1.0;
    let failing = check_project(&doc).checks.into_iter().find(|c| c.id == "en1998.5.7.3.seismic-sliding.wall-W1").expect("seismic sliding");
    assert!(failing.status == CheckStatus::Fail && failing.utilization > 1.0 && failing.remedies.iter().any(|r| r.target.path.ends_with(".baseWidth")), "{}", failing.utilization);
    doc.retaining_walls[0].seismic_kh = 0.9;
    let impossible = check_project(&doc).checks.into_iter().find(|c| c.id == "en1998.5.7.3.seismic-sliding.wall-W1").expect("no equilibrium");
    assert!(impossible.status == CheckStatus::UnverifiedBasis && states_why_it_is_open(&impossible) && impossible.remedies.iter().any(|r| r.target.path.ends_with(".seismicKh")));
}

/// ⛰️ Extruded slip body against the independent oracle `🔮️oracles/⛰️layered-slip-body`, two documents in homogeneous and two in layered ground, a simplified Bishop analysis (EN 1997-1 11.5, GEO-3 `γ_φ' = γ_c' = 1.25`, adaptive quadrature over the user circle, `γ_sat = γ' + 9.81`, horizontal water level at the stated depth below the crest that leaves the ground at the slope face and governs over the table following the ground surface, cohesive end planes `2 ∬ c_d ρ dA / (R Σ W sin α B)` with the cohesion of the layer cut): the 60-slice kernel agrees within 1e-3.
#[test]
fn extruded_slope_body_matches_the_converged_bishop_hand_values() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    for (text, id, expected) in [
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-extruded-pass/🔣️.json"), "slope-S1", 0.309_147_567),
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-extruded-layered/🔣️.json"), "slope-S1", 0.293_000_156),
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/slope-extruded-fail/🔣️.json"), "slope-S1", 1.231_942_060),
        (include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/ground-showcase-pass/🔣️.json"), "slope-S2", 0.290_327_082),
    ] {
        let doc = decode_en1997_snapshot_json(text).expect("fixture");
        let check = check_project(&doc).checks.into_iter().find(|c| c.id == format!("en1997.11.bishop3d-entered.{id}")).expect("extruded check");
        let utilisation = 1.0 / check.computed.value;
        assert!((utilisation - expected).abs() <= 5e-3 * expected, "{id}: utilisation {utilisation} against hand value {expected}");
    }
}

/// ⚖️ A variable surcharge pressure takes `γ_Q`, the soil pressure `γ_G` (EN 1997-1 2.4.7.3): the utilisations are hand values of the committed document whose walls pass when both parts take `γ_G`.
#[test]
fn variable_surcharge_pressure_takes_the_variable_action_factor() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/variable-surcharge-fail/🔣️.json")).expect("fixture");
    let report = check_project(&doc);
    for (id, expected) in [("en1997.9.sliding.wall-W1", 1.036_511), ("en1997.rw-07.embedment.ewall-E1", 1.019_816), ("en1998.5.7.3.seismic-sliding.wall-W2", 1.151_103)] {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!(check.status == CheckStatus::Fail && (check.utilization - expected).abs() <= 5e-3 * expected, "{id}: {} against the hand value {expected}", check.utilization);
    }
}

/// 📐️ The first kern under permanent actions (DIN 1054 A 6.6.5) binds for DE only: `e = 0.5 m` on `B = 2.5 m` is inside `B/3` but outside `B/6`, and the remedy width `6 e = 3.0 m` clears it.
#[test]
fn first_kern_under_permanent_actions_binds_for_the_german_annex_only() {
    let mut doc = compliant_demo();
    let case = &mut doc.footings[0].load_cases[0];
    case.moment_permanent = 0.5 * case.vertical_permanent;
    case.variable_actions[0].moment = 0.0;
    let kern = |doc: &semio_s_artifact_norm_en1997_model::En1997Snapshot| check_project(doc).checks.into_iter().find(|c| c.id.starts_with("en1997.a6.6.5.kern."));
    let failing = kern(&doc).expect("DE kern check");
    assert!(failing.status == CheckStatus::Fail && (failing.utilization - 3.0 / doc.footings[0].width).abs() < 1e-9, "{}", failing.utilization);
    doc.footings[0].width = failing.remedies[0].required.value * 1.001;
    assert_eq!(kern(&doc).expect("widened").status, CheckStatus::UnverifiedBasis);
    doc.annex = AnnexChoice::En;
    assert!(kern(&doc).is_none(), "EN 1997-1 states no such limit");
}

/// 🧮️ The combination patterns of one committed document per annex: relieving vertical load, second kern in spite of adequate precautions, lifted pile, wall equilibrium with its own soil factor, seismic surcharge without a load category and both combinations of design approach 1; the utilisations are hand values.
#[test]
fn combination_patterns_agree_with_the_hand_values() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let german = include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/combination-patterns-de/🔣️.json");
    let both = include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/combination-patterns-da1/🔣️.json");
    for (text, id, status, expected) in [
        (german, "en1997.6.5.bearing.footing-F2.lc-bsP", CheckStatus::Fail, 1.183_971),
        (german, "en1997.6.5.4.eccentricity.footing-F1.lc-bsP", CheckStatus::Pass, 1.05),
        (german, "en1997.a6.6.5.kern-total.footing-F1.lc-bsP", CheckStatus::Fail, 1.05),
        (german, "en1997.pile-06.tension.group-G1", CheckStatus::UnverifiedBasis, 0.387_361),
        (german, "en1997.9.overturning.wall-W2", CheckStatus::UnverifiedBasis, 0.757_044),
        (german, "en1998.5.7.3.seismic-sliding.wall-W2", CheckStatus::UnverifiedBasis, 1.127_328),
        (both, "en1997.9.sliding.wall-W2", CheckStatus::Fail, 1.010_980),
        (both, "en1997.9.overturning.wall-W2", CheckStatus::UnverifiedBasis, 0.884_840),
    ] {
        let doc = decode_en1997_snapshot_json(text).expect("fixture");
        let check = check_project(&doc).checks.into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!(check.status == status && (check.utilization - expected).abs() <= 5e-3 * expected, "{id}: {:?} {} against the hand value {expected}", check.status, check.utilization);
    }
}

/// 🔁️ Design approach 1 verifies both combinations: whichever one the document names, every check reports the same status and utilisation (EN 1997-1 2.4.7.3.4.2).
#[test]
fn design_approach_one_does_not_depend_on_the_named_combination() {
    use semio_s_artifact_norm_en1997_model::ApproachChoice;
    let verdicts = |approach: ApproachChoice| {
        let doc = semio_s_artifact_norm_en1997_model::En1997Snapshot { design_approach: approach, annex: AnnexChoice::En, ..compliant_demo() };
        let checks = check_project(&doc).checks;
        checks.into_iter().map(|c| (c.id, (c.status, (c.utilization * 1e9).round() as i64))).collect::<std::collections::HashMap<_, _>>()
    };
    let (first, second) = (verdicts(ApproachChoice::Da1Str), verdicts(ApproachChoice::Da1Geo));
    assert_eq!(first, second);
}

/// ↔️ The direction of an action does not change a verdict: mirrored horizontal loads, moments, cap moments and lateral head loads give the same utilisations.
#[test]
fn mirrored_actions_give_the_same_utilisations() {
    let mut doc = semio_s_artifact_norm_en1997_model::showcase_demo();
    let utilisations = |doc: &semio_s_artifact_norm_en1997_model::En1997Snapshot| check_project(doc).checks.into_iter().filter(|c| ["en1997.6.5.", "en1997.a6.6.5.", "en1997.pile-04.deflection.", "en1997.pile-06.max_pile.", "en1997.pile-06.tension."].iter().any(|prefix| c.id.starts_with(prefix))).map(|c| (c.id, (c.utilization * 1e9).round() as i64)).collect::<Vec<_>>();
    let before = utilisations(&doc);
    for case in doc.footings.iter_mut().flat_map(|footing| footing.load_cases.iter_mut()) {
        for value in [&mut case.horizontal_permanent, &mut case.moment_permanent].into_iter().chain(case.variable_actions.iter_mut().flat_map(|action| [&mut action.horizontal, &mut action.moment])) {
            *value = -*value;
        }
    }
    for group in &mut doc.pile_groups {
        (group.cap_moment_x, group.cap_moment_y) = (-group.cap_moment_x, -group.cap_moment_y);
    }
    for pile in &mut doc.piles {
        pile.lateral_head_load = -pile.lateral_head_load;
    }
    assert_eq!(before, utilisations(&doc));
}

/// 🕳️ A soft layer (φ′ = 0, c′ = 8 kPa) from 8 m to 11 m lies below the regular circles of a 4 m high slope, which find 0.89 there; the circles that touch the layer boundaries find the failure through it. The numbers are those of the Python oracle, which searches with scipy instead of a grid.
#[test]
fn a_weak_layer_below_the_regular_circles_fails_the_slope() {
    let mut doc = compliant_demo();
    let deep = semio_s_artifact_norm_en1997_model::SoilLayer { id: "layer-deep".into(), depth_top: 11.0, ..doc.layers[1].clone() };
    let soft = &mut doc.layers[1];
    (soft.depth_bottom, soft.gamma, soft.gamma_prime, soft.phi_prime_deg, soft.cohesion_effective) = (11.0, 17_000.0, 7_000.0, 0.0, 8_000.0);
    doc.layers.push(deep);
    doc.slopes[0].crest_load = Some(0.0);
    let stability = |doc: &En1997Snapshot| check_project(doc).checks.into_iter().find(|c| c.id == "en1997.11.bishop.slope-S1").expect("stability");
    for (length, expected) in [(14.0, 1.027_7), (20.0, 1.027_7)] {
        doc.slopes[0].length = length;
        let check = stability(&doc);
        assert!(check.status == CheckStatus::Fail && (check.utilization - expected).abs() < 5e-3, "length {length} m: {} {:?}", check.utilization, check.status);
    }
}

/// 🧱️ A footing whose base lies exactly on a layer boundary rests on the layer below it: with soft clay from 1.5 m on, the depth of the base, it fails (oracle 1.129) as with clay from 1.4 m on (1.135), and not as on the sand above (0.174).
#[test]
fn a_base_on_a_layer_boundary_rests_on_the_lower_layer() {
    let bearing = |top: f64| {
        let mut doc = compliant_demo();
        let gravel = doc.layers.remove(1);
        let clay = semio_s_artifact_norm_en1997_model::SoilLayer { id: "layer-clay".into(), soil_type: semio_s_artifact_norm_en1997_model::SoilType::Clay, depth_top: top, gamma: 17_000.0, gamma_prime: 7_000.0, phi_prime_deg: 16.0, cohesion_effective: 2_000.0, ..doc.layers[0].clone() };
        doc.layers[0].depth_bottom = top;
        doc.layers.extend([clay, gravel]);
        check_project(&doc).checks.into_iter().find(|c| c.id == "en1997.6.5.bearing.footing-F1.lc-bsP").expect("bearing")
    };
    let (on_the_boundary, inside) = (bearing(1.5), bearing(1.4));
    assert!((inside.utilization - 1.1349).abs() < 5e-3 && (on_the_boundary.utilization - 1.1290).abs() < 5e-3, "{} against {}", on_the_boundary.utilization, inside.utilization);
    assert_eq!(on_the_boundary.status, CheckStatus::Fail);
}

/// 💧 Groundwater above the base makes the soil beside the footing lighter: with the groundwater at the surface the bearing utilisation is 0.331 (oracle) and not 0.201, which the full unit weight gives.
#[test]
fn groundwater_above_the_base_takes_weight_from_the_soil_beside_the_footing() {
    let mut doc = compliant_demo();
    doc.groundwater_level = 0.0;
    let bearing = check_project(&doc).checks.into_iter().find(|c| c.id == "en1997.6.5.bearing.footing-F1.lc-bsP").expect("bearing");
    assert!((bearing.utilization - 0.3310).abs() < 2e-3, "{}", bearing.utilization);
}

/// 🪨️ Soft clay below the base has a check of its own with the load spread 2:1: its utilisation falls with the depth of the clay (oracle 0.596, 0.427 and 0.295 at 0.5 m, 1 m and 2 m), it never passes, because the spread is an own assumption, and it fails over ground that is too weak. A layer without a strength keeps it open and is named.
#[test]
fn a_soft_layer_below_the_base_has_a_bearing_check_of_its_own() {
    let row = |below: f64, phi: f64, cohesion: f64| {
        let mut doc = compliant_demo();
        let gravel = doc.layers.remove(1);
        let clay = semio_s_artifact_norm_en1997_model::SoilLayer { id: "layer-clay".into(), soil_type: semio_s_artifact_norm_en1997_model::SoilType::Clay, depth_top: 1.5 + below, gamma: 17_000.0, gamma_prime: 7_000.0, phi_prime_deg: phi, cohesion_effective: cohesion, cpt_qc: 0.0, spt_n: 0.0, ..doc.layers[0].clone() };
        doc.layers[0].depth_bottom = 1.5 + below;
        doc.layers.extend([clay, gravel]);
        check_project(&doc).checks.into_iter().find(|c| c.id == "en1997.6.5.bearing.below.footing-F1.lc-bsP").expect("second bearing check")
    };
    for (below, expected) in [(0.5, 0.5962), (1.0, 0.4271), (2.0, 0.2945)] {
        let check = row(below, 17.5, 2_000.0);
        assert!((check.utilization - expected).abs() < 5e-3 && check.status == CheckStatus::UnverifiedBasis, "{below} m: {} {:?}", check.utilization, check.status);
        assert!(check.explanation.en.contains("own assumption") && check.explanation.de.contains("eigene Annahme"), "{:?}", check.explanation);
    }
    let weak = row(0.5, 10.0, 1_000.0);
    assert!(weak.status == CheckStatus::Fail && (weak.utilization - 1.4628).abs() < 1e-2 && !weak.remedies.is_empty(), "{} {:?}", weak.utilization, weak.status);
    let unknown = row(0.5, 0.0, 0.0);
    assert!(unknown.status == CheckStatus::UnverifiedBasis && unknown.remedies.iter().any(|r| r.target.path == "layers[id=layer-clay].phiPrimeDeg"), "{unknown:?}");
    assert!(!check_project(&compliant_demo()).checks.iter().any(|c| c.id.starts_with("en1997.6.5.bearing.below.")), "stronger ground below needs no second check");
}

/// 💧 The drawdown settles every layer below the groundwater: 2 m of drawdown over 4 m of sand (40 MPa) and 12 m of gravel (60 MPa) give 20 kPa · (1 + 2) m / 40 MPa + 20 kPa · 12 m / 60 MPa = 5.5 mm by hand, not the 4 mm of the gravel alone.
#[test]
fn the_drawdown_settlement_adds_up_every_layer() {
    let doc = semio_s_artifact_norm_en1997_model::opened_demo();
    let settlement = check_project(&doc).checks.into_iter().find(|c| c.id == "en1997.dew-03.s.ewall-E1").expect("drawdown settlement");
    assert!([settlement.computed.value, settlement.limit.value].iter().any(|metres| (metres - 0.0055).abs() < 1e-9), "{settlement:?}");
}

/// 🔨️ A light layer under heavier ground takes the weight of that ground into its sounding correlation: 8 m of sand (19 kN/m³) over 4 m of a soil of 11 kN/m³, dry, q_c = 6 MPa, give 35.84° at mid-depth by hand, not the 36.93° of the own unit weight alone.
#[test]
fn a_sounding_under_heavier_ground_takes_its_weight() {
    let mut doc = compliant_demo();
    doc.groundwater_level = 100.0;
    (doc.layers[1].depth_bottom, doc.layers[1].gamma, doc.layers[1].gamma_prime, doc.layers[1].cpt_qc) = (12.0, 11_000.0, 1_500.0, 6.0e6);
    let check = check_project(&doc).checks.into_iter().find(|c| c.id == "en1997.2.phi.cpt.layer-gravel").expect("correlation");
    assert!((check.limit.value - 35.8366).abs() < 1e-3, "{}", check.limit.value);
}

/// 🤝 The settlement rows of a footing hold what its neighbours add: 3 m beside a heavier footing the elastic settlement of footing-F2 rises from 3.37 mm to 5.07 mm (scipy), and moving the neighbour away takes it back.
#[test]
fn the_settlement_of_a_footing_includes_its_neighbours() {
    let mut doc = semio_s_artifact_norm_en1997_model::showcase_demo();
    let mut settled = |x: f64| {
        doc.placements.iter_mut().find(|p| p.id == "footing-F2").expect("placement").x = x;
        let checks = check_project(&doc).checks;
        ["en1997.6.6.settlement.footing-F2", "en1997.6.6.elastic.footing-F2"].map(|id| checks.iter().find(|c| c.id == id).expect("settlement").clone())
    };
    for (x, expected) in [(3.0, [0.111_948, 0.202_818]), (1.0e4, [0.092_308, 0.134_799])] {
        for (check, utilisation) in settled(x).iter().zip(expected) {
            assert!((check.utilization - utilisation).abs() < 3e-3 * utilisation.max(0.1), "x = {x} m, {}: {}", check.id, check.utilization);
            assert!(check.explanation.en.contains("neighbouring footings: footing-F") && check.explanation.de.contains("Nachbarfundamenten: footing-F"), "{}", check.id);
        }
    }
}

/// ➖️ No number of the showcase or of the design cases, negated, made ten thousand times larger or smaller or cut to a tenth, gives a row with a negative or endless utilisation: such a row would count as met. The slopes have the same law in the web edits of the scene, on a smaller document, because every change runs their circle search.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
        match value {
            serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
            serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
            serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
            _ => {}
        }
    }
    type Units = semio_s_artifact_norm_en1997_checks::En1997Units;
    let showcase = semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("the full showcase");
    let (mut tried, mut found) = (0, Vec::new());
    for document in [showcase, semio_s_artifact_norm_en1997_checks::catalogue_demo_document()].map(|document| En1997Snapshot { slopes: Vec::new(), ..document }) {
        let tree = serde_json::to_value(&document).expect("JSON");
        let units = Units::units(&document);
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            let path = at[1..].replace('/', ".");
            for factor in [-1.0, 1e4, 0.1, 1e-4] {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() { serde_json::json!((value * factor).round().max(0.0) as u64) } else { serde_json::json!(value * factor) };
                let Ok(changed) = serde_json::from_value::<En1997Snapshot>(changed) else { continue };
                tried += 1;
                let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !check.utilization.is_finite() || check.utilization < 0.0).map(|check| format!("{path} = {}: {} {} {:?}", value * factor, check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 1500, "{tried} documents");
    assert!(found.is_empty(), "{} of {tried}:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
