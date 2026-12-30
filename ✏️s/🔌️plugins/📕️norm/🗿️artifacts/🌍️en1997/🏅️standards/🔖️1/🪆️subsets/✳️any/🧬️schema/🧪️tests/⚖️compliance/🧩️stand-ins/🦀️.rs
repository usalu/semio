/// 🧩️ A document check that puts a value in place of an entry says so: a favourable value or one without a source keeps the row open and names the field in both languages, and the entered value gives the same number without that reason. The ground behind the walls is entered, so each row has the one gap of its case.
#[test]
fn a_value_in_place_of_an_entry_is_open_and_names_the_field() {
    let demo = || {
        let mut doc = semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("the full showcase");
        doc.cases.clear();
        doc.retaining_walls.iter_mut().for_each(|wall| (wall.backfill_slope_deg, wall.back_batter_deg) = (Some(0.0), Some(0.0)));
        doc
    };
    let row = |doc: &En1997Snapshot, id: &str| check_project(doc).checks.into_iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no row {id}"));
    let number = |check: &semio_s_plugin_norm_compliance::CheckResult| (check.computed.value, check.utilization);
    let names = |check: &semio_s_plugin_norm_compliance::CheckResult, field: &str| check.remedies.iter().any(|remedy| remedy.target.path.ends_with(&format!(".{field}")));
    type Change = fn(&mut En1997Snapshot, f64);
    let pile = demo().piles.iter().position(|pile| pile.settling_thickness > 0.0).expect("a pile in settling ground");
    let well = demo().layer_waters.iter().position(|water| water.well_radius > 0.0).expect("a well");
    let lab = demo().lab_tests.iter().position(|test| test.compression_index > 0.0).expect("an oedometer test");
    assert_eq!((pile, well, lab), (1, 2, 1), "the changes below address these rows");
    let cases: [(Change, f64, String, &str); 4] = [
        (|doc, value| doc.piles[1].negative_friction_beta = value, 0.25, format!("en1997.pile-05.downdrag.{}", demo().piles[pile].id), "negativeFrictionBeta"),
        (|doc, value| doc.anchors[0].test_factor = value, 1.1, format!("en1997.anc-01.pullout.{}", demo().anchors[0].id), "testFactor"),
        (|doc, value| doc.retaining_walls[0].ocr = value, 1.0, format!("en1997.rw-04.k0.{}", demo().retaining_walls[0].id), "ocr"),
        (|doc, value| (doc.lab_tests[1].preload_stress, doc.lab_tests[1].swelling_index) = (1.0e9, value * doc.lab_tests[1].compression_index), 0.1, format!("en1997.sls-02.s_c.{}", demo().lab_tests[lab].id), "swellingIndex"),
    ];
    for (change, entered, id, field) in cases {
        let (mut empty, mut full) = (demo(), demo());
        change(&mut empty, 0.0);
        change(&mut full, entered);
        let (empty, full) = (row(&empty, &id), row(&full, &id));
        assert!((number(&empty).0 - number(&full).0).abs() <= 1e-9 * number(&full).0.abs() && (number(&empty).1 - number(&full).1).abs() <= 1e-9, "{id}: {:?} {:?}", number(&empty), number(&full));
        assert_eq!(empty.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(names(&empty, field) && empty.explanation.en.contains("this entry is missing") && empty.explanation.de.contains("diese Eingabe fehlt"), "{id}: {:?}", empty.explanation);
        assert!(!names(&full, field) && !full.explanation.en.contains("this entry is missing"), "{id}: {:?}", full.explanation);
    }
    let mut doc = demo();
    doc.layer_waters[well].influence_radius = 0.0;
    let discharge = row(&doc, &format!("en1997.dew-01.q.{}", doc.layer_waters[well].id));
    assert!(discharge.status == CheckStatus::UnverifiedBasis && names(&discharge, "influenceRadius"), "{discharge:?}");
}

/// 💧️ The full showcase and the ground showcase give a discharge for their pumped well. A water level in the well above the groundwater, or a radius of influence inside the well, is refused in a row that says what to correct, never shown as a negative discharge.
#[test]
fn a_shipped_well_has_a_discharge_and_an_impossible_well_says_why_it_has_none() {
    let full = semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("the full showcase");
    let ground = semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/ground-showcase-pass/🔣️.json")).expect("the ground showcase");
    let rows = |doc: &En1997Snapshot| check_project(doc).checks.into_iter().filter(|check| check.id.starts_with("en1997.dew-01.") && check.id.ends_with(".water-sand-well")).collect::<Vec<_>>();
    for doc in [&full, &ground] {
        let shown = rows(doc);
        assert!(shown.iter().any(|check| check.id == "en1997.dew-01.q.water-sand-well") && shown.iter().all(|check| check.id != "en1997.dew-01.input.water-sand-well"), "{shown:?}");
    }
    type Change = fn(&mut semio_s_artifact_norm_en1997_model::LayerWater);
    let impossible: [(Change, &str, &str); 2] = [
        (|water| water.well_water_depth = 3.0, "must be below the undisturbed level", "muss unter dem ungestörten Wasserstand liegen"),
        (|water| water.influence_radius = 0.1, "must be larger than the well radius", "muss größer sein als der Brunnenradius"),
    ];
    for (change, en, de) in impossible {
        let mut doc = full.clone();
        change(doc.layer_waters.iter_mut().find(|water| water.id == "water-sand-well").expect("the well"));
        let shown = rows(&doc);
        assert!(shown.len() == 1 && shown[0].id == "en1997.dew-01.input.water-sand-well" && shown[0].status == CheckStatus::UnverifiedBasis, "{shown:?}");
        assert!(shown[0].explanation.en.contains(en) && shown[0].explanation.de.contains(de) && !shown[0].remedies.is_empty(), "{:?}", shown[0].explanation);
    }
}

/// 🧩️ An input the document has no field for is named with its value; a row that fails states the value but claims no open limit.
#[test]
fn an_input_without_a_field_is_stated_and_never_softens_a_failure() {
    let doc = compliant_demo();
    let report = check_project(&doc);
    for (id, words) in [
        ("en1997.9.sliding.", "friction angle of the ground under the base"),
        ("en1997.9.overturning.", "slope of the ground behind the wall"),
        ("en1997.11.bishop.", "load on the crest of the slope"),
        ("en1997.6.5.bearing.", "along the length of the footing"),
        ("en1997.pile-06.block.", "bearing factor N_c of the block base"),
        ("en1997.rw-03.e_p", "share of the passive pressure"),
        ("en1997.anc-03.a_d.", "(Kranz) is not checked"),
    ] {
        let check = report.checks.iter().find(|check| check.id.starts_with(id)).unwrap_or_else(|| panic!("no row {id}"));
        assert!(check.explanation.en.contains(words) && check.explanation.en.contains("not verified, because") && check.explanation.de.contains("nicht nachgewiesen, weil"), "{id}: {:?}", check.explanation);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
    }
    let mut doc = compliant_demo();
    doc.piles[0].settling_thickness = 4.0;
    doc.piles[0].negative_friction_beta = 400.0;
    let report = check_project(&doc);
    let dragged = report.checks.iter().find(|check| check.id.starts_with("en1997.pile-05.downdrag.")).expect("downdrag");
    assert!(dragged.status == CheckStatus::Fail && dragged.utilization > 1.0 && !dragged.remedies.is_empty(), "an overloaded pile in settling ground fails: {dragged:?}");
    let mut doc = compliant_demo();
    doc.retaining_walls[0].horizontal_permanent = 1.0e9;
    let report = check_project(&doc);
    let sliding = report.checks.iter().find(|check| check.id.starts_with("en1997.9.sliding.")).expect("sliding");
    assert!(sliding.status == CheckStatus::Fail && sliding.explanation.en.contains("friction angle of the ground under the base") && !sliding.explanation.en.contains("not verified, because"), "{sliding:?}");
}

/// 💧️ The infinite slope follows the groundwater of the document: inside the slope it seeps, below it the ground is dry.
#[test]
fn the_infinite_slope_seeps_where_the_groundwater_stands_in_the_slope() {
    let value = |level: f64| {
        let mut doc = compliant_demo();
        doc.groundwater_level = level;
        let id = format!("en1997.slope-03.infinite_slope.{}", doc.slopes[0].id);
        check_project(&doc).checks.into_iter().find(|check| check.id == id).expect("infinite slope").computed.value
    };
    let height = compliant_demo().slopes[0].height;
    let (wet, dry) = (value(0.5 * height), value(height + 1.0));
    assert!(wet > 1.2 * dry, "seepage lowers the resistance: {wet} against {dry}");
}
