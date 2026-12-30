use super::*;
use scene::projection_kit::test_support::{assert_diagram_laws, assert_handle_laws, assert_scene_laws, entity, revision};
use scene::{canonical_json, Series, Validate};
use std::collections::BTreeSet;

fn scene_of(document: &Vdi3805Snapshot) -> StructuralScene {
    let report = inferences::evaluate(document);
    project(&SceneInput { document, report: &report, revision: revision() })
}

fn fixtures() -> Vec<(&'static str, Vdi3805Snapshot)> {
    vec![
        ("valve", model::conforming_valve_dataset()),
        ("valve-fail", model::nonconforming_valve_dataset()),
        ("radiator", model::conforming_radiator_dataset()),
        ("pump", model::conforming_pump_dataset()),
        ("generator", model::conforming_heat_generator_dataset()),
        ("empty", Vdi3805Snapshot { catalog: model::ManufacturerCatalog { products: vec![], ..model::conforming_valve_dataset().catalog }, geometry: Default::default(), curves: Default::default(), ..model::conforming_valve_dataset() }),
    ]
}

#[test]
fn the_scene_of_every_fixture_validates() {
    for (name, document) in fixtures() {
        let scene = scene_of(&document);
        assert_scene_laws(&scene);
        assert_eq!(scene.validate(), Ok(()), "violations in {name}");
    }
}

#[test]
fn ids_are_unique_and_layers_exist() {
    for (name, document) in fixtures() {
        let scene = scene_of(&document);
        let ids: BTreeSet<_> = scene.entities.iter().map(|e| e.entity.id.clone()).collect();
        assert_eq!(ids.len(), scene.entities.len(), "{name}");
        let layers: BTreeSet<_> = scene.layers.iter().map(|l| l.id.as_str()).collect();
        assert!(scene.entities.iter().all(|e| layers.contains(e.layer.as_str())), "{name}");
    }
}

#[test]
fn projection_is_deterministic() {
    let document = model::conforming_valve_dataset();
    assert_eq!(canonical_json(&scene_of(&document)), canonical_json(&scene_of(&document)));
}

#[test]
fn every_row_of_the_document_is_a_scene_entity() {
    for (name, document) in fixtures() {
        let scene = scene_of(&document);
        let ids: BTreeSet<_> = scene.entities.iter().map(|e| e.entity.id.as_str()).collect();
        for entity in entities_of(&document) {
            assert!(ids.contains(entity.id.as_str()), "{name}: {} is not drawn", entity.id);
        }
    }
}

#[test]
fn a_product_is_drawn_at_the_size_of_its_geometry() {
    let document = model::conforming_valve_dataset();
    let scene = scene_of(&document);
    let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Box { size, .. } }) = &entity(&scene, "VLV-50-001").geometry else { panic!("the valve is no box") };
    let bbox = document.geometry.get("geom-valve-50").expect("geometry").evaluate_bbox();
    assert!((size.x - (bbox.max_x - bbox.min_x)).abs() < 1e-12 && (size.y - (bbox.max_y - bbox.min_y)).abs() < 1e-12 && (size.z - (bbox.max_z - bbox.min_z)).abs() < 1e-12);
}

#[test]
fn a_radiator_without_geometry_is_drawn_from_its_extent() {
    let document = model::conforming_radiator_dataset();
    let scene = scene_of(&document);
    let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Box { size, .. } }) = &entity(&scene, "RAD-600").geometry else { panic!("the radiator is no box") };
    assert_eq!((size.x, size.y, size.z), (0.6, 0.1, 0.6));
}

#[test]
fn a_pump_is_drawn_as_a_cylinder() {
    let document = model::conforming_pump_dataset();
    let id = document.catalog.products[0].id.clone();
    let scene = scene_of(&document);
    assert!(matches!(entity(&scene, &id).geometry, scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Cylinder { .. } })));
}

