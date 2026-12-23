//! 🧪️ The language-neutral fixture through every input format and report format, each export read back by an independent library.

use super::*;
use crate::leaves::{flatten, parse_path, path_text, Schema};
use crate::io::export::pdf::latin;
use crate::report::{verification_report, Block};
use semio_framework_value::DslValue;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef};
use std::io::Read;

const INPUTS: &str = include_str!("../🧫️fixtures/📥️inputs/🔣️.json");
const SCHEMA: &str = include_str!("../🧫️fixtures/📐️schema/🔣️.json");

fn inputs() -> DslValue {
    semio_framework_pack_json::from_json_str(INPUTS, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture")
}

fn schema() -> Schema {
    Schema::parse(SCHEMA).expect("schema")
}

fn written(format: InputFormat) -> ExchangeFile {
    write_inputs(&inputs(), &schema(), format, "doc").expect("write")
}

#[test]
fn every_path_reads_back() {
    for (path, _) in flatten(&inputs()) {
        assert_eq!(parse_path(&path_text(&path)).expect("path"), path);
    }
}

#[test]
fn every_input_format_round_trips() {
    for format in InputFormat::ALL {
        let file = written(format);
        assert_eq!(file.name, format!("doc.{}", format.extension()));
        assert_eq!(read_inputs(&file.bytes, &schema(), format).expect("read"), inputs(), "{format:?}");
    }
}

#[test]
fn json_is_read_by_serde_json() {
    let value: serde_json::Value = serde_json::from_slice(&written(InputFormat::Json).bytes).expect("json");
    assert_eq!(value, serde_json::from_str::<serde_json::Value>(INPUTS).expect("fixture"));
}

fn third_party_rows(delimiter: u8, bytes: &[u8]) -> Vec<(String, String)> {
    let mut reader = csv::ReaderBuilder::new().delimiter(delimiter).quoting(delimiter == b',').from_reader(bytes);
    assert_eq!(reader.headers().expect("headers").iter().collect::<Vec<_>>(), ["path", "value"]);
    reader.records().map(|record| record.expect("record")).map(|record| (record[0].to_string(), record[1].to_string())).collect()
}

#[test]
fn csv_and_tsv_are_read_by_the_csv_crate() {
    for (format, delimiter) in [(InputFormat::Csv, b','), (InputFormat::Tsv, b'\t')] {
        let rows = third_party_rows(delimiter, &written(format).bytes);
        assert_eq!(rows.len(), flatten(&inputs()).len(), "{format:?}");
        let value = |path: &str| rows.iter().find(|(name, _)| name == path).map(|(_, value)| value.as_str()).unwrap_or_else(|| panic!("{path} missing"));
        assert_eq!(value("projectId"), "0042");
        assert_eq!(value("members[0].labelDe"), "Träger γ ≤ 2");
        assert_eq!(value("members[0].layers[1].t"), "0.01");
        assert_eq!(value("cases"), "[]");
    }
}

#[test]
fn a_hand_written_csv_imports() {
    let mut writer = csv::Writer::from_writer(Vec::new());
    for record in [["path", "value"], ["projectId", "77"], ["spanM", "4"], ["count", "2"], ["ok", "TRUE"], ["members[0].id", "a, b"]] {
        writer.write_record(record).expect("record");
    }
    let value = read_inputs(&writer.into_inner().expect("bytes"), &schema(), InputFormat::Csv).expect("read");
    assert_eq!(value["projectId"], DslValue::String("77".into()));
    assert_eq!(value["spanM"], DslValue::float(4.0));
    assert_eq!(value["ok"], DslValue::Bool(true));
    assert_eq!(value["members"][0]["id"], DslValue::String("a, b".into()));
}

#[test]
fn a_wrong_cell_names_its_row() {
    let error = read_inputs(b"path,value\nspanM,wide\n", &schema(), InputFormat::Csv).expect_err("refused");
    assert_eq!(error.place, "row 2");
}

#[test]
fn xlsx_is_read_by_calamine() {
    use calamine::{Data, Reader};
    let mut workbook: calamine::Xlsx<_> = calamine::Xlsx::new(std::io::Cursor::new(written(InputFormat::Xlsx).bytes)).expect("xlsx");
    let names = workbook.sheet_names().to_vec();
    assert!(["index", "general", "members", "members.layers"].iter().all(|name| names.iter().any(|sheet| sheet == name)), "{names:?}");
    let members = workbook.worksheet_range("members").expect("members");
    let header: Vec<String> = members.rows().next().expect("header").iter().map(ToString::to_string).collect();
    let column = |name: &str| header.iter().position(|cell| cell == name).unwrap_or_else(|| panic!("{name} missing in {header:?}"));
    let rows: Vec<&[Data]> = members.rows().skip(1).collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][column("labelDe")], Data::String("Träger γ ≤ 2".into()));
    assert_eq!(rows[1][column("spanM")], Data::Float(3.5));
}

