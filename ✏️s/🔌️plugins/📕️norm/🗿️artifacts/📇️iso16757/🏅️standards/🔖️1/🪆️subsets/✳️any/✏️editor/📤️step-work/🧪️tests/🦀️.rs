//! 🧪️ The mounted STEP download holds one solid with the box's own corners, or names why there is none, in both languages and with every owner returned.
use super::*;
use crate::download_pages::harness::{Case, Outcome, run};
use semio_framework_value::{DslValue, RetainedCloneGrant};
use semio_plugin::ArtifactEditor;
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_2::GeometryNode};
use semio_ui_locale::{Locale, Terminology};
use std::collections::BTreeMap;

const OBJECT: &str = "geom-valve-50";
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 64 };

fn corners(text: &str) -> Vec<[f64; 3]> {
    let entity = |line: &'_ str, name: &str| {
        let (id, rest) = line.split_once(" = ")?;
        Some((id.to_owned(), rest.strip_prefix(name)?.strip_prefix("('',")?.trim_end_matches(";").trim_end_matches(')').trim_start_matches('(').to_owned()))
    };
    let points: BTreeMap<String, String> = text.lines().filter_map(|line| entity(line, "CARTESIAN_POINT")).collect();
    text.lines().filter_map(|line| entity(line, "VERTEX_POINT")).map(|(_, point)| {
        let values: Vec<f64> = points[&point].split(',').map(|value| value.trim().parse().expect("coordinate")).collect();
        values.try_into().expect("three coordinates")
    }).collect()
}

fn document(case: &serde_json::Value) -> Iso16757Snapshot {
    let decode = |text| semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_dsl(text).expect("example");
    match case["example"].as_str() {
        Some("ifc-box") => return decode(semio_s_artifact_norm_iso16757_examples::ifc_box::PRIMARY_TEXT),
        Some("demo") => return decode(semio_s_artifact_norm_iso16757_examples::demo::PRIMARY_TEXT),
        Some(other) => panic!("unknown example {other}"),
        None => {}
    }
    let mut document = Iso16757Snapshot::reference_fixture();
    let object = document.geometry.objects.get_mut(OBJECT).unwrap();
    object.parameter_bindings.cold_clear();
    object.shape = Some(match case["kind"].as_str() {
        Some(kind) => GeometryNode::Primitive { kind: kind.into(), parameters: case["parameters"].as_object().unwrap().iter().map(|(name, value)| (name.clone(), value.as_f64().unwrap())).collect() },
        None => serde_json::from_value(case["shape"].clone()).unwrap(),
    });
    document
}

#[test]
fn the_mounted_download_is_one_solid_box_or_names_its_reason() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let args = DslValue::object(vec![("geometryId".into(), DslValue::String(case["geometryId"].as_str().unwrap_or(OBJECT).into()))]);
        let command = Iso16757PlayApp::command_from_action(TOOL_ID, &mut Some(args), &mut None).expect("command");
        let mut contract = contract();
        if let Some(units) = case["workUnits"].as_u64() { contract.max_work_units_per_step = units; }
        if let Some(bytes) = case["maximumBytes"].as_u64() { contract.max_output_bytes = bytes as usize; }
        let outcome = run(Case {
            id, document: document(case), command, turn: TURN, contract,
            foreign_revision: case["foreignRevision"] == true, cancel_after: case["cancelAfterTurns"].as_u64(), stale_at: case["staleAtTurn"].as_u64(),
        }, GeometryStepWork::new());
        assert_eq!(outcome.label(), case["result"].as_str().unwrap(), "{id}");
        if let Outcome::Refused(code) = &outcome {
            let (_, notice) = crate::export_faults::notices().iter().find(|(known, _)| known == code).unwrap_or_else(|| panic!("{id}: {code} has no notice"));
            let [english, german] = [Locale::En, Locale::De].map(|locale| notice.resolve(Terminology::Native, locale));
            assert!(!english.is_empty() && !german.is_empty() && english != german, "{id}");
        }
        if let Outcome::File { name, mime, bytes } = outcome {
            assert_eq!((name.as_str(), mime.as_str()), (NAME, MIME));
            let text = String::from_utf8(bytes).unwrap();
            assert!(text.starts_with("ISO-10303-21;") && text.trim_end().ends_with("END-ISO-10303-21;"), "{id}: {text}");
            assert_eq!((text.matches("MANIFOLD_SOLID_BREP(").count(), text.matches("ADVANCED_FACE(").count()), (1, 6), "{id}: {text}");
            let corners = corners(&text);
            assert_eq!(corners.len(), 8, "{id}: {text}");
            for axis in 0..3 {
                let (low, high) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), corner| (low.min(corner[axis]), high.max(corner[axis])));
                assert!((high - low - case["extent"][axis].as_f64().unwrap()).abs() < 1e-12, "{id}: {text}");
            }
        }
    }
}
