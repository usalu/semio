use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_norm_iso16757_inferences::*;
use semio_s_plugin_norm_compliance::{CheckStatus, QuantityKind};
use semio_s_artifact_norm_iso16757_model::part_2::{BoundingBox, SpaceKind};
use semio_s_artifact_norm_iso16757_model::CatalogueValue;
use semio_s_plugin_norm_compliance::LocalizedText;
use std::collections::HashSet;
use std::path::PathBuf;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

#[test]
fn ifc_projection_identifies_invalid_manufacturer_inputs() {
    let mut document = Iso16757Snapshot::default();
    let valid_id = document.catalogue.manufacturer.id.clone();
    document.catalogue.manufacturer.id.clear();
    let projection = |document: &Iso16757Snapshot| {
        evaluate(document).checks.into_iter().find(|row| row.id == "iso16757.ifc4.catalogueProjection").unwrap()
    };
    let missing_id = projection(&document);
    assert_eq!(missing_id.status, CheckStatus::UnverifiedBasis);
    assert_eq!(missing_id.subject.path, "catalogue.manufacturer.id");
    document.catalogue.manufacturer.id = valid_id;
    document.catalogue.manufacturer.names.preferred.text = "ü".repeat(256);
    let long_name = projection(&document);
    assert_eq!(long_name.status, CheckStatus::UnverifiedBasis);
    assert_eq!(long_name.subject.path, "catalogue.manufacturer.names.preferred.text");
}

#[semio_framework_async_macros::async_test]
async fn evaluate_exercises_all_parts_with_numeric_checks() {
    let report = evaluate(&Iso16757Snapshot::default());
    assert!(!report.checks.is_empty());
    assert_eq!(report.failing().count(), 0);
    assert!(!report.complies(), "the ISO catalogue view still requires verification");
    let projection = report.checks.iter().find(|c| c.id == "iso16757.ifc4.catalogueProjection").unwrap();
    assert_eq!(projection.status, CheckStatus::Info);
    let view = report.checks.iter().find(|c| c.id == "iso16757.5.6.1.ifcView").unwrap();
    assert_eq!(view.status, CheckStatus::UnverifiedBasis);
    let clauses: HashSet<String> = report.checks.iter().map(|c| format!("{} {}", c.clause.part, c.clause.section)).collect();
    assert!(clauses.iter().any(|c| c.starts_with("1 ")));
    assert!(clauses.iter().any(|c| c.starts_with("2 ")));
    assert!(clauses.iter().any(|c| c.starts_with("4 ")));
    assert!(clauses.iter().any(|c| c.starts_with("5 ")));
    let part_number_check = report.checks.iter().find(|c| c.id == "iso16757.5.6.10.partNumber").expect("part number check");
    assert_eq!(part_number_check.status, CheckStatus::Info);
    assert!((part_number_check.computed.value - 550.0).abs() < 1e-6);
    let volume = report.checks.iter().find(|c| c.id.contains("2.7.1.volume")).expect("volume check");
    assert_eq!(volume.status, CheckStatus::Info);
    assert_eq!(volume.computed.kind, QuantityKind::Volume);
    assert!((volume.computed.value - 0.003).abs() < 1e-9);
}

#[test]
fn only_requirements_read_in_their_clause_pass() {
    let report = evaluate(&Iso16757Snapshot::default());
    let mut passed: Vec<_> = report.checks.iter().filter(|c| c.status == CheckStatus::Pass).map(|c| c.id.as_str()).collect();
    passed.sort_unstable();
    assert_eq!(passed, ["iso16757.4.4.5.propertyKind.0", "iso16757.4.4.5.propertyKind.1", "iso16757.4.4.5.runtimeValue.variant.product-cv.variant-50.0", "iso16757.4.4.5.runtimeValue.variant.product-cv.variant-50.1", "iso16757.5.5.portPlacement.geom-valve-50.port-in"], "only rows with a requirement read in its clause pass");
    assert!(report.checks.iter().all(|c| c.status != CheckStatus::Info || (c.utilization == 0.0 && c.limit.value == 0.0)), "information compares with nothing");
}

#[test]
fn overall_space_contains_the_product_and_valid_child_envelopes() {
    use semio_s_artifact_norm_iso16757_model::part_2::SpaceEnvelope;

    let mut doc = Iso16757Snapshot::default();
    let id = "geom-valve-50";
    let outcome = |doc: &Iso16757Snapshot| {
        evaluate(doc).checks.into_iter().find(|c| c.id == "iso16757.2.5.3.1.overall.geom-valve-50").unwrap().status
    };
    let object = doc.geometry.objects.get_mut(id).expect("default valve geometry");
    object.spaces.push(SpaceEnvelope {
        id: "overall".into(),
        kind: SpaceKind::Overall,
        bounds: BoundingBox { min: [-1.0; 3], max: [1.0; 3] },
    });
    assert_eq!(outcome(&doc), CheckStatus::Pass, "the entered width and the bound 150 mm both fit");

    let object = doc.geometry.objects.get_mut(id).unwrap();
    object.spaces.push(SpaceEnvelope {
        id: "remote-access".into(),
        kind: SpaceKind::Access,
        bounds: BoundingBox { min: [1.0; 3], max: [2.0; 3] },
    });
    assert_eq!(outcome(&doc), CheckStatus::Fail);

    let object = doc.geometry.objects.get_mut(id).unwrap();
    object.spaces.last_mut().unwrap().bounds = BoundingBox { min: [0.2, 0.2, 0.0], max: [0.1, 0.1, 0.3] };
    assert!(evaluate(&doc).failing().any(|c| c.id.ends_with(".remote-access") && c.id.contains(".spaceVolume.")));
    assert_eq!(outcome(&doc), CheckStatus::Fail);
}