#[test]
fn a_failing_check_colours_its_product() {
    let document = model::nonconforming_valve_dataset();
    let report = inferences::evaluate(&document);
    let failing: BTreeSet<String> = report.checks.iter().filter(|c| c.status == norm::CheckStatus::Fail).map(|c| c.subject.entity_id.clone()).collect();
    let scene = scene_of(&document);
    assert!(scene.entities.iter().any(|e| failing.contains(&e.entity.id) && e.appearance.style == scene::StyleState::Error));
}

#[test]
fn diagrams_obey_the_laws() {
    for (_, document) in fixtures() {
        let report = inferences::evaluate(&document);
        assert_diagram_laws(&diagrams(&document, &report, None));
    }
}

#[test]
fn the_radiator_curve_follows_the_en_442_closed_form() {
    let document = model::conforming_radiator_dataset();
    let report = inferences::evaluate(&document);
    let all = diagrams(&document, &report, Some("RAD-600"));
    let output = all.iter().find(|d| d.id == "output:RAD-600").expect("output curve");
    let Series::Polyline { points, .. } = &output.series[0] else { panic!("polyline") };
    assert_eq!(points.len(), diagrams::SAMPLES);
    for point in points {
        let expected = 1200.0 * (point.x / diagrams::delta_t_nominal_k()).powf(1.3);
        assert!((point.y - expected).abs() < 1e-9 * expected.max(1.0), "{point:?}");
    }
    assert!((diagrams::radiator_output_w(1200.0, 1.3, diagrams::delta_t_nominal_k()) - 1200.0).abs() < 1e-9);
    assert!(points.windows(2).all(|w| w[0].y < w[1].y), "the output grows with the excess temperature");
}

#[test]
fn the_valve_drop_follows_the_square_law() {
    let document = model::conforming_valve_dataset();
    let report = inferences::evaluate(&document);
    let all = diagrams(&document, &report, Some("VLV-50-001"));
    let drop = all.iter().find(|d| d.id == "drop:VLV-50-001").expect("drop curve");
    let rho = diagrams::water_density_kg_m3(diagrams::HEATING_WATER_C) / diagrams::KVS_REFERENCE_DENSITY_KG_M3;
    assert!((rho - 0.977_76).abs() < 2e-5, "70 °C water is 977.76 kg/m³");
    assert!((diagrams::valve_pressure_drop_bar(4.5, 4.5, 20.0) - diagrams::water_density_kg_m3(20.0) / 1000.0).abs() < 1e-12);
    assert!((diagrams::valve_pressure_drop_bar(4.5, 9.0, 4.0) - 4.0 * diagrams::water_density_kg_m3(4.0) / 1000.0).abs() < 1e-12);
    assert!((diagrams::delta_t_nominal_k() - 49.832_887).abs() < 1e-6);
    assert_eq!(drop.table_twin.columns.len(), 2);
}

#[test]
fn a_curve_diagram_has_one_draggable_marker_per_point() {
    let document = model::conforming_valve_dataset();
    let report = inferences::evaluate(&document);
    let all = diagrams(&document, &report, Some("VLV-50-001"));
    let curve = all.iter().find(|d| d.id == "curve:VLV-50-001/curve-kvs").expect("curve diagram");
    assert_eq!(curve.markers.len(), document.curves.get("curve-kvs").expect("curve").points.len());
    assert_eq!(curve.markers[1].binding.as_ref().map(|b| b.path.as_str()), Some("curves[id=curve-kvs].points[1].y"));
}

#[test]
fn an_unknown_focus_has_no_diagrams() {
    let document = model::conforming_valve_dataset();
    assert!(diagrams(&document, &inferences::evaluate(&document), Some("nope")).is_empty());
}

#[test]
fn handles_are_lawful_and_write_document_leaves() {
    let document = model::conforming_valve_dataset();
    let all = handles(&document, &entities_of(&document));
    assert_eq!(all.len(), 7, "three face grips on the valve and on its geometry, the nominal diameter grip of the accessory valve");
    assert_handle_laws(&all);
    let width = all.iter().find(|h| h.id == "VLV-50-001:width").expect("width grip");
    assert_eq!(width.writes[0].path, "geometry[id=geom-valve-50].bbox.maxX");
    assert!((width.writes[0].map.apply(0.15) - 0.15).abs() < 1e-12, "the resting grip reads the stored extent back");
}

