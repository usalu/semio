//! 🧩️ Every foreign format the BIM model is written to, read back by a third-party reader, and the two importable ones round-tripped. The expectations are the language-neutral fixture `🧫️fixtures/🧩️formats`.

use super::drawing::plan_drawing;
use super::export::{csv, dwg, dxf, json_model, xlsx};
use super::import::{json_model::import_json, read_model_file};
use calamine::Reader;
use protocol::Inference;
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::testkit::house;
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{export_ifc4, export_ifc4x3};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use std::collections::BTreeSet;
use std::io::Cursor;

const MODEL: &str = include_str!("../../../🧪️tests/🧫️fixtures/💡️inferences/📋️schedules/🏡️house/📸️snapshot/🔣️.json");
const EXPECTED: &str = include_str!("../🧫️fixtures/🧩️formats/🔣️.json");

fn model() -> ModelSnapshot {
    decode_model_snapshot_json(MODEL).expect("the schedule house decodes")
}

fn expected() -> serde_json::Value {
    serde_json::from_str(EXPECTED).expect("the expectations")
}

fn strings(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("a list").iter().map(|item| item.as_str().expect("a string").to_string()).collect()
}

#[test]
fn json_round_trips_the_whole_model_and_an_independent_parser_reads_it() {
    let model = model();
    let text = json_model::export_json(&model).expect("written");
    assert_eq!(import_json(&text).expect("read back"), model);
    assert_eq!(read_model_file(&text).expect("read as a picked file").0, model);
    let parsed: serde_json::Value = serde_json::from_str(&text).expect("serde_json reads it");
    assert_eq!(parsed["walls"].as_object().map(|walls| walls.len()), Some(model.walls.len()));
    assert!(import_json("{\"schema\": \"other\"}").is_err());
}

#[test]
fn calamine_reads_every_schedule_sheet_with_the_cells_of_the_table() {
    let model = model();
    let inferred = ModelInference::infer(&model).expect("inferred");
    let bytes = xlsx::export_xlsx(&model, &inferred).expect("written");
    let mut book: calamine::Xlsx<_> = calamine::Xlsx::new(Cursor::new(bytes)).expect("calamine opens it");
    let names = book.sheet_names();
    assert_eq!(names.len(), model.schedules.len() + 1);
    assert_eq!(names.last().map(String::as_str), expected()["xlsx"]["lastSheet"].as_str());
    for ((id, schedule), name) in model.schedules.iter().zip(&names) {
        let records = csv::schedule_records(schedule, &inferred.schedules[id]);
        let range = book.worksheet_range(name).expect("the sheet");
        assert_eq!(range.height(), records.len(), "{id}");
        for (row, record) in range.rows().zip(&records) {
            for (cell, text) in row.iter().zip(record) {
                match cell {
                    calamine::Data::Float(value) => assert_eq!(csv::number_text(*value), *text, "{id}"),
                    calamine::Data::Int(value) => assert_eq!(value.to_string(), *text, "{id}"),
                    calamine::Data::Empty => assert_eq!(text, "", "{id}"),
                    other => assert_eq!(other.to_string(), *text, "{id}"),
                }
            }
        }
    }
}

#[test]
fn the_dxf_crate_reads_the_polylines_texts_and_layers_of_the_plans() {
    let model = model();
    let inferred = ModelInference::infer(&model).expect("inferred");
    let plans = plan_drawing(&inferred);
    assert!(!plans.strokes.is_empty());
    let text = dxf::export_dxf(&inferred);
    let read = ::dxf::Drawing::load(&mut Cursor::new(text.into_bytes())).expect("the dxf crate reads it");
    let layers: BTreeSet<String> = read.layers().map(|layer| layer.name.clone()).collect();
    assert!(plans.layers.iter().all(|layer| layers.contains(layer)), "{layers:?}");
    let mut polylines = 0;
    let mut texts = 0;
    for entity in read.entities() {
        match entity.specific {
            ::dxf::entities::EntityType::Polyline(_) => polylines += 1,
            ::dxf::entities::EntityType::Text(_) => texts += 1,
            ref other => panic!("only {:?} are written, found {other:?}", strings(&expected()["drawing"]["entities"])),
        }
    }
    assert_eq!((polylines, texts), (plans.strokes.len(), plans.captions.len()));
}

