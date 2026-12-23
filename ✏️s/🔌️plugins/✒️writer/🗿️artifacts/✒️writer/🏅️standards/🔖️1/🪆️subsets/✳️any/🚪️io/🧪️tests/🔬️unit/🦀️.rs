use crate::standards::v1::subsets::any::io::{entries, io};
use crate::{WriterSnapshot, WRITER_DIALECT, WRITER_DOCUMENT_SCHEMA};
use semio_framework::io_schema::IoPayload;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocImage, DocRun, DocStyle, DocTableCell, DocTableRow, RunStyle, SemioDocumentSnapshot};
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::{SemioTextMark, SemioTextMarkKind, SemioTextRun, SemioTextSnapshot};
use semio_s_artifact_writer_writer_schema::{writer_snapshot_with_text, writer_text};
use serde_json::{json, Value};

const DOCUMENT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };
const TEXT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("text") };

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️semio-hubs.json")).expect("neutral hub fixture")
}

/// 🛤️ Runs the registered row between two dialects and returns the payload bytes and diagnostic codes.
fn run(from: Dialect, into: Dialect, bytes: Vec<u8>) -> (Vec<u8>, Vec<String>) {
    let entry = entries().iter().find(|entry| entry.from == from && entry.into == into).expect("registered edge");
    let outcome = semio_framework_test_original_snapshot_owners::run_entry(entry.run, &IoPayload::Binary(bytes)).expect("edge runs");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("expected a pack payload") };
    (bytes, outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.0.clone()).collect())
}

fn writer(language_id: &str, text: &str) -> WriterSnapshot {
    writer_snapshot_with_text(WRITER_DOCUMENT_SCHEMA, "case", language_id, "writer://case", text)
}

fn export<T: pack::snapshot::ArtifactPack>(into: Dialect, snapshot: &WriterSnapshot) -> (T, Vec<String>) {
    let (bytes, codes) = run(WRITER_DIALECT, into, <WriterSnapshot as pack::snapshot::ArtifactPack>::encode_pack(snapshot));
    (T::decode_pack(&bytes).expect("hub pack"), codes)
}

fn import<T: pack::snapshot::ArtifactPack>(from: Dialect, snapshot: &T) -> (WriterSnapshot, Vec<String>) {
    let (bytes, codes) = run(from, WRITER_DIALECT, snapshot.encode_pack());
    (<WriterSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("writer pack"), codes)
}

fn run_outline(runs: &[DocRun]) -> Value {
    runs.iter()
        .map(|run| {
            let mut marks = Vec::new();
            if run.style.bold {
                marks.push("bold".to_string());
            }
            if run.style.italic {
                marks.push("italic".to_string());
            }
            if let Some(url) = &run.style.link {
                marks.push(format!("link={url}"));
            }
            json!([run.text, marks.join(" ")])
        })
        .collect()
}

fn outline(blocks: &[DocBlock]) -> Value {
    blocks
        .iter()
        .map(|block| match block {
            DocBlock::Heading { level, runs, .. } => json!(["heading", level, run_outline(runs)]),
            DocBlock::Paragraph { runs, .. } => json!(["paragraph", run_outline(runs)]),
            DocBlock::List { ordered, items } => json!(["list", ordered, items.iter().map(|item| outline(&item.blocks)).collect::<Vec<_>>()]),
            DocBlock::Quote { blocks } => json!(["quote", outline(blocks)]),
            DocBlock::Code { language, text } => json!(["code", language, text]),
            other => panic!("unexpected block {other:?}"),
        })
        .collect()
}

fn text_snapshot(rows: &Value) -> SemioTextSnapshot {
    let runs = rows
        .as_array()
        .expect("runs")
        .iter()
        .map(|row| {
            let marks = row[1]
                .as_str()
                .expect("marks")
                .split_whitespace()
                .map(|mark| match mark.split_once('=') {
                    Some(("link", href)) => SemioTextMark { kind: SemioTextMarkKind::Link, href: href.into() },
                    _ => SemioTextMark { kind: match mark { "bold" => SemioTextMarkKind::Bold, "italic" => SemioTextMarkKind::Italic, _ => SemioTextMarkKind::Code }, href: String::new() },
                })
                .collect();
            SemioTextRun { language: String::new(), content: row[0].as_str().expect("content").into(), marks }
        })
        .collect();
    SemioTextSnapshot { runs, ..SemioTextSnapshot::default() }
}

#[test]
fn io_declares_fourteen_entries_seven_counterparts_both_directions() {
    assert_eq!(entries().len(), 14);
}