#[test]
fn every_check_is_drawn_on_its_row_or_the_badge() {
    for (name, document) in fixtures() {
        let report = inferences::evaluate(&document);
        for check in &report.checks {
            assert!(route_of(&document, check).is_some(), "{name}: {} has no route", check.id);
        }
    }
}

#[test]
fn the_golden_scene_matches_the_committed_bytes() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🧫️fixtures/🏛️scene/🔣️.json");
    scene::projection_kit::test_support::assert_golden(path, &canonical_json(&scene_of(&model::conforming_valve_dataset())));
}

#[test]
fn the_independent_oracle_agrees() {
    let document = model::conforming_radiator_dataset();
    let report = inferences::evaluate(&document);
    let all = diagrams(&document, &report, Some("RAD-600"));
    let output = all.iter().find(|d| d.id == "output:RAD-600").expect("output curve");
    let columns: Vec<&Vec<f64>> = output.table_twin.columns.iter().map(|c| &c.values).collect();
    let valve = model::conforming_valve_dataset();
    let valve_report = inferences::evaluate(&valve);
    let valve_all = diagrams(&valve, &valve_report, Some("VLV-50-001"));
    let drop = valve_all.iter().find(|d| d.id == "drop:VLV-50-001").expect("drop curve");
    let drop_columns: Vec<&Vec<f64>> = drop.table_twin.columns.iter().map(|c| &c.values).collect();
    let layout = Layout::of(&valve);
    let grips: Vec<serde_json::Value> = handles(&valve, &entities_of(&valve)).iter().filter(|h| h.id.starts_with("VLV-50-001:")).map(|h| {
        let pose = layout.pose("VLV-50-001").expect("pose");
        let (start, rest) = match h.id.as_str() {
            "VLV-50-001:width" => (pose.min.x, pose.min.x + pose.size.x),
            "VLV-50-001:depth" => (pose.min.y, pose.min.y + pose.size.y),
            _ => (pose.min.z, pose.min.z + pose.size.z),
        };
        let stored = valve.geometry.get("geom-valve-50").expect("geometry").bbox;
        let (low, value) = match h.id.as_str() {
            "VLV-50-001:width" => (stored.min_x, stored.max_x),
            "VLV-50-001:depth" => (stored.min_y, stored.max_y),
            _ => (stored.min_z, stored.max_z),
        };
        serde_json::json!({"id": h.id, "low": low, "start": start, "scale": 1.0, "rest": rest, "stored": value})
    }).collect();
    let input = serde_json::json!({
        "radiator": {"standardOutputW": 1200.0, "exponent": 1.3, "deltaT": columns[0], "outputW": columns[1]},
        "valve": {"kvs": 4.5, "waterC": diagrams::HEATING_WATER_C, "flowM3H": drop_columns[0], "dropBar": drop_columns[1]},
        "grips": grips,
    });
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🔮️oracles/🐍️.py");
    let output = norm::python_oracle::run_ok(script, &[], Some(input.to_string().as_bytes()));
    let verdict = String::from_utf8_lossy(&output.stdout);
    assert!(verdict.contains("\"ok\": true"), "oracle verdict: {verdict}");
}

#[test]
fn an_edit_changes_only_the_fingerprints_of_the_entities_it_touches() {
    use scene::projection::{KitDoc, StructuralProjection, ViewOptions};
    let before = model::conforming_valve_dataset();
    let mut after = before.clone();
    after.geometry.get_mut("geom-valve-50").expect("geometry").bbox.max_x = 0.30;
    let entities = entities_of(&before);
    let projection = Vdi3805Projection::default();
    let print = |d: &Vdi3805Snapshot| projection.fingerprints(&KitDoc { snapshot: d, placements: &[], view: ViewOptions::none() }, &entities);
    let (a, b) = (print(&before), print(&after));
    let changed: Vec<&str> = entities.iter().zip(a.iter().zip(&b)).filter(|(_, (x, y))| x != y).map(|(e, _)| e.id.as_str()).collect();
    assert_eq!(changed, ["VLV-50-001", "ACT-01", "geom-valve-50"], "the widened valve pushes its neighbour along the row, the neighbour pose is part of its fingerprint");
    let mut renamed = before.clone();
    renamed.catalog.products[1].title = model::bilingual("Stellantrieb 2", "Actuator 2");
    let c = print(&renamed);
    let touched: Vec<&str> = entities.iter().zip(a.iter().zip(&c)).filter(|(_, (x, y))| x != y).map(|(e, _)| e.id.as_str()).collect();
    assert_eq!(touched, ["ACT-01"]);
}