#[test]
fn the_installation_clearance_shows_the_gap_without_a_verdict() {
    let outcome = |shift: f64| {
        let mut doc = Iso16757Snapshot::default();
        let object = doc.geometry.objects.get_mut("geom-valve-50").expect("default valve geometry");
        let space = object.spaces.iter_mut().find(|space| space.kind == SpaceKind::Installation).expect("installation space");
        space.bounds = BoundingBox { min: [shift - 0.05, -0.05, -0.05], max: [shift + 0.20, 0.25, 0.15] };
        evaluate(&doc).checks.into_iter().find(|check| check.id == "iso16757.2.5.3.5.clearance.geom-valve-50").expect("clearance check")
    };
    let centred = outcome(0.0);
    assert_eq!((centred.status, centred.utilization, centred.limit.value), (CheckStatus::Info, 0.0, 0.0));
    assert!((centred.computed.value - 0.05).abs() < 1e-9);
    let beside = outcome(1.0);
    assert_eq!(beside.status, CheckStatus::Info, "ISO 16757-2 §5.3.5 gives no value to compare with");
    assert!((beside.computed.value + 0.95).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn broken_catalogue_fails_with_applicable_remedies() {
    let report = evaluate(&Iso16757Snapshot::broken_fixture());
    assert!(!report.complies());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 5, "expected many failures, got {}", fails.len());
    for check in &fails {
        assert!(!check.remedies.is_empty(), "fail {} missing remedies", check.id);
        assert!(!check.title.en.is_empty() && !check.title.de.is_empty());
        assert!(!check.explanation.en.is_empty() && !check.explanation.de.is_empty());
    }
    assert!(fails.iter().any(|c| c.remedies.iter().any(|r| r.applicable)), "at least one applicable remedy");
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_writing_required_improves_or_passes() {
    let mut doc = Iso16757Snapshot::broken_fixture();
    let before = evaluate(&doc);
    let name_fail = before.failing().find(|c| c.id.contains("1.5.1.name") && c.id.contains(".de")).expect("missing de name fail");
    let remedy = name_fail.remedies.iter().find(|r| r.applicable).expect("applicable name remedy");
    assert!(remedy.options.iter().any(|o| o == "de"));
    let entity = name_fail.subject.entity_id.clone();
    if let Some(product) = doc.catalogue.products.iter_mut().find(|p| p.id == entity) {
        product.names.alternatives.push(LocalizedText { locale: "de".into(), text: "Repariert".into() });
    } else if entity == "catalogue" {
        doc.catalogue.metadata.names.alternatives.push(LocalizedText { locale: "de".into(), text: "Repariert".into() });
    }
    let after = evaluate(&doc);
    let still = after.checks.iter().any(|c| c.id == name_fail.id && c.status == CheckStatus::Fail);
    assert!(!still, "applying multilingual remedy should clear {}", name_fail.id);
}

#[semio_framework_async_macros::async_test]
async fn part_number_script_uses_document_limits_and_inputs() {
    let mut doc = Iso16757Snapshot::default();
    doc.part_number_inputs.cold_insert("dn".into(), CatalogueValue::Decimal { value: 40.0 });
    let report = evaluate(&doc);
    let pn = report.checks.iter().find(|c| c.id == "iso16757.5.6.10.partNumber").expect("pn");
    assert_eq!(pn.status, CheckStatus::Info);
    assert!((pn.computed.value - 450.0).abs() < 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn emitted_subject_and_remedy_paths_parse_and_resolve() {
    for doc in [Iso16757Snapshot::default(), Iso16757Snapshot::broken_fixture()] {
        let tree = semio_framework_value::ToValue::to_value(&doc);
        let report = evaluate(&doc);
        assert!(!report.checks.is_empty());
        for check in &report.checks {
            let mut paths = vec![check.subject.path.as_str()];
            for remedy in &check.remedies {
                paths.push(remedy.target.path.as_str());
            }
            for path in paths {
                if path.is_empty() {
                    continue;
                }
                semio_s_plugin_norm_app_surface::parse_path(path).unwrap_or_else(|error| panic!("path parse failed for {path:?} on check {}: {error}", check.id));
                semio_s_plugin_norm_app_surface::get_value_at_path(&tree, path).unwrap_or_else(|error| panic!("path resolve failed for {path:?} on check {}: {error}", check.id));
            }
        }
    }
}

fn family_any_dir() -> PathBuf {
    fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any")
}

fn family_oracle_script() -> PathBuf {
    family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py")
}

fn family_snapshot_schema() -> PathBuf {
    family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")
}

#[semio_framework_async_macros::async_test]
async fn python_compliance_oracle_matches_default_and_broken_within_half_percent() {
    let script = family_oracle_script();
    assert!(script.exists(), "missing {}", script.display());
    for (label, doc) in [("default", Iso16757Snapshot::default()), ("broken", Iso16757Snapshot::broken_fixture())] {
        let report = evaluate(&doc);
        let payload = serde_json::json!({
            "report": serde_json::to_value(&report).expect("report"),
            "snapshot": serde_json::to_value(&doc).expect("snap"),
        });
        let status = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg("-c")
            .arg(
                "import json,sys; from importlib.machinery import SourceFileLoader; mod=SourceFileLoader('iso16757_compliance', sys.argv[1]).load_module(); payload=json.load(sys.stdin); mod.assert_report_matches_fixture(payload['report'], payload['snapshot']); print('ok')",
            )
            .arg(script.to_string_lossy().as_ref())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                use std::io::Write;
                child.stdin.as_mut().unwrap().write_all(payload.to_string().as_bytes())?;
                child.wait_with_output()
            })
            .unwrap_or_else(|e| panic!("python oracle spawn failed: {e}"));
        assert!(
            status.status.success(),
            "{label} oracle failed\nstdout:{}\nstderr:{}",
            String::from_utf8_lossy(&status.stdout),
            String::from_utf8_lossy(&status.stderr)
        );
    }
}

/// 🏷️ Whether both texts of a row call its field by the label of the field.
fn names_its_field(row: &semio_s_plugin_norm_compliance::CheckResult) -> bool {
    let told = |text: &str, label: &str| text.to_lowercase().contains(&label.to_lowercase());
    told(&row.explanation.en, &row.subject.label.en) && told(&row.explanation.de, &row.subject.label.de)
}

/// 🧫️ Compares the rows of every case of a committed table with the expected status and path; an open row names its field and offers a way on.
fn judge_case_table(name: &str) {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures").join(name);
    let read = |path: PathBuf| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON") };
    let table = read(folder.join("🔣️.json"));
    let reference = read(folder.join(table["document"].as_str().expect("document")));
    let cases = table["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    let mut wrong = Vec::new();
    for case in cases {
        let mut tree = reference.clone();
        for edit in case["edits"].as_array().expect("edits") {
            let at = edit["at"].as_str().expect("at");
            *tree.pointer_mut(at).unwrap_or_else(|| panic!("{} {at}", case["id"])) = edit["value"].clone();
        }
        let document: Iso16757Snapshot = serde_json::from_value(tree).unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
        let report = evaluate(&document);
        for expected in case["expect"].as_array().expect("expect") {
            let rows: Vec<_> = report.checks.iter().filter(|row| expected["check"] == row.id.as_str()).collect();
            let [row] = rows[..] else {
                wrong.push(format!("{}: {} rows of {}", case["id"], rows.len(), expected["check"]));
                continue;
            };
            let status = match row.status {
                CheckStatus::Pass => "pass",
                CheckStatus::Fail => "fail",
                CheckStatus::UnverifiedBasis => "unverifiedBasis",
                CheckStatus::Info => "info",
                _ => "other",
            };
            let named = expected["path"].as_str().is_none_or(|path| row.subject.path == path);
            let open = row.status != CheckStatus::UnverifiedBasis || (row.utilization == 0.0 && names_its_field(row) && !row.remedies.is_empty());
            if expected["status"] != status || !named || !open {
                wrong.push(format!("{}: {} is {status} on {}", case["id"], row.id, row.subject.path));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 🕳️ A missing entry never passes a check: the row stays open and names the field, a proven failure stays a failure and a meant 0 stays a pass. The table is shared with the Python oracle.
#[test]
fn a_missing_entry_never_passes_a_check() {
    judge_case_table("🕳️forgotten-entries");
}

/// 🛡️ Ordinary input that once passed or read as fitting on the unsafe side: hidden dimensions, bound dimensions, units, allowed texts and ignored rows. The table is shared with the Python oracle.
#[test]
fn no_check_errs_on_the_unsafe_side() {
    judge_case_table("🛡️unsafe-side");
}

/// 🔗️ Where an entered dimension and its bound property differ, volume and clearance keep the entered one and name both values; without a difference no row mentions them.
#[test]
fn a_bound_dimension_that_differs_is_named_with_both_values() {
    let text = |doc: &Iso16757Snapshot, id: &str| evaluate(doc).checks.into_iter().find(|row| row.id == id).map(|row| (row.computed.value, row.explanation)).unwrap_or_else(|| panic!("{id}"));
    let mut doc = Iso16757Snapshot::default();
    for (width, bound, differs) in [(0.05, 50.0, false), (0.15, 50.0, true), (0.15, 150.0, false)] {
        let object = doc.geometry.objects.get_mut("geom-valve-50").expect("geometry");
        let Some(semio_s_artifact_norm_iso16757_model::part_2::GeometryNode::Primitive { parameters, .. }) = &mut object.shape else { panic!("a box") };
        parameters.cold_insert("width".into(), width);
        object.parameter_bindings.cold_insert("width".into(), "prop-dn".into());
        doc.catalogue.products[0].variants[0].property_values[0].value = CatalogueValue::Decimal { value: bound };
        let volume = text(&doc, "iso16757.2.7.1.volume.geom-valve-50");
        assert!((volume.0 - width * 0.02).abs() < 1e-12, "the volume uses the entered width");
        for (_, words) in [volume, text(&doc, "iso16757.2.5.3.5.clearance.geom-valve-50"), text(&doc, "iso16757.2.6.2.substitute.geom-valve-50")] {
            assert_eq!(words.en.contains("is entered as 0.15 m") && words.en.contains("gives 0.05 m"), differs, "{}", words.en);
            assert_eq!(words.de.contains("ist mit 0,15 m eingegeben") && words.de.contains("ergibt aber 0,05 m"), differs, "{}", words.de);
        }
    }
}

/// 📚️ Every relationship of a large dictionary has its row, also those the review no longer decides.
#[test]
fn a_large_dictionary_hides_no_relationship() {
    use semio_s_artifact_norm_iso16757_model::part_4::{Relationship, RelationshipKind};
    let mut doc = Iso16757Snapshot::default();
    let subject = doc.dictionary.subjects[0].clone();
    doc.dictionary.subjects = (0..300).map(|index| { let mut entry = subject.clone(); entry.id = format!("subject-{index}"); entry }).collect();
    doc.dictionary.relationships = (0..400).map(|index| Relationship { id: format!("rel-{index}"), kind: if index % 2 == 0 { RelationshipKind::HasPart } else { RelationshipKind::HasBlock }, source_id: "subject-0".into(), target_id: "subject-1".into(), cardinality: semio_s_artifact_norm_iso16757_model::Cardinality::optional() }).collect();
    let report = evaluate(&doc);
    let rows = |start: &str| report.checks.iter().filter(|row| row.id.starts_with(start)).count();
    assert_eq!((rows("iso16757.4.4.2.partLink."), rows("iso16757.4.4.3.blockLink."), rows("iso16757.4.4.1.inherited.")), (200, 200, 300));
}

/// 🗣️ A row that names the cause of an error does so in the language of its text, without debug output. The table is shared with the rustc witness.
#[test]
fn an_error_is_named_in_both_languages() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🗣️error-words");
    let read = |path: PathBuf| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON") };
    let table = read(folder.join("🔣️.json"));
    let reference = read(folder.join(table["document"].as_str().expect("document")));
    let cases = table["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let mut tree = reference.clone();
        for edit in case["edits"].as_array().expect("edits") {
            let at = edit["at"].as_str().expect("at");
            *tree.pointer_mut(at).unwrap_or_else(|| panic!("{} {at}", case["id"])) = edit["value"].clone();
        }
        let document: Iso16757Snapshot = serde_json::from_value(tree).unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
        let report = evaluate(&document);
        for expected in case["expect"].as_array().expect("expect") {
            let rows: Vec<_> = report.checks.iter().filter(|row| expected["check"] == row.id.as_str()).collect();
            let [row] = rows[..] else { panic!("{}: {} rows of {}", case["id"], rows.len(), expected["check"]) };
            let (en, de) = (expected["en"].as_str().expect("en"), expected["de"].as_str().expect("de"));
            assert!(row.explanation.en.contains(en) && row.explanation.de.contains(de), "{}: {:?}", case["id"], row.explanation);
            assert!(!row.explanation.de.contains(en), "{}: {:?}", case["id"], row.explanation);
        }
    }
}

/// 🔤️ A script is refused for a whole word that names a file, network or import call, not for a name that contains one; what passes the words and is no calculation does not run either. The table is shared with the rustc witness.
#[test]
fn a_script_is_judged_by_whole_words() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🔤️script-names");
    let read = |path: PathBuf| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON") };
    let table = read(folder.join("🔣️.json"));
    let reference = read(folder.join(table["document"].as_str().expect("document")));
    let judged = |source: &str, input: &str| {
        let mut tree = reference.clone();
        tree["partNumberRule"]["source"] = source.into();
        tree["partNumberInputs"] = serde_json::json!({ input: { "kind": "decimal", "value": 50.0 } });
        let report = evaluate(&serde_json::from_value(tree).expect("document"));
        let row = |id: &str| report.checks.iter().find(|row| row.id == id).map(|row| (row.status, row.explanation.en.clone())).unwrap_or_else(|| panic!("{source}: {id}"));
        (row("iso16757.5.6.10.partNumber"), row("iso16757.5.8.scriptSafety"))
    };
    let list = |name: &str| table[name].as_array().expect("list").iter().map(|entry| entry.as_str().expect("text").to_owned()).collect::<Vec<_>>();
    for name in list("allowed") {
        let ((_, number), (safety, _)) = judged(&format!("{name} * 10 + 50"), &name);
        assert!(number.contains("'550'") && safety == CheckStatus::Info, "{name}: {number} {safety:?}");
    }
    for source in list("refused") {
        let ((status, number), (safety, _)) = judged(&source, "dn");
        assert!(status == CheckStatus::Fail && number.contains("a file, network or import call") && safety == CheckStatus::Fail, "{source}: {number} {safety:?}");
    }
    for source in list("notRun") {
        let ((status, number), _) = judged(&source, "dn");
        assert!(status == CheckStatus::Fail && number.contains("is neither a number, an input nor a calculation"), "{source}: {number}");
    }
}

/// 🩹️ A part number that cannot be calculated offers the one limit that was reached, and writing it ends that error; every other error points to the rule or the inputs. The table is shared with the rustc witness.
#[test]
fn a_part_number_error_offers_only_what_helps() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🩹️part-number-remedies");
    let read = |path: PathBuf| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON") };
    let table = read(folder.join("🔣️.json"));
    let reference = read(folder.join(table["document"].as_str().expect("document")));
    let judged = |tree: &serde_json::Value| evaluate(&serde_json::from_value(tree.clone()).expect("document")).checks.into_iter().find(|row| table["check"] == row.id.as_str()).expect("part number");
    for case in table["cases"].as_array().expect("cases") {
        let mut tree = reference.clone();
        for edit in case["edits"].as_array().expect("edits") {
            let at = edit["at"].as_str().expect("at");
            *tree.pointer_mut(at).unwrap_or_else(|| panic!("{} {at}", case["id"])) = edit["value"].clone();
        }
        let row = judged(&tree);
        assert_eq!(row.status, CheckStatus::Fail, "{}", case["id"]);
        let expected = case["remedies"].as_array().expect("remedies");
        assert_eq!(row.remedies.len(), expected.len(), "{}: {:?}", case["id"], row.remedies);
        for (remedy, wanted) in row.remedies.iter().zip(expected) {
            assert!(wanted["path"] == remedy.target.path.as_str() && wanted["applicable"] == remedy.applicable, "{}: {remedy:?}", case["id"]);
            assert_ne!(remedy.action.en, remedy.action.de, "{}", case["id"]);
            if remedy.applicable {
                assert_eq!(wanted["required"].as_f64(), Some(remedy.required.value), "{}", case["id"]);
                *tree.pointer_mut(&format!("/{}", remedy.target.path.replace('.', "/"))).expect("limit") = wanted["required"].clone();
                assert_ne!(judged(&tree).status, CheckStatus::Fail, "{} with the offered limit", case["id"]);
            }
        }
    }
}

/// 🔟️ A script result that is not a whole number is never rounded into a part number: the row stays open, names the result and the script in both languages and offers advice only. The table is shared with the rustc witness and the Python oracle.
#[test]
fn a_part_number_is_never_rounded() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🔟️whole-part-numbers");
    let read = |path: PathBuf| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON") };
    let table = read(folder.join("🔣️.json"));
    let reference = read(folder.join(table["document"].as_str().expect("document")));
    let cases = table["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let mut tree = reference.clone();
        tree["partNumberRule"]["source"] = case["source"].clone();
        tree["partNumberInputs"]["dn"]["value"] = case["dn"].clone();
        let report = evaluate(&serde_json::from_value(tree).expect("document"));
        let rows: Vec<_> = report.checks.iter().filter(|row| table["check"] == row.id.as_str()).collect();
        let [row] = rows[..] else { panic!("{}: {} rows", case["id"], rows.len()) };
        if let Some(number) = case["partNumber"].as_str() {
            assert_eq!(row.status, CheckStatus::Info, "{}: {:?}", case["id"], row.explanation);
            assert!(row.explanation.en.contains(&format!("'{number}'")) && row.explanation.de.contains(&format!("'{number}'")), "{}: {:?}", case["id"], row.explanation);
        } else {
            let (en, de) = (case["notWhole"]["en"].as_str().expect("en"), case["notWhole"]["de"].as_str().expect("de"));
            assert_eq!(row.status, CheckStatus::UnverifiedBasis, "{}: {:?}", case["id"], row.explanation);
            assert!(row.explanation.en.contains(&format!("gives {en},")) && row.explanation.de.contains(&format!("ergibt {de},")), "{}: {:?}", case["id"], row.explanation);
            assert!(table["openPath"] == row.subject.path.as_str() && !row.remedies.is_empty() && row.remedies.iter().all(|remedy| !remedy.applicable), "{}: {:?}", case["id"], row.remedies);
        }
    }
}

/// 🔢️ A decimal value is compared as entered: neither its whole part nor a longer number counts as the value. The table is shared with the rustc witness.
#[test]
fn a_decimal_value_is_never_cut_to_a_whole_number() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🔢️decimal-tokens");
    let read = |path: PathBuf| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("JSON") };
    let table = read(folder.join("🔣️.json"));
    let reference = read(folder.join(table["document"].as_str().expect("document")));
    for case in table["cases"].as_array().expect("cases") {
        let mut tree = reference.clone();
        for edit in case["edits"].as_array().expect("edits") {
            let at = edit["at"].as_str().expect("at");
            *tree.pointer_mut(at).unwrap_or_else(|| panic!("{} {at}", case["id"])) = edit["value"].clone();
        }
        let report = evaluate(&serde_json::from_value(tree).expect("document"));
        for expected in case["expect"].as_array().expect("expect") {
            let row = report.checks.iter().find(|row| expected["check"] == row.id.as_str()).unwrap_or_else(|| panic!("{}: {}", case["id"], expected["check"]));
            assert_eq!(expected["known"].as_bool(), Some(row.computed.value > 0.0), "{}: {} {}", case["id"], row.id, row.computed.value);
        }
    }
}

#[path = "../📣️german-reports/🦀️.rs"]
mod german_reports;

#[path = "../🙈️internal-names/🦀️.rs"]
mod internal_names;

mod model_range {
    use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
    include!("../../../../🧪️tests/🧫️fixtures/🚧️model-range/🦀️.rs");
}

/// 🚧️ Every count, size and duration ends within the time budget at 0, 1, 1e9 and its largest value, with finite rows; beyond the range of the model the row stays open and names the field. The table is shared with the drawing test.
#[test]
fn entries_beyond_the_model_end_as_open_rows_in_time() {
    let german = german_reports::GermanRule::read();
    let (budget, cases) = model_range::range_cases();
    let mut wrong = Vec::new();
    for case in cases {
        assert!(case.undrawn.iter().all(|id| case.document.geometry.objects.contains_key(id)), "{}", case.id);
        let started = std::time::Instant::now();
        let report = evaluate(&case.document);
        if started.elapsed() > budget {
            wrong.push(format!("{}: took {:?}", case.id, started.elapsed()));
        }
        wrong.extend(german.faults(&serde_json::to_value(&case.document).expect("document"), &report).into_iter().map(|fault| format!("{}: {fault}", case.id)));
        wrong.extend(report.checks.iter().filter(|row| ![row.computed.value, row.limit.value, row.utilization].iter().all(|value| value.is_finite())).map(|row| format!("{}: {} is not finite", case.id, row.id)));
        for expected in &case.expect {
            let status = if expected["status"] == "info" { CheckStatus::Info } else { CheckStatus::UnverifiedBasis };
            let rows: Vec<_> = report.checks.iter().filter(|row| expected["check"] == row.id.as_str()).collect();
            let holds = matches!(rows[..], [row] if row.status == status && expected["path"] == row.subject.path.as_str()
                && (status == CheckStatus::Info || (row.explanation.en.contains("outside the range of our model") && row.explanation.de.contains("außerhalb des Bereichs unseres Modells") && names_its_field(row))));
            if !holds {
                wrong.push(format!("{}: {expected} but {:?}", case.id, rows.iter().map(|row| (row.status, &row.subject.path, &row.explanation.en)).collect::<Vec<_>>()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 📏️ Eleven of the 25 numbers are bounded: ten by their integer type, which every reader enforces, and the factor to SI, which the unit checks enforce.
#[test]
fn every_bounded_number_of_the_schema_is_enforced() {
    fn visit(node: &serde_json::Value, path: &str, numbers: &mut usize, bounded: &mut Vec<String>) {
        match node {
            serde_json::Value::Object(entries) => {
                let kinds = entries.get("type").map(|kind| kind.as_array().cloned().unwrap_or_else(|| vec![kind.clone()])).unwrap_or_default();
                if kinds.iter().any(|kind| kind == "number" || kind == "integer") {
                    *numbers += 1;
                    if ["minimum", "exclusiveMinimum", "maximum", "exclusiveMaximum"].iter().any(|key| entries.contains_key(*key)) {
                        bounded.push(path.trim_start_matches("/$defs/").replace("/properties/", "."));
                    }
                }
                entries.iter().for_each(|(key, value)| visit(value, &format!("{path}/{key}"), numbers, bounded));
            }
            serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, value)| visit(value, &format!("{path}/{index}"), numbers, bounded)),
            _ => {}
        }
    }
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_snapshot_schema()).expect("schema")).expect("schema JSON");
    let (mut numbers, mut bounded) = (0, Vec::new());
    visit(&schema, "", &mut numbers, &mut bounded);
    bounded.sort();
    let expected = [
        "Cardinality.max", "Cardinality.min", "CatalogueUnit.siFactor", "CompositionRelationship.quantity", "DimensionSignature.length", "DimensionSignature.mass", "DimensionSignature.temperature", "DimensionSignature.time",
        "ScriptLimits.maxRecursion", "ScriptLimits.maxSteps", "ScriptLimits.timeoutMs",
    ];
    assert_eq!((numbers, bounded.iter().map(String::as_str).collect::<Vec<_>>()), (25, expected.to_vec()));
}

#[test]
fn a_factor_to_si_outside_its_bound_fails_under_its_field_name() {
    let mut doc = Iso16757Snapshot::default();
    let unit = doc.catalogue.property_definitions[0].unit.clone().expect("unit");
    let dictionary = doc.dictionary.properties.iter().position(|property| property.unit.is_some()).expect("dictionary unit");
    for si_factor in [0.0, -0.001, f64::NAN, f64::INFINITY] {
        let wrong = semio_s_artifact_norm_iso16757_model::CatalogueUnit { si_factor, ..unit.clone() };
        doc.catalogue.property_definitions[0].unit = Some(wrong.clone());
        doc.dictionary.properties[dictionary].unit = Some(wrong);
        let report = evaluate(&doc);
        for id in [format!("iso16757.1.6.unit.{}", doc.catalogue.property_definitions[0].id), format!("iso16757.4.5.1.property.{}", doc.dictionary.properties[dictionary].id)] {
            let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id}"));
            assert_eq!(check.status, CheckStatus::Fail, "{id} {si_factor}");
            assert!(check.subject.path.ends_with(".unit.siFactor"), "{}", check.subject.path);
            assert!(check.remedies.iter().all(|remedy| remedy.target.path == check.subject.path && !remedy.applicable), "{id}");
        }
    }
}

/// 📏️ Every place that holds a catalogue value, a list among them, names its own factor to SI, and the path leads to it.
#[test]
fn a_wrong_factor_to_si_is_found_at_every_catalogue_value() {
    use semio_s_artifact_norm_iso16757_model::part_1::ParameterDomain;
    let mut doc = Iso16757Snapshot::default();
    let unit = semio_s_artifact_norm_iso16757_model::CatalogueUnit { si_factor: 0.0, ..doc.catalogue.property_definitions[0].unit.clone().expect("unit") };
    let quantity = CatalogueValue::Quantity { value: 50.0, unit: unit.clone() };
    let range = CatalogueValue::Range { min: 1.0, max: 2.0, unit: Some(unit) };
    let mut property = doc.catalogue.products[0].variants[0].property_values[0].clone();
    property.value = CatalogueValue::List { items: vec![CatalogueValue::Boolean { value: true }, quantity.clone()] };
    let (series, product) = (doc.catalogue.product_series[0].id.clone(), doc.catalogue.products[0].id.clone());
    let variant = doc.catalogue.products[0].variants[0].id.clone();
    doc.catalogue.product_series[0].shared_property_values = [("width".to_owned(), quantity.clone())].into();
    doc.catalogue.products[0].parameter_domains = vec![ParameterDomain { parameter_id: "width".into(), allowed_values: vec![quantity.clone()], default_value: Some(range.clone()) }];
    doc.catalogue.products[0].static_properties = vec![property.clone()];
    doc.catalogue.products[0].variants[0].parameter_values = [("width".to_owned(), quantity.clone())].into();
    doc.catalogue.products[0].variants[0].property_values = vec![property];
    doc.selection.constraints[0].value = range;
    doc.part_number_inputs = [("width".to_owned(), quantity)].into();
    let report = evaluate(&doc);
    let found: Vec<&str> = report.checks.iter().filter(|check| check.id.starts_with("iso16757.1.6.valueUnit.")).map(|check| check.subject.path.as_str()).collect();
    let expected = [
        format!("catalogue.productSeries[id={series}].sharedPropertyValues.width"),
        format!("catalogue.products[id={product}].parameterDomains[0].allowedValues[0]"),
        format!("catalogue.products[id={product}].parameterDomains[0].defaultValue"),
        format!("catalogue.products[id={product}].staticProperties[0].value.items[1]"),
        format!("catalogue.products[id={product}].variants[id={variant}].parameterValues.width"),
        format!("catalogue.products[id={product}].variants[id={variant}].propertyValues[0].value.items[1]"),
        "selection.constraints[0].value".to_owned(),
        "partNumberInputs.width".to_owned(),
    ]
    .map(|path| format!("{path}.unit.siFactor"));
    assert_eq!(found, expected);
    let tree = semio_framework_value::ToValue::to_value(&doc);
    for path in found {
        semio_s_plugin_norm_app_surface::get_value_at_path(&tree, path).unwrap_or_else(|error| panic!("{path}: {error}"));
    }
}

#[test]
fn the_largest_unit_exponents_are_assessed() {
    let mut doc = Iso16757Snapshot::default();
    let extreme = semio_s_artifact_norm_iso16757_model::DimensionSignature { length: i8::MIN, mass: i8::MAX, time: i8::MIN, temperature: i8::MAX };
    doc.catalogue.property_definitions[0].unit.as_mut().expect("unit").dimension = extreme;
    let id = format!("iso16757.1.6.unit.{}", doc.catalogue.property_definitions[0].id);
    let check = evaluate(&doc).checks.into_iter().find(|check| check.id == id).expect("unit check");
    assert!((check.computed.value - 510.001).abs() < 1e-9, "{}", check.computed.value);
}

#[semio_framework_async_macros::async_test]
async fn snapshot_validates_against_committed_json_schema() {
    let schema_path = family_snapshot_schema();
    assert!(schema_path.exists(), "missing {}", schema_path.display());
    let schema_text = std::fs::read_to_string(&schema_path).expect("read schema");
    assert!(
        schema_text.contains("\"additionalProperties\": false") || schema_text.contains("\"additionalProperties\":false"),
        "snapshot schema must be strict (additionalProperties: false)"
    );
    assert!(!schema_text.contains("\"catalogue\": {\n      \"type\": \"object\"\n    }"), "catalogue must not be a bare object stub");
    for doc in [Iso16757Snapshot::default(), Iso16757Snapshot::broken_fixture()] {
        let snap = serde_json::Value::from(semio_framework_value::ToValue::to_value(&doc));
        let tmp = std::env::temp_dir().join(format!("iso16757-snap-{}.json", std::process::id()));
        std::fs::write(&tmp, serde_json::to_string_pretty(&snap).unwrap()).unwrap();
        let status = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg("-c")
            .arg("import json,sys,jsonschema; s=json.load(open(sys.argv[1])); i=json.load(open(sys.argv[2])); jsonschema.validate(instance=i, schema=s); print('ok')")
            .arg(&schema_path)
            .arg(&tmp)
            .output()
            .expect("python jsonschema");
        let _ = std::fs::remove_file(&tmp);
        assert!(
            status.status.success(),
            "jsonschema: {}\n{}",
            String::from_utf8_lossy(&status.stdout),
            String::from_utf8_lossy(&status.stderr)
        );
    }
    let mut bad = serde_json::to_value(&Iso16757Snapshot::default()).expect("snap");
    bad["catalogue"] = serde_json::Value::String("not-a-catalogue-object".into());
    let tmp = std::env::temp_dir().join(format!("iso16757-snap-bad-{}.json", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(&bad).unwrap()).unwrap();
    let status = semio_s_plugin_norm_compliance::python_oracle::command()
        .arg("-c")
        .arg(r#"import json,sys,jsonschema
s=json.load(open(sys.argv[1])); i=json.load(open(sys.argv[2]))
try:
    jsonschema.validate(instance=i, schema=s)
except jsonschema.ValidationError:
    raise SystemExit(2)
raise SystemExit(0)
"#)
        .arg(&schema_path)
        .arg(&tmp)
        .output()
        .expect("python jsonschema malformed");
    let _ = std::fs::remove_file(&tmp);
    assert_eq!(status.status.code(), Some(2), "malformed snapshot must fail strict schema validation");
}

#[semio_framework_async_macros::async_test]
async fn typescript_facets_have_no_stub_unknown_collections() {
    let schema_dir = family_any_dir().join("🧬️schema");
    let paths = [
        schema_dir.join("📸️snapshot/🟦️.ts"),
        schema_dir.join("🔺️diff/🟦️.ts"),
        schema_dir.join("🧬️mutations/🟦️.ts"),
    ];
    let forbidden = [
        "unknown[]",
        "Record<string, unknown>",
        "_placeholder",
        "catalogue: string",
        "dictionary: string",
        "geometry: string",
        "selection: string",
        "scriptLimits: string",
    ];
    let mut hits = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let defs = text
            .split("//#region 🚪️Parsers")
            .next()
            .unwrap_or(&text);
        for pat in forbidden {
            if defs.contains(pat) {
                hits.push(format!("{}: {pat}", path.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(hits.is_empty(), "facet stub/unknown patterns remain: {hits:?}");
}

#[test]
fn check_sources_contain_no_fingerprint_gaming_patterns() {
    let checks_dir = family_any_dir().join("🧬️schema/💡️inferences/⚖️checks");
    let forbidden = [
        "tag_fp",
        "id_score",
        ".bytes().map(|b| b as f64).sum",
        ".len().max(1)",
    ];
    let mut hits = Vec::new();
    for name in ["📈️part1", "📐️part2", "📚️part4", "🔄️part5"] {
        let mut pending = vec![checks_dir.join(name)];
        let mut text = String::new();
        while let Some(path) = pending.pop() {
            for entry in std::fs::read_dir(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())).map(|e| e.expect("entry").path()) {
                if entry.is_dir() {
                    pending.push(entry);
                } else if entry.extension().is_some_and(|ext| ext == "rs") {
                    text.push_str(&std::fs::read_to_string(&entry).unwrap_or_else(|e| panic!("read {}: {e}", entry.display())));
                    text.push('\n');
                }
            }
        }
        for pat in forbidden {
            if text.contains(pat) {
                hits.push(format!("{name}: {pat}"));
            }
        }
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if compact.contains(".id.len()+") && compact.contains(".version.len()") {
            hits.push(format!("{name}: id.len()+version.len() quantity echo"));
        }
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        for pair in lines.windows(2) {
            let Some(left) = pair[0].strip_prefix("q_dim(") else { continue };
            let Some(right) = pair[1].strip_prefix("q_dim(") else { continue };
            let normalize = |raw: &str| -> String {
                let mut s = raw.trim_end_matches([',', ')']).trim().to_string();
                if let Some(stripped) = s.strip_suffix(" as f64") {
                    s = stripped.trim().to_string();
                }
                if let Some(stripped) = s.strip_suffix(".max(1)") {
                    s = stripped.trim().to_string();
                }
                s
            };
            let left_n = normalize(left);
            let right_n = normalize(right);
            if left_n.ends_with(".len()") && left_n == right_n {
                hits.push(format!("{name}: same-string .len() as computed and limit ({left_n})"));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "perturbation gaming patterns must not fold string fingerprints into computed/limit (CORRECTION 14:37): {hits:?}"
    );
}

#[test]
fn cucumber_mutate_feature_covers_every_rust_kind() {
    let feature = family_any_dir().join("🧪️tests/📇️mutate-iso16757-1/🥒️.feature");
    let text = std::fs::read_to_string(&feature).expect("read feature");
    let rust_kinds: Vec<&str> = semio_s_artifact_norm_iso16757_mutations::KINDS.to_vec();
    let mut feature_kinds = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('|') && !t.contains(" id ") && !t.contains("---") {
            let cells: Vec<_> = t.split('|').map(|c| c.trim()).filter(|c| !c.is_empty()).collect();
            if cells.len() >= 3 && cells[0].contains('-') {
                feature_kinds.push(["-middle", "-every"].iter().find_map(|suffix| cells[0].strip_suffix(suffix)).unwrap_or(cells[0]).to_string());
            }
        }
    }
    feature_kinds.sort();
    feature_kinds.dedup();
    let mut expected: Vec<String> = rust_kinds.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(
        feature_kinds,
        expected,
        "🥒️.feature differential Examples must list every Rust KINDS entry (the feature documents {} kinds while the catalog has {})",
        feature_kinds.len(),
        rust_kinds.len()
    );
}

#[semio_framework_async_macros::async_test]
async fn python_mutate_kinds_mirror_rust_kinds_exactly() {
    let rust_kinds: Vec<&str> = semio_s_artifact_norm_iso16757_mutations::KINDS.to_vec();
    let py_path = family_any_dir().join("🧪️tests/📇️mutate-iso16757-1/🐍️.py");
    let py = std::fs::read_to_string(&py_path).expect("read py");
    let start = py.find("KINDS = [").expect("KINDS = [");
    let end = py[start..].find(']').expect("]") + start;
    let block = &py[start..=end];
    let mut py_kinds = Vec::new();
    for line in block.lines() {
        let t = line.trim().trim_matches(',').trim();
        if t.starts_with('"') {
            py_kinds.push(t.trim_matches('"').to_string());
        }
    }
    assert_eq!(
        py_kinds, rust_kinds.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "Python mutate KINDS must equal Rust mutations::KINDS"
    );
}

#[semio_framework_async_macros::async_test]
async fn applying_applicable_fail_remedies_reduces_failures() {
    let mut doc = Iso16757Snapshot::broken_fixture();
    let before = evaluate(&doc);
    let fails: Vec<_> = before.failing().cloned().collect();
    assert!(fails.len() >= 5);
    for check in &fails {
        assert!(check.remedies.iter().any(|r| r.applicable), "fail {} lacks applicable remedy", check.id);
    }

    let first_object = doc.geometry.objects.keys().next().cloned();
    if let Some(gid) = first_object {
        let mut tree = semio_framework_value::ToValue::to_value(&doc);
        for axis in 0..3usize {
            for (side, value) in [("min", -1.0), ("max", 1.0)] {
                let path = format!("geometry.objects.{gid}.spaces[id=installation].bounds.{side}[{axis}]");
                semio_s_plugin_norm_app_surface::set_value_at_path(&mut tree, &path, semio_framework_value::DslValue::float(value)).expect("installation bound");
            }
        }
        if let Ok(updated) = <Iso16757Snapshot as semio_framework_value::FromValue>::from_value(tree) {
            doc = updated;
        }
    }

    doc.exchange_process = semio_s_artifact_norm_iso16757_model::part_5::ExchangeProcess::DetermineProduct;
    doc.script_limits = semio_s_artifact_norm_iso16757_model::part_5::ScriptLimits { max_steps: 100_000, max_recursion: 64, timeout_ms: 1_000 };
    if let Some(rel) = doc.dictionary.relationships.iter_mut().find(|r| r.id == "rel-dangling") {
        if let Some(ok) = doc.dictionary.subjects.first().cloned() {
            rel.target_id = ok.id;
        }
    }
    if let Some(product) = doc.catalogue.products.get_mut(0) {
        if let Some(variant) = product.variants.get_mut(0) {
            if let Some(gid) = doc.geometry.objects.keys().next() {
                variant.geometry_id = Some(gid.clone());
            }
            variant.parameter_values.cold_insert("dn".into(), CatalogueValue::Decimal { value: 50.0 });
            if variant.property_values.is_empty() {
                if let Some(def) = doc.catalogue.property_definitions.iter().find(|d| d.id == "prop-dn") {
                    variant.property_values.push(semio_s_artifact_norm_iso16757_model::part_1::PropertyValue {
                        definition_id: def.id.clone(),
                        value: CatalogueValue::Decimal { value: 50.0 },
                        function_id: None,
                    });
                }
            }
        }
        if !product.names.alternatives.iter().any(|n| n.locale == "de") {
            product.names.alternatives.push(LocalizedText { locale: "de".into(), text: "Regelventil".into() });
        }
    }
    doc.catalogue.product_indexes.retain(|i| i.id != "index-cv50-dup");
    doc.catalogue.compositions.cold_clear();

    let after = evaluate(&doc);
    assert!(after.failing().count() < fails.len(), "expected fewer fails after applying remedies (before {}, after {})", fails.len(), after.failing().count());
    for check in after.failing() {
        assert!(check.remedies.iter().any(|r| r.applicable), "remaining fail {} lacks applicable remedy", check.id);
    }
}

fn walk_dsl_leaves(prefix: &str, value: &semio_framework_value::DslValue, visit: &mut dyn FnMut(&str, &semio_framework_value::DslValue)) {
    match value {
        semio_framework_value::DslValue::Object(map) => {
            for (k, v) in map.iter() {
                let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                match v {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => walk_dsl_leaves(&path, v, visit),
                    _ => visit(&path, v),
                }
            }
        }
        semio_framework_value::DslValue::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let id = match item {
                    semio_framework_value::DslValue::Object(map) => map.iter().find(|(k, _)| *k == "id").and_then(|(_, v)| match v {
                        semio_framework_value::DslValue::String(s) => Some(s.clone()),
                        _ => None,
                    }),
                    _ => None,
                };
                let seg = id.map(|id| format!("[id={id}]")).unwrap_or_else(|| format!("[{i}]"));
                let path = format!("{prefix}{seg}");
                match item {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => walk_dsl_leaves(&path, item, visit),
                    _ => visit(&path, item),
                }
            }
        }
        _ => visit(prefix, value),
    }
}

/// 📛️ Descriptive name/title labels used as report entity labels (CORRECTION 13:43 exempt).
/// Explicit exempt leaf names: `text`, `title`, `label`, `labelEn`, `labelDe`, `shortName`,
/// and `locale` on name/definition records (language tags of those labels).
fn is_descriptive_name_or_title_leaf(path: &str) -> bool {
    let leaf = path.rsplit(['.', '[']).next().unwrap_or(path);
    let leaf = leaf.trim_end_matches(|c: char| c == ']' || c.is_ascii_digit() || c == '=');
    if path.ends_with(".text") || path.ends_with(".title") || path.ends_with(".shortName") || path.ends_with(".label") {
        return true;
    }
    if path.ends_with(".locale") && (path.contains(".names.") || path.contains(".definition.")) {
        return true;
    }
    matches!(leaf, "text" | "title" | "label" | "labelEn" | "labelDe" | "shortName")
}

#[semio_framework_async_macros::async_test]
async fn field_meta_covers_every_editable_leaf_on_default_snapshot() {
    use semio_s_artifact_norm_iso16757_editor::field_meta::iso16757_field_meta;
    let snap = Iso16757Snapshot::default();
    let value = semio_framework_value::ToValue::to_value(&snap);
    let mut missing = Vec::new();
    walk_dsl_leaves("", &value, &mut |path, _| {
        if path.is_empty() {
            return;
        }
        match iso16757_field_meta(path) {
            None => missing.push(path.to_string()),
            Some(meta) => {
                assert!(!meta.label.en.is_empty(), "{path} empty en");
                assert!(!meta.label.de.is_empty(), "{path} empty de");
                if let Some(choices) = meta.choices() {
                    for c in choices {
                        assert!(!c.label_en.is_empty(), "{path} choice en");
                        assert!(!c.label_de.is_empty(), "{path} choice de");
                        assert!(
                            c.label_en != c.value || c.label_de != c.value,
                            "{path} choice labels must not be raw codes only ({})",
                            c.value
                        );
                    }
                }
            }
        }
    });
    assert!(missing.is_empty(), "missing field meta for: {missing:?}");
}

fn report_signature(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, String, i64, i64, i64)> {
    report
        .checks
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                format!("{:?}", c.status),
                (c.computed.value * 1e6).round() as i64,
                (c.limit.value * 1e6).round() as i64,
                (c.utilization * 1e6).round() as i64,
            )
        })
        .collect()
}

fn perturb_dsl_leaf(path: &str, value: &semio_framework_value::DslValue) -> Option<semio_framework_value::DslValue> {
    match value {
        semio_framework_value::DslValue::Number(n) => {
            let v = n.as_f64();
            Some(if n.is_integer() {
                let base = if v < 0.0 { (v as i64).saturating_sub(1) as u64 } else { (v as u64).saturating_add(1) };
                semio_framework_value::DslValue::uint(base.max(0))
            } else {
                let next = if v.abs() < 1e-12 { 1.0 } else { v * 1.35 + 0.01 };
                semio_framework_value::DslValue::float(next)
            })
        }
        semio_framework_value::DslValue::Bool(b) => Some(semio_framework_value::DslValue::Bool(!*b)),
        semio_framework_value::DslValue::String(s) => {
            use semio_s_artifact_norm_iso16757_editor::field_meta::iso16757_field_meta;
            if let Some(choices) = iso16757_field_meta(path).and_then(|m| m.choices()) {
                let alt = choices.iter().map(|c| c.value).find(|c| *c != s.as_str()).unwrap_or("x");
                return Some(semio_framework_value::DslValue::String(alt.to_string()));
            }
            let next = if path.ends_with(".source") {
                format!("{s}\n/*pert*/ 1/(0)")
            } else if s.is_empty() {
                "x".into()
            } else {
                format!("{s}__pert")
            };
            Some(semio_framework_value::DslValue::String(next))
        }
        _ => None,
    }
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_perturbation_changes_a_check() {
    let subjects = [
        ("default", Iso16757Snapshot::default()),
        ("broken", Iso16757Snapshot::broken_fixture()),
    ];
    let mut inert = Vec::new();
    for (label, base) in subjects {
        let base_report = evaluate(&base);
        let base_sig = report_signature(&base_report);
        let value0 = semio_framework_value::ToValue::to_value(&base);
        let mut leaves = Vec::new();
        walk_dsl_leaves("", &value0, &mut |path, leaf| {
            if path.is_empty() || is_descriptive_name_or_title_leaf(path) {
                return;
            }
            leaves.push((path.to_string(), leaf.clone()));
        });
        for (path, leaf) in leaves {
            let Some(next) = perturb_dsl_leaf(&path, &leaf) else { continue };
            let mut tree = semio_framework_value::ToValue::to_value(&base);
            if semio_s_plugin_norm_app_surface::set_value_at_path(&mut tree, &path, next).is_err() {
                inert.push(format!("{label}:{path} (set failed)"));
                continue;
            }
            let Ok(perturbed) = <Iso16757Snapshot as semio_framework_value::FromValue>::from_value(tree) else {
                continue;
            };
            let report = evaluate(&perturbed);
            let sig = report_signature(&report);
            if sig == base_sig {
                inert.push(format!("{label}:{path}"));
            }
        }
    }
    assert!(
        inert.is_empty(),
        "editable leaves that do not influence any check (must wire into prescribed checks, never hide):\n{}",
        inert.join("\n")
    );
}