fn report() -> CheckReport {
    let mut report = CheckReport::default();
    for (id, demand, section) in [("bending", 0.5, "6.2.5"), ("shear", 1.4, "6.2.6")] {
        report.push(
            CheckResult::assess(id, "1-1", ClauseId::new("EN 1993", "1-1", section), SubjectRef::whole(LocalizedCopy::new("Beam", "Träger")), LocalizedCopy::new(format!("{id} resistance γ"), format!("{id} Widerstand γ")))
                .utilization(Quantity::new(QuantityKind::Dimensionless, demand), Quantity::new(QuantityKind::Dimensionless, 1.0))
                .explanation(LocalizedCopy::new("E_d ≤ R_d", "E_d ≤ R_d"))
                .build(),
        );
    }
    report
}

fn rendered(locale: Locale) -> Report {
    verification_report("EN 1993", &report(), &inputs(), &schema(), locale, &|quantity| format!("{:.2}", quantity.value))
}

#[test]
fn the_report_names_the_governing_check_and_its_clause() {
    let report = rendered(Locale::De);
    assert_eq!(report.title, "EN 1993 - Nachweisbericht");
    let at = report.blocks.iter().position(|block| matches!(block, Block::Heading(1, text) if text == "Maßgebender Nachweis")).expect("heading");
    assert_eq!(report.blocks[at + 1], Block::Paragraph("shear Widerstand γ (EN 1993 1-1 Abschn. 6.2.6)".into()));
}

#[test]
fn docx_is_read_by_zip_and_quick_xml() {
    let (file, spelled) = write_report(&rendered(Locale::En), ReportFormat::Docx, "doc").expect("docx");
    assert_eq!(spelled, 0);
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(file.bytes)).expect("zip");
    let mut xml = String::new();
    archive.by_name("word/document.xml").expect("document").read_to_string(&mut xml).expect("utf-8");
    let mut reader = quick_xml::Reader::from_str(&xml);
    let mut text = String::new();
    loop {
        match reader.read_event().expect("well formed") {
            quick_xml::events::Event::Text(run) => text.push_str(&run.xml_content().expect("text")),
            quick_xml::events::Event::GeneralRef(reference) => text.push_str(&format!("&{};", reference.decode().expect("reference"))),
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    for expected in ["EN 1993 - Verification report", "Governing check", "EN 1993 1-1 §6.2.6", "shear resistance γ", "Träger γ"] {
        assert!(text.contains(expected), "{expected} missing");
    }
}

#[test]
fn pdf_is_read_by_lopdf() {
    let (file, spelled) = write_report(&rendered(Locale::En), ReportFormat::Pdf, "doc").expect("pdf");
    assert!(spelled > 0);
    let document = lopdf::Document::load_mem(&file.bytes).expect("pdf");
    let pages: Vec<u32> = document.get_pages().keys().copied().collect();
    let text = document.extract_text(&pages).expect("text");
    for expected in ["Verification report", "GOVERNING CHECK", "6.2.6", "shear resistance gamma"] {
        assert!(text.contains(expected), "{expected} missing in {text}");
    }
}

#[test]
fn symbols_are_spelled_for_latin_faces() {
    assert_eq!(latin("γ_G ≤ ψ₀ ß²"), ("gamma_G <= psi0 ß²".to_string(), 4));
}

const PLANS: &str = include_str!("../🧫️fixtures/🧭️import/🔣️.json");

#[test]
fn import_plan_matches_the_fixture_and_serde_json_reaches_the_imported_document() {
    use crate::import::{plan_import, Change};
    let dsl = |json: &serde_json::Value| semio_framework_pack_json::from_json_str::<DslValue>(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("case");
    let json = |value: &DslValue| serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(value)).expect("json");
    let pointer = |path: &str| format!("/{}", path.replace('.', "/"));
    for case in serde_json::from_str::<Vec<serde_json::Value>>(PLANS).expect("fixture") {
        let (current, imported) = (dsl(&case["current"]), dsl(&case["imported"]));
        let plan = plan_import(&current, &imported, |document: &DslValue, change: &Change| {
            let mut next = json(document);
            let name = match change {
                Change::Set { path, value } => {
                    if path == "locked" {
                        return Err("locked".to_string());
                    }
                    *next.pointer_mut(&pointer(path)).ok_or("no such field")? = json(value);
                    format!("set {path}")
                }
                Change::Insert { path, index, value } => {
                    next.pointer_mut(&pointer(path)).and_then(|rows| rows.as_array_mut()).ok_or("no list")?.insert(*index, json(value));
                    format!("insert {path} {index}")
                }
                Change::Remove { path, index } => {
                    next.pointer_mut(&pointer(path)).and_then(|rows| rows.as_array_mut()).ok_or("no list")?.remove(*index);
                    format!("remove {path} {index}")
                }
            };
            Ok((vec![name], dsl(&next)))
        });
        assert_eq!(serde_json::json!(plan.mutations), case["changes"], "{case}");
        assert_eq!(serde_json::json!(plan.unreached), case["unreached"], "{case}");
    }
}