#[test]
fn a_radiator_without_geometry_has_extent_grips_on_its_attributes() {
    let document = model::conforming_radiator_dataset();
    let all = handles(&document, &entities_of(&document));
    assert_eq!(all.iter().filter(|h| h.id.starts_with("RAD-600:")).count(), 3);
    let length = all.iter().find(|h| h.id == "RAD-600:width").expect("length grip");
    assert_eq!(length.writes[0].path, "catalog.products[id=RAD-600].configuration.attributes.lengthM");
    assert!((length.writes[0].map.apply(0.6) - 0.6).abs() < 1e-12);
}

#[test]
fn attribute_grips_rest_at_the_stored_values() {
    let mut pump = model::conforming_pump_dataset();
    pump.catalog.products[0].configuration.geometry_ref = None;
    let generator = model::conforming_heat_generator_dataset();
    let valve = model::conforming_valve_dataset();
    for (document, id, tag, stored) in [
        (&pump, pump.catalog.products[0].id.clone(), "head", match &pump.catalog.products[0].configuration.attributes { model::SheetAttributes::PumpHeating(a) => a.nominal_head_m, _ => panic!("pump") }),
        (&pump, pump.catalog.products[0].id.clone(), "dn", match &pump.catalog.products[0].configuration.attributes { model::SheetAttributes::PumpHeating(a) => f64::from(a.dn_discharge), _ => panic!("pump") }),
        (&generator, generator.catalog.products[0].id.clone(), "output", match &generator.catalog.products[0].configuration.attributes { model::SheetAttributes::HeatGenerator(a) => a.nominal_heat_output_w, _ => panic!("generator") }),
        (&valve, "ACT-01".to_owned(), "dn", 50.0),
    ] {
        let grips = handles(document, &entities_of(document));
        let grip = grips.iter().find(|h| h.id == format!("{id}:{tag}")).unwrap_or_else(|| panic!("{id}:{tag}"));
        let rest = match &grip.kind { scene::HandleKind::ScalarAlong { axis, .. } => grip.anchor.x * axis.x + grip.anchor.y * axis.y + grip.anchor.z * axis.z, _ => panic!("scalar grip") };
        let read = grip.writes[0].map.apply(rest);
        assert!((read - stored).abs() <= 1e-6 * stored.abs().max(1.0), "{id}:{tag} reads {read}, stored {stored}");
        assert!(grip.writes[0].path.contains(&format!("catalog.products[id={id}].configuration.attributes.")));
    }
}

#[test]
fn the_radiator_and_valve_laws_match_the_cross_check_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🔣️.json")).expect("vectors");
    let nominal = vectors["deltaTNominalK"].as_f64().expect("nominal");
    assert!((diagrams::delta_t_nominal_k() - nominal).abs() < 1e-12 * nominal);
    for row in vectors["radiators"].as_array().expect("radiators") {
        let got = diagrams::radiator_output_w(row["standardOutputW"].as_f64().unwrap(), row["n"].as_f64().unwrap(), row["deltaTLogK"].as_f64().unwrap());
        let want = row["outputW"].as_f64().unwrap();
        assert!((got - want).abs() <= 1e-9 * want, "{row}");
    }
    for row in vectors["valves"].as_array().expect("valves") {
        let got = diagrams::valve_pressure_drop_bar(row["kvsM3H"].as_f64().unwrap(), row["flowM3H"].as_f64().unwrap(), row["waterC"].as_f64().unwrap());
        let want = row["dropBar"].as_f64().unwrap();
        assert!((got - want).abs() <= 3e-5 * want, "{row}");
    }
}

