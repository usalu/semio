use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::diagnostics::Diagnostic;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleCell, ScheduleTable};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Schedule;
#[allow(unused_imports)]
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
#[allow(unused_imports)]
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
#[allow(unused_imports)]
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::csv::codec::read_records;
use semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::export::csv::{number_text, schedule_csv, diagnostics_records, diagnostics_csv, report_csv};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::schedule_kit::preset;
use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::diagnostics::DiagnosticCode;
use protocol::Inference;
use semio_s_artifact_bim_model_sheets::standards::v1::subsets::any::io::export::sheets::{sheet_svg, TitleLabels};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{viewport_problem, Sheet, Viewport};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Point2, TableFrame};
use semio_framework_test_fixtures::fixture_text;

fn demo() -> (ModelSnapshot, ModelInference) {
    let mut snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    snapshot.schedules.cold_insert("sch-walls".into(), preset("wall", "Walls").expect("the wall preset"));
    let inferred = ModelInference::infer(&snapshot).expect("infers");
    (snapshot, inferred)
}

#[test]
fn numbers_have_at_most_six_decimals_and_no_trailing_zeros() {
    assert_eq!(number_text(8.0), "8");
    assert_eq!(number_text(2.5), "2.5");
    assert_eq!(number_text(1.0 / 3.0), "0.333333");
    assert_eq!(number_text(-0.0000001), "0", "no negative zero");
    assert_eq!(number_text(-2.25), "-2.25");
}

#[test]
fn borrowed_schedule_stream_matches_the_rfc4180_oracle_at_every_byte_boundary() {
    use semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::export::csv::ScheduleCsvCursor;
    use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::ScheduleRow;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ScheduleColumn, ScheduleField, ScheduleKey};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut schedule = preset("wall", "Oracle").unwrap();
    schedule.columns = vec![
        ScheduleColumn { key: ScheduleKey::field(ScheduleField::Name), heading: Some(law["columns"][0].as_str().unwrap().into()), total: false },
        ScheduleColumn { key: ScheduleKey::property("set", "Property"), heading: None, total: false },
        ScheduleColumn { key: ScheduleKey::field(ScheduleField::Length), heading: Some(law["columns"][2].as_str().unwrap().into()), total: true },
    ];
    let table = ScheduleTable { rows: vec![
        ScheduleRow { cells: vec![ScheduleCell::text(law["rows"][0][0].as_str().unwrap()), ScheduleCell::Empty, ScheduleCell::number(-0.0000001)], ..Default::default() },
        ScheduleRow { kind: RowKind::Group, cells: vec![ScheduleCell::Empty, ScheduleCell::text(law["rows"][1][1].as_str().unwrap()), ScheduleCell::number(1.0 / 3.0)], ..Default::default() },
        ScheduleRow { kind: RowKind::Total, cells: vec![ScheduleCell::Empty, ScheduleCell::Empty, ScheduleCell::number(8.0)], ..Default::default() },
    ], ..Default::default() };
    let expected = law["csv"].as_str().unwrap().as_bytes();
    for size in [1, 2, 7, 64] {
        let mut cursor = ScheduleCsvCursor::default();
        let mut bytes = [0; 64];
        let mut actual = Vec::new();
        for _ in 0..expected.len() * 4 {
            if cursor.is_complete() { break; }
            let (count, work) = cursor.write(&schedule, Some(&table), &mut bytes[..size], size);
            assert!((1..=size).contains(&work));
            actual.extend_from_slice(&bytes[..count]);
        }
        assert!(cursor.is_complete());
        assert_eq!(actual, expected);
    }
}

#[test]
fn a_schedule_table_is_a_header_and_a_record_per_row_with_a_total_label() {
    let (snapshot, inferred) = demo();
    let text = schedule_csv(&snapshot, &inferred, "sch-walls").expect("the schedule");
    assert!(text.contains("\r\n") && !text.replace("\r\n", "").contains('\n'), "CRLF line endings throughout");
    let records = read_records(&text);
    assert_eq!(records.len(), inferred.schedules["sch-walls"].rows.len() + 1);
    assert_eq!(records[0], snapshot.schedules["sch-walls"].columns.iter().map(|column| column.key.token()).collect::<Vec<_>>(), "a column without a heading speaks its key token");
    assert!(records.iter().all(|record| record.len() == records[0].len()), "every record has one field per column");
    assert_eq!(records.last().expect("records")[0], "total", "the grand total row is labelled");
    assert_eq!(schedule_csv(&snapshot, &inferred, "no-such-schedule"), None);
}