#[test]
fn acadrust_reads_the_polylines_texts_and_layers_of_the_plans() {
    let model = model();
    let inferred = ModelInference::infer(&model).expect("inferred");
    let plans = plan_drawing(&inferred);
    let bytes = dwg::export_dwg(&inferred).expect("written");
    let read = acadrust::DwgReader::from_stream(Cursor::new(bytes)).read().expect("acadrust reads it");
    let mut polylines = 0;
    let mut texts = 0;
    for entity in read.entities() {
        match entity {
            acadrust::entities::EntityType::LwPolyline(_) => polylines += 1,
            acadrust::entities::EntityType::Text(_) => texts += 1,
            _ => continue,
        }
        assert!(plans.layers.contains(&entity.common().layer));
    }
    assert_eq!((polylines, texts), (plans.strokes.len(), plans.captions.len()));
}

#[test]
fn the_csv_crate_reads_the_records_of_the_report() {
    let model = model();
    let inferred = ModelInference::infer(&model).expect("inferred");
    let report = csv::report_csv(&model, &inferred);
    let records: Vec<::csv::StringRecord> = ::csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(report.as_bytes()).records().collect::<Result<_, _>>().expect("the csv crate reads it");
    assert_eq!(records.iter().filter(|record| record.get(0) == Some("schedule")).count(), model.schedules.len());
    let tables: usize = model.schedules.iter().map(|(id, schedule)| csv::schedule_records(schedule, &inferred.schedules[id]).len()).sum();
    assert!(records.len() > tables);
}

#[test]
fn the_gltf_crate_reads_the_binary_scene() {
    let (bytes, _) = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::io::export::gltf::export_glb(&model()).expect("written");
    let read = ::gltf::Gltf::from_slice(&bytes).expect("the gltf crate reads it");
    assert!(read.meshes().count() > 0);
    assert!(read.nodes().count() > read.meshes().count(), "the site, building and storey nodes sit above the elements");
}

#[test]
fn quick_xml_reads_the_svg_sheet() {
    let svg = semio_s_artifact_bim_model_svg::standards::v1::subsets::any::io::export::svg::export_svg(&model()).expect("written");
    let mut reader = quick_xml::Reader::from_str(&svg);
    let mut elements = Vec::new();
    loop {
        match reader.read_event().expect("well-formed") {
            quick_xml::events::Event::Start(start) | quick_xml::events::Event::Empty(start) => elements.push(String::from_utf8_lossy(start.name().as_ref()).into_owned()),
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    assert_eq!(elements.first().map(String::as_str), Some("svg"));
    assert!(elements.len() > 1);
}

fn global_ids(bytes: &[u8]) -> BTreeSet<String> {
    let document = semio_s_artifact_stdio_contract::part21::parse_part21(std::str::from_utf8(bytes).expect("text")).expect("part 21");
    document.instances.iter().filter_map(|instance| instance.entities.first().and_then(|entity| entity.1.first()).and_then(|value| value.as_str()).filter(|id| id.len() == 22).map(str::to_string)).collect()
}

#[test]
fn ifc_4_3_keeps_the_global_ids_and_the_model_of_ifc_4() {
    let model = house();
    let (four, _) = export_ifc4(&model).expect("ifc4");
    let (next, _) = export_ifc4x3(&model).expect("ifc4x3");
    let text = String::from_utf8(next.clone()).expect("text");
    let expectation = &expected()["ifc4x3"];
    assert!(text.contains(expectation["schema"].as_str().expect("schema")));
    for class in strings(&expectation["absent"]) {
        assert!(!text.contains(&format!("={class}(")), "{class} is not part of IFC 4.3");
    }
    assert_eq!(global_ids(&four), global_ids(&next));
    let (back, again) = (read_model_file(std::str::from_utf8(&four).expect("text")).expect("ifc4 reads").0, read_model_file(&text).expect("ifc4x3 reads").0);
    assert_eq!(back, again);
    assert_eq!((again.walls.len(), again.storeys.len(), again.materials.len()), (model.walls.len(), model.storeys.len(), model.materials.len()));
}