#[test]
fn a_product_whose_id_no_path_can_write_is_drawn_at_its_position() {
    let mut document = model::conforming_valve_dataset();
    document.catalog.products[0].id = "VLV.50".into();
    let scene = scene_of(&document);
    assert_eq!(scene.validate(), Ok(()));
    let path = entities_of(&document)[0].path.clone();
    assert!(path.starts_with("catalog.products[0]"), "{path}");
}

/// 📏️ A catalogue longer than the scene draws the first rows and says so in both languages, in the legend and in the description.
#[test]
fn a_long_catalogue_draws_the_first_rows_and_says_so() {
    let mut document = model::conforming_radiator_dataset();
    let row = document.catalog.products[0].clone();
    for held in [layout::MOST_DRAWN, layout::MOST_DRAWN + 1, 50_000] {
        document.catalog.products = (0..held).map(|index| { let mut row = row.clone(); row.id = format!("P{index}"); row }).collect();
        let start = std::time::Instant::now();
        let scene = scene_of(&document);
        assert!(start.elapsed() < std::time::Duration::from_secs(60), "{held} products took {:?}", start.elapsed());
        let drawn = scene.entities.iter().filter(|e| e.entity.path.starts_with("catalog.products")).count();
        assert_eq!(drawn, layout::MOST_DRAWN);
        let title = scene.legends.iter().find(|legend| legend.id == "roles").map(|legend| legend.title.clone()).expect("the product groups");
        let (en, de) = (format!("(first {} of {held} products drawn)", layout::MOST_DRAWN), format!("(erste {} von {held} Produkte gezeichnet)", layout::MOST_DRAWN));
        for text in [&title, &scene.description] {
            assert_eq!((text.en.contains(&en), text.de.contains(&de)), (held > layout::MOST_DRAWN, held > layout::MOST_DRAWN), "{} / {}", text.en, text.de);
        }
    }
}

/// 📈️ A long curve and a long list of diagrams stop at their bounds, and the title says so in both languages.
#[test]
fn long_curves_and_many_diagrams_say_what_is_left_out() {
    let mut document = model::conforming_pump_dataset();
    let key = document.curves.keys().next().expect("a curve").clone();
    let held = diagrams::MOST_POINTS + 1;
    document.curves.get_mut(&key).expect("a curve").points = (0..held).map(|index| model::CurvePoint { x: index as f64, y: 1.0 }).collect();
    let row = document.catalog.products.iter().find(|p| diagrams::curve_ids(&document, p).contains(&key)).expect("a product with the curve").clone();
    let of_curve = |drawn: &[scene::Diagram2d]| drawn.iter().find(|d| d.id.starts_with("curve:")).cloned().expect("a curve diagram");
    let curve = of_curve(&diagrams(&document, &inferences::evaluate(&document), None));
    assert!(curve.title.en.contains(&format!("(first {} of {held} points)", diagrams::MOST_POINTS)) && curve.title.de.contains(&format!("(erste {} von {held} Punkte)", diagrams::MOST_POINTS)), "{:?}", curve.title);
    assert_eq!(curve.markers.iter().filter(|m| m.binding.is_some()).count(), diagrams::MOST_POINTS);
    document.catalog.products = (0..2 * diagrams::MOST_DIAGRAMS).map(|index| { let mut row = row.clone(); row.id = format!("P{index}"); row }).collect();
    let many = diagrams(&document, &inferences::evaluate(&document), None);
    let ours: Vec<_> = many.iter().filter(|d| d.focus.is_some()).collect();
    assert_eq!(ours.len(), diagrams::MOST_DIAGRAMS);
    let last = &ours[ours.len() - 1].title;
    assert!(last.en.contains("more are not drawn") && last.de.contains("weitere sind nicht gezeichnet"), "{last:?}");
}