/// 🧪️ Native registration and both client oracles share one neutral descriptor fixture.
#[test]
fn io_descriptors_match_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/📇️descriptor-parity.json")).expect("neutral IO fixture");
    let dialect = |value: Dialect| json!({ "artifactKind": value.artifact_kind, "standard": value.standard.0, "subset": value.subset.0 });
    let declared: Vec<_> = io().entries.iter().map(|entry| json!({ "from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some() })).collect();
    assert_eq!(json!(declared), fixture["entries"]);
    for pair in fixture["unsupportedPairs"].as_array().expect("unsupported pairs") {
        assert!(!declared.iter().any(|entry| entry["from"] == pair["from"] && entry["into"] == pair["into"]));
    }
}

#[test]
fn markdown_writer_and_semio_document_keep_structure() {
    let case = &fixture()["document"];
    let markdown = case["markdown"].as_str().expect("markdown");
    let (document, codes) = export::<SemioDocumentSnapshot>(DOCUMENT, &writer("markdown", markdown));
    assert_eq!(outline(&document.blocks), case["outline"]);
    assert_eq!(codes, ["writer.io.identity-dropped"]);
    let (restored, codes) = import(DOCUMENT, &document);
    assert_eq!((writer_text(&restored).as_str(), restored.language_id.as_str()), (markdown, "markdown"));
    assert!(codes.is_empty(), "{codes:?}");
    assert_eq!(export::<SemioDocumentSnapshot>(DOCUMENT, &restored).0, document);
}

#[test]
fn code_writer_round_trips_through_semio_document() {
    let case = &fixture()["code"];
    let (language_id, text) = (case["languageId"].as_str().expect("language"), case["text"].as_str().expect("text"));
    let (document, codes) = export::<SemioDocumentSnapshot>(DOCUMENT, &writer(language_id, text));
    assert_eq!(codes, ["writer.io.identity-dropped"]);
    let (restored, codes) = import(DOCUMENT, &document);
    assert_eq!((writer_text(&restored).as_str(), restored.language_id.as_str()), (text, language_id));
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn empty_semio_document_creates_the_smallest_writer() {
    let (restored, codes) = import(DOCUMENT, &SemioDocumentSnapshot::default());
    assert_eq!((writer_text(&restored).as_str(), restored.language_id.as_str()), ("", "plaintext"));
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn styled_semio_document_reports_every_loss() {
    let case = &fixture()["lossyDocument"];
    let style = RunStyle { underline: true, size: Some(12.0), font: Some("serif".into()), color: Some("#ff0000".into()), ..RunStyle::default() };
    let cell = |text: &str| DocTableCell { blocks: vec![DocBlock::paragraph(text)] };
    let document = SemioDocumentSnapshot {
        styles: vec![DocStyle { id: "body".into(), name: "Body".into(), based_on: None }],
        blocks: vec![
            DocBlock::Paragraph { style_id: Some("body".into()), runs: vec![DocRun { text: "styled".into(), style }] },
            DocBlock::Table { rows: vec![DocTableRow { cells: vec![cell("cell one"), cell("cell two")] }] },
            DocBlock::Image { image_id: "figure".into(), alt: "a figure".into(), width: Some(10.0), height: None },
            DocBlock::PageBreak,
        ],
        images: vec![DocImage { id: "figure".into(), mime: "image/png".into(), bytes: vec![1] }],
        ..SemioDocumentSnapshot::default()
    };
    let (restored, codes) = import(DOCUMENT, &document);
    assert_eq!(json!(codes), case["codes"]);
    for kept in case["keptText"].as_array().expect("kept text") {
        assert!(writer_text(&restored).contains(kept.as_str().expect("kept")));
    }
}

#[test]
fn literal_markdown_syntax_is_reported() {
    let case = &fixture()["literal"];
    let text = case["text"].as_str().expect("text");
    let document = SemioDocumentSnapshot { blocks: vec![DocBlock::paragraph(text)], ..SemioDocumentSnapshot::default() };
    let (restored, codes) = import(DOCUMENT, &document);
    assert_eq!(writer_text(&restored), text);
    assert_eq!(json!(codes), case["codes"]);
}

#[test]
fn marked_semio_text_round_trips_through_markdown_writer() {
    let case = &fixture()["textRuns"];
    let text = text_snapshot(&case["runs"]);
    let (restored, codes) = import(TEXT, &text);
    assert_eq!((writer_text(&restored).as_str(), restored.language_id.as_str()), (case["markdown"].as_str().expect("markdown"), "markdown"));
    assert!(codes.is_empty(), "{codes:?}");
    let (again, codes) = export::<SemioTextSnapshot>(TEXT, &restored);
    assert_eq!(again, text);
    assert_eq!(codes, ["writer.io.identity-dropped"]);
}

#[test]
fn plain_writer_text_survives_semio_text_and_losses_are_reported() {
    let case = &fixture()["code"];
    let body = case["text"].as_str().expect("text");
    let (text, codes) = export::<SemioTextSnapshot>(TEXT, &writer(case["languageId"].as_str().expect("language"), body));
    assert_eq!(codes, ["writer.io.identity-dropped", "writer.io.language-id-dropped"]);
    let (restored, codes) = import(TEXT, &text);
    assert_eq!((writer_text(&restored).as_str(), restored.language_id.as_str()), (body, "plaintext"));
    assert!(codes.is_empty(), "{codes:?}");
    let tagged = SemioTextSnapshot { runs: vec![SemioTextRun { language: "de".into(), content: body.into(), marks: Vec::new() }], ..SemioTextSnapshot::default() };
    assert_eq!(import(TEXT, &tagged).1, ["writer.io.run-language-dropped"]);
}