#[test]
fn headings_with_separators_and_quotes_are_quoted_and_round_trip_through_the_decoder() {
    let (mut snapshot, _) = demo();
    snapshot.schedules.get_mut("sch-walls").expect("the schedule").columns[0].heading = Some("Wall, \"name\"".into());
    let inferred = ModelInference::infer(&snapshot).expect("infers");
    let text = schedule_csv(&snapshot, &inferred, "sch-walls").expect("the schedule");
    assert!(text.starts_with("\"Wall, \"\"name\"\"\","), "{text}");
    assert_eq!(read_records(&text)[0][0], "Wall, \"name\"");
}

#[test]
fn diagnostics_are_a_record_per_finding_with_both_languages() {
    let mut finding = Diagnostic::new(DiagnosticCode::ClashWallWall, &["w-a", "w-b"]);
    finding.storey = Some("st-ground".into());
    let records = diagnostics_records(&[finding.clone()]);
    assert_eq!(records[0], ["severity", "code", "storey", "elements", "missing", "message_en", "message_de"]);
    assert_eq!(records.len(), 2);
    assert_eq!((records[1][0].as_str(), records[1][1].as_str(), records[1][2].as_str(), records[1][3].as_str()), (format!("{:?}", finding.severity).to_lowercase().as_str(), DiagnosticCode::ClashWallWall.slug(), "st-ground", "w-a+w-b"));
    assert_ne!(records[1][5], records[1][6], "the English and German messages differ");
    let inferred = ModelInference { diagnostics: vec![finding], ..ModelInference::default() };
    assert_eq!(read_records(&diagnostics_csv(&inferred)), records);
}

#[test]
fn the_report_lists_every_schedule_then_the_diagnostics_and_is_deterministic() {
    let (snapshot, inferred) = demo();
    let report = report_csv(&snapshot, &inferred);
    assert_eq!(report, report_csv(&snapshot, &ModelInference::infer(&snapshot).expect("infers")));
    let records = read_records(&report);
    assert_eq!(records[0], ["schedule", "sch-walls", "Walls", "wall"]);
    let diagnostics = records.iter().position(|record| record[0] == "diagnostics").expect("the diagnostics section");
    assert_eq!(records[diagnostics][1], inferred.diagnostics.len().to_string());
    assert_eq!(records[diagnostics - 1], vec![String::new()], "sections are separated by an empty record");
    assert_eq!(records[diagnostics + 1][0], "severity");
}

static DEFECTS: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/⚠️diagnostics/💥️defects/📸️snapshot/🔣️.json"));

/// 📁️ The directory of the committed exports of the findings of the defect house: the files the python `csv` and `json` modules read back in the export case.
const EXPORT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../🧪️tests/🧫️fixtures/💡️inferences/⚠️diagnostics/💥️defects/📤️export");