/// 📶️ The bindings read in one pass are the bindings of the single rows.
#[test]
fn the_bindings_of_one_pass_equal_the_single_bindings() {
    for (name, document) in fixtures() {
        let report = inferences::evaluate(&document);
        let all = bindings(&document, &report);
        for id in document.catalog.products.iter().map(|p| p.id.as_str()).chain(document.geometry.keys().map(String::as_str)) {
            assert_eq!(all.get(id).cloned(), binding(&document, &report, &[id]), "{name}: {id}");
        }
    }
}

/// 🔢️ A number at the edge of what a file can hold never reaches the drawing as an endless coordinate: the point or grip is left out and the title of the diagram says so in both languages.
#[test]
fn extreme_numbers_leave_no_endless_coordinate() {
    let edit = |mut document: Vdi3805Snapshot, change: &dyn Fn(&mut Vdi3805Snapshot)| {
        change(&mut document);
        document
    };
    let attributes = |change: fn(&mut model::SheetAttributes)| move |document: &mut Vdi3805Snapshot| document.catalog.products.iter_mut().for_each(|product| change(&mut product.configuration.attributes));
    let exponent = attributes(|held| if let model::SheetAttributes::Radiator(a) = held { a.heat_exponent_n = 65_535.0 });
    let output = attributes(|held| if let model::SheetAttributes::Radiator(a) = held { a.standard_output_w = f64::MAX });
    let kvs = attributes(|held| if let model::SheetAttributes::ValveHeating(a) = held { a.kvs_m3_s = f64::MAX });
    let flow = attributes(|held| if let model::SheetAttributes::PumpHeating(a) = held { a.nominal_flow_m3_s = f64::MAX });
    let documents = [
        ("exponent", edit(model::conforming_radiator_dataset(), &exponent)),
        ("output", edit(model::conforming_radiator_dataset(), &output)),
        ("kvs", edit(model::conforming_valve_dataset(), &kvs)),
        ("flow", edit(model::conforming_pump_dataset(), &flow)),
    ];
    for (name, document) in documents {
        let drawn = diagrams(&document, &inferences::evaluate(&document), None);
        assert!(drawn.iter().all(|diagram| diagram.validate() == Ok(())), "{name}");
        assert!(drawn.iter().any(|diagram| diagram.title.en.contains("outside the range of our model are not drawn") && diagram.title.de.contains("außerhalb des Bereichs unseres Modells sind nicht gezeichnet")), "{name}");
    }
    let mut document = model::conforming_valve_dataset();
    let key = document.geometry.keys().next().expect("a geometry").clone();
    document.geometry.get_mut(&key).expect("a geometry").parameters.cold_insert("scale".into(), f64::MIN_POSITIVE);
    let grips = handles(&document, &[scene::EntityRef::new(scene::EntityKind::Solid, key.clone(), format!("geometry[id={key}]"))]);
    assert!(grips.iter().flat_map(|grip| &grip.writes).all(|write| write.map.base.is_finite() && write.map.k.is_finite()));
}

fn live_of(document: &Vdi3805Snapshot) -> StructuralScene {
    live_scene_of(document, &inferences::evaluate(document))
}

fn refusal_note(scene: &StructuralScene) -> LocalizedCopy {
    let Some(scene::Annotation::Label { id, anchor, text, tone }) = scene.annotations.first() else { panic!("no note stands first") };
    assert_eq!((id.as_str(), *tone), (refusal::REFUSAL_NOTE_ID, scene::Tone::Error));
    assert!(anchor.x.is_finite() && anchor.y.is_finite() && anchor.z.is_finite() && scene.bounds.validate().is_ok(), "the camera finds the note");
    assert!(scene.description.en.contains(&text.en) && scene.description.de.contains(&text.de), "the screen reader says the note");
    text.clone()
}

/// 🚨️ A scene the validator accepts carries no note, neither with its report nor before the report is there.
#[test]
fn an_accepted_scene_has_no_refusal_note() {
    for (name, document) in fixtures() {
        for scene in [live_of(&document), live_scene_of(&document, &CheckReport::default())] {
            assert_eq!(scene.validate(), Ok(()), "{name}");
            assert!(scene.annotations.iter().all(|a| a.id() != refusal::REFUSAL_NOTE_ID) && !scene.description.en.contains("Drawing fault"), "{name}");
        }
    }
}

/// 💬️ Every text of the scenes and diagrams of all sheet datasets writes the decimal sign of its language and shows neither a CamelCase or snake_case name nor a stored choice.
#[test]
fn every_text_of_the_picture_has_the_decimal_sign_of_its_language_and_no_internal_name() {
    use checks::names::{CONNECTION_MEDIUM_NAMES, FUEL_TYPE_NAMES};
    let word_of = |word: &str| word.trim_matches(|sign: char| !sign.is_alphanumeric()).to_owned();
    let words = |text: &str| text.split('`').step_by(2).flat_map(str::split_whitespace).map(word_of).collect::<Vec<_>>();
    let decimal = |word: &str, sign: char| word.split_once(sign).is_some_and(|(whole, part)| !whole.is_empty() && !part.is_empty() && whole.chars().chain(part.chars()).all(|c| c.is_ascii_digit()));
    let internal = |word: &str| word != "kW" && !word.contains("Φ_N") && !word.contains("ΔT_N") && (word.contains('_') || word.chars().zip(word.chars().skip(1)).any(|(a, b)| a.is_lowercase() && b.is_uppercase()));
    let choices: BTreeSet<&str> = [FUEL_TYPE_NAMES, CONNECTION_MEDIUM_NAMES].into_iter().flatten().map(|(code, _, _)| *code).collect();
    let (mut faults, mut read) = (BTreeSet::new(), 0);
    for sheet in [2, 3, 4, 5, 6, 7, 8, 16, 19, 22, 53, 60] {
        for document in [model::conforming_blatt_dataset(sheet), model::nonconforming_blatt_dataset(sheet)] {
            let report = inferences::evaluate(&document);
            for shown in std::iter::once(canonical_json(&live_scene_of(&document, &report))).chain(diagrams(&document, &report, None).iter().map(canonical_json)) {
                for pair in shown.split("{\"de\":\"").skip(1) {
                    let (de, rest) = pair.split_once("\",\"en\":\"").expect("a text holds both languages");
                    let en = rest.split("\"}").next().unwrap_or_default();
                    read += 1;
                    let (english, german) = (words(en), words(de));
                    let wrong = english.iter().any(|word| decimal(word, ',')) || german.iter().any(|word| decimal(word, '.') || choices.contains(word.as_str())) || english.iter().chain(&german).any(|word| internal(word));
                    if wrong {
                        faults.insert(format!("sheet {sheet}: {en} | {de}"));
                    }
                }
            }
        }
    }
    assert!(read > 200, "{read} texts read");
    assert!(faults.is_empty(), "{faults:#?}");
}

/// 📚️ The new document, an emptied one and the model's dataset of every shipped sheet are drawn live without a refusal note, with every entity of the plain pass; the shipped documents themselves, which partly differ from these datasets, are drawn by the ownership test of the editor.
#[test]
fn no_shipped_document_is_drawn_with_a_refusal_note() {
    let conforming = [2, 3, 4, 5, 6, 7, 8, 16, 19, 22, 53, 60].map(|sheet| (format!("blatt-{sheet}"), model::conforming_blatt_dataset(sheet)));
    let failing = [2, 3, 4, 5, 6, 7, 8, 16, 19, 53, 60].map(|sheet| (format!("blatt-{sheet}-fail"), model::nonconforming_blatt_dataset(sheet)));
    let new = [("new".to_owned(), Vdi3805Snapshot::default())];
    for (name, document) in fixtures().into_iter().map(|(name, document)| (name.to_owned(), document)).chain(new).chain(conforming).chain(failing) {
        let live = live_of(&document);
        assert!(live.annotations.iter().all(|note| note.id() != refusal::REFUSAL_NOTE_ID), "{name}: {}", live.description.en);
        assert_eq!(live.entities.len(), scene_of(&document).entities.len(), "{name}");
    }
}