fn defects() -> ModelInference {
    let snapshot: ModelSnapshot = semio_framework_pack_json::from_json_str((*DEFECTS), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the defect house decodes");
    ModelInference::infer(&snapshot).expect("infers")
}

#[test]
fn every_finding_of_the_defect_house_is_one_record_that_reads_back_with_its_code_storey_and_elements() {
    let inferred = defects();
    let records = read_records(&diagnostics_csv(&inferred));
    assert_eq!(records.len(), inferred.diagnostics.len() + 1);
    for (record, found) in records[1..].iter().zip(&inferred.diagnostics) {
        assert_eq!((record[1].as_str(), record[2].as_str(), record[3].as_str(), record[4].as_str()), (found.code.slug(), found.storey.as_deref().unwrap_or(""), found.elements.join("+").as_str(), found.missing.join("+").as_str()));
        assert_eq!(record[0], format!("{:?}", found.severity).to_lowercase());
        assert_eq!(Some(record[5].clone()), found.text("en"));
        assert_eq!(Some(record[6].clone()), found.text("de"));
    }
}

#[test]
fn the_committed_csv_file_is_the_current_export_of_the_defect_house() {
    let text = diagnostics_csv(&defects());
    if std::env::var("BIM_BLESS").is_ok() {
        std::fs::create_dir_all(EXPORT_DIR).expect("the fixture directory");
        std::fs::write(format!("{EXPORT_DIR}/⚠️diagnostics.csv"), text.as_bytes()).expect("the file is written");
    }
    let committed = std::fs::read(format!("{EXPORT_DIR}/⚠️diagnostics.csv")).unwrap_or_else(|error| panic!("{error}. Run the test with BIM_BLESS=1 to write the file."));
    assert_eq!(String::from_utf8(committed).expect("UTF-8"), text, "the committed export drifted: rewrite it with BIM_BLESS=1");
}

fn placed(frames: &[(&str, TableFrame)]) -> (ModelSnapshot, ModelInference) {
    let (mut snapshot, _) = demo();
    for (index, (id, frame)) in frames.iter().enumerate() {
        snapshot.sheets.cold_insert(format!("sh-{index}"), Sheet::standard(&format!("A-{index}"), "Lists"));
        let viewport = Viewport { table: Some(frame.clone()), ..Viewport::standard(&format!("sh-{index}"), "sch-walls", Point2 { x: 30.0, y: 30.0 }) };
        snapshot.viewports.cold_insert((*id).into(), viewport);
    }
    let inferred = ModelInference::infer(&snapshot).expect("infers");
    (snapshot, inferred)
}

fn schedule_texts(svg: &str) -> String {
    svg.split("<text ")
        .skip(1)
        .filter_map(|element| element.split_once('>'))
        .filter(|(tag, _)| tag.contains("schedule-heading") || tag.contains("schedule-cell"))
        .filter_map(|(_, rest)| rest.split_once("</text>"))
        .flat_map(|(content, _)| content.chars())
        .filter(|letter| !letter.is_whitespace())
        .collect()
}

#[test]
fn a_placed_schedule_writes_into_the_sheet_svg_what_the_csv_export_holds() {
    let (snapshot, inferred) = placed(&[("vp-list", TableFrame { width: 600.0, ..TableFrame::standard() })]);
    let svg = sheet_svg(&snapshot, &inferred, "sh-0", &TitleLabels::english()).expect("a layout").expect("an SVG");
    let records = read_records(&schedule_csv(&snapshot, &inferred, "sch-walls").expect("the schedule"));
    let csv: String = records.iter().flatten().flat_map(|cell| cell.chars()).filter(|letter| !letter.is_whitespace()).collect();
    assert_eq!(schedule_texts(&svg), csv);
}

#[test]
fn a_long_schedule_flows_into_blocks_and_continues_on_the_next_sheet() {
    let low = TableFrame { height: 16.0, ..TableFrame::standard() };
    let (snapshot, inferred) = placed(&[("vp-first", low.clone()), ("vp-next", TableFrame { height: 0.0, continues: Some("vp-first".into()), ..low })]);
    let rows = inferred.schedules["sch-walls"].rows.len() as u32;
    let table = |sheet: &str| inferred.sheet_layouts[sheet].viewports[0].table.clone().expect("a table");
    let (first, next) = (table("sh-0"), table("sh-1"));
    assert!(first.shown >= 1 && first.shown < rows, "a low frame holds only the first rows");
    assert_eq!((next.first, next.shown, next.rows), (first.shown, rows - first.shown, rows));
    assert!(!first.cut && !next.cut, "a continued table is not cut off");
}

#[test]
fn a_table_is_refused_for_an_unknown_schedule_and_for_a_cycle() {
    let (snapshot, _) = placed(&[("vp-list", TableFrame::standard())]);
    let base = snapshot.viewports["vp-list"].clone();
    assert_eq!(viewport_problem(&snapshot, "vp-list", &base), None);
    let unknown = Viewport { view: "no-such-schedule".into(), ..base.clone() };
    assert_eq!(viewport_problem(&snapshot, "vp-list", &unknown).map(|problem| problem.field), Some("view"));
    let cycle = Viewport { table: Some(TableFrame { continues: Some("vp-list".into()), ..TableFrame::standard() }), ..base };
    assert_eq!(viewport_problem(&snapshot, "vp-list", &cycle).map(|problem| problem.field), Some("table"));
}