/// 🚨️ Two rows with one id are both drawn, and the note names each of them with its place and the reason in both languages.
#[test]
fn a_refused_scene_names_the_objects_that_share_an_id() {
    let mut document = model::conforming_valve_dataset();
    document.catalog.products[1].id = "VLV-50-001".into();
    let scene = live_of(&document);
    assert_eq!(scene.entities.iter().filter(|e| e.entity.id == "VLV-50-001").count(), 2);
    let note = refusal_note(&scene);
    assert_eq!(note.en, "Drawing fault, the scene may be wrong or incomplete. Catalogue product VLV-50-001 (no. 1 in the list): another object has the same id; Catalogue product VLV-50-001 (no. 2 in the list): another object has the same id.");
    assert_eq!(note.de, "Zeichenfehler, die Darstellung kann falsch oder unvollständig sein. Katalogprodukt VLV-50-001 (Nr. 1 der Liste): ein anderes Objekt hat dieselbe ID; Katalogprodukt VLV-50-001 (Nr. 2 der Liste): ein anderes Objekt hat dieselbe ID.");
}

/// 🚨️ A connection without a finite position is left out, the rest of the scene stays in sight and the note names its geometry; two connections with one id are told as well.
#[test]
fn a_refused_label_names_its_geometry() {
    let mut endless = model::conforming_valve_dataset();
    let geometry = endless.geometry.get_mut("geom-valve-50").expect("geometry");
    let connection = geometry.connections.first().expect("a connection").clone();
    geometry.connections[0].position[0] = f64::INFINITY;
    let scene = live_of(&endless);
    let note = refusal_note(&scene);
    let port = format!("geom-valve-50:port:{}", connection.id);
    assert!(scene.annotations.iter().all(|a| a.id() != port) && scene.owners.iter().all(|o| o.id != port));
    assert_eq!(scene.validate(), Ok(()), "what is left can be drawn");
    assert!(note.en.contains("Parametric geometry geom-valve-50: a label, for example of a connection, has no finite position and is not drawn."), "{}", note.en);
    assert!(note.de.contains("Parametrische Geometrie geom-valve-50: eine Beschriftung, zum Beispiel eines Anschlusses, hat keine endliche Lage und ist nicht gezeichnet."), "{}", note.de);
    let mut twice = model::conforming_valve_dataset();
    twice.geometry.get_mut("geom-valve-50").expect("geometry").connections.push(connection);
    let note = refusal_note(&live_of(&twice));
    assert!(note.en.ends_with("Parametric geometry geom-valve-50: two labels, for example two connections, have the same id."), "{}", note.en);
    assert!(note.de.ends_with("Parametrische Geometrie geom-valve-50: zwei Beschriftungen, zum Beispiel zwei Anschlüsse, haben dieselbe ID."), "{}", note.de);
}

/// 🚨️ The note names the first objects and counts the rest; a refusal the plain pass does not share is told for the whole scene with its rule.
#[test]
fn a_refusal_note_is_bounded_and_never_empty() {
    let mut document = model::conforming_radiator_dataset();
    let row = document.catalog.products[0].clone();
    document.catalog.products = vec![row; refusal::MOST_NAMED + 2];
    let note = refusal_note(&live_of(&document));
    assert!(note.en.ends_with("; and 2 more objects.") && note.de.ends_with("; und 2 weitere Objekte."), "{note:?}");
    assert_eq!(note.en.matches("another object has the same id").count(), refusal::MOST_NAMED);
    let refused = [scene::Violation { path: "$.entities[0].contentHash".into(), rule: "matches-content".into() }];
    let note = refusal_note(&refusal::noted(scene_of(&model::conforming_valve_dataset()), &refused));
    assert!(note.en.ends_with("the scene as a whole: our drawing rule `matches-content` is not met.") && note.de.ends_with("die Darstellung als Ganzes: unsere Zeichenregel `matches-content` ist nicht erfüllt."), "{note:?}");
}
