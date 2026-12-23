use super::*;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::io::Read;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

struct Case {
    name: String,
    file: serde_json::Value,
    lines: Vec<String>,
}

fn cases() -> Vec<Case> {
    fixture()["procedures"].as_array().unwrap().iter().map(|case| Case { name: case["name"].as_str().unwrap().into(), file: case["file"].clone(), lines: case["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().into()).collect() }).collect()
}

fn scene(file: &serde_json::Value) -> ProcedureScene {
    import_scene(file.to_string().as_bytes(), ProcedureFileFormat::Json).unwrap().scene
}

fn export(case: &Case, format: ProcedureFileFormat) -> Vec<u8> {
    export_scene(&scene(&case.file), format, Some(Language::En)).unwrap().bytes
}

/// 🔎️ Every expected line without its list marker, found in order and compared without whitespace.
fn assert_contents(case: &Case, format: &str, text: &str) {
    let squeeze = |text: &str| text.chars().filter(|character| !character.is_whitespace()).collect::<String>();
    let haystack = squeeze(text);
    let mut at = 0;
    for line in &case.lines {
        let needle = squeeze(marked(line.trim_start()).1);
        let found = haystack[at..].find(&needle).unwrap_or_else(|| panic!("{}: {format} lacks {needle} in {haystack}", case.name));
        at += found + needle.len();
    }
}

#[test]
fn every_importable_format_round_trips() {
    for case in cases() {
        for format in ProcedureFileFormat::IMPORTABLE {
            for headings in [None, Some(Language::En), Some(Language::De)] {
                let written = export_scene(&scene(&case.file), format, headings).unwrap();
                assert_eq!(written.notices, Vec::new(), "{} {}", case.name, format.extension());
                let read = import_named_file(&written.name, &written.bytes).unwrap_or_else(|error| panic!("{} {}: {error}", case.name, format.extension()));
                assert_eq!(read.scene, scene(&case.file), "{} {}", case.name, format.extension());
                assert_eq!(read.notices, Vec::new(), "{} {}", case.name, format.extension());
            }
        }
    }
}

#[test]
fn json_export_is_read_by_serde_json() {
    for case in cases() {
        let written: serde_json::Value = serde_json::from_slice(&export(&case, ProcedureFileFormat::Json)).unwrap();
        assert_eq!(written["schema"], PROCEDURE_FILE_SCHEMA, "{}", case.name);
        assert_eq!(written["seed"], case.file["seed"], "{}", case.name);
        assert_eq!(scene(&written), scene(&case.file), "{}", case.name);
    }
}

#[test]
fn text_export_is_the_marked_lines() {
    for case in cases() {
        let text = String::from_utf8(export_scene(&scene(&case.file), ProcedureFileFormat::Txt, None).unwrap().bytes).unwrap();
        assert_eq!(text.trim_end_matches('\n'), case.lines.join("\n"), "{}", case.name);
    }
}

#[test]
fn markdown_export_is_read_by_comrak() {
    for case in cases() {
        let markdown = String::from_utf8(export(&case, ProcedureFileFormat::Md)).unwrap();
        let arena = comrak::Arena::new();
        let root = comrak::parse_document(&arena, &markdown, &comrak::Options::default());
        let mut text = String::new();
        let mut items = 0;
        for node in root.descendants() {
            match &node.data.borrow().value {
                comrak::nodes::NodeValue::Text(content) => text.push_str(content),
                comrak::nodes::NodeValue::Item(_) => items += 1,
                _ => {}
            }
        }
        assert_eq!(items, case.lines.len(), "{}: {markdown}", case.name);
        assert_contents(&case, "md", &text);
    }
}

fn walk(node: &Handle, text: &mut String, items: &mut usize) {
    match &node.data {
        NodeData::Text { contents } => text.push_str(&contents.borrow()),
        NodeData::Element { name, .. } if &*name.local == "li" => *items += 1,
        _ => {}
    }
    node.children.borrow().iter().for_each(|child| walk(child, text, items));
}

#[test]
fn html_export_is_read_by_html5ever() {
    for case in cases() {
        let dom = html5ever::parse_document(RcDom::default(), Default::default()).from_utf8().read_from(&mut export(&case, ProcedureFileFormat::Html).as_slice()).unwrap();
        let (mut text, mut items) = (String::new(), 0);
        walk(&dom.document, &mut text, &mut items);
        assert_eq!(items, case.lines.len(), "{}", case.name);
        assert_contents(&case, "html", &text);
    }
}

fn docx_text(bytes: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a docx is a zip");
    let mut xml = String::new();
    archive.by_name("word/document.xml").expect("main document part").read_to_string(&mut xml).unwrap();
    let mut reader = quick_xml::Reader::from_str(&xml);
    let (mut text, mut inside) = (String::new(), false);
    loop {
        match reader.read_event().expect("well-formed document xml") {
            quick_xml::events::Event::Start(start) if start.name().as_ref() == b"w:t" => inside = true,
            quick_xml::events::Event::End(end) if end.name().as_ref() == b"w:t" => inside = false,
            quick_xml::events::Event::End(end) if end.name().as_ref() == b"w:p" => text.push('\n'),
            quick_xml::events::Event::Text(content) if inside => text.push_str(&content.decode().unwrap()),
            quick_xml::events::Event::GeneralRef(entity) if inside => {
                let name = entity.decode().unwrap();
                text.push_str(&quick_xml::escape::unescape(&format!("&{name};")).unwrap());
            }
            quick_xml::events::Event::Eof => return text,
            _ => {}
        }
    }
}

#[test]
fn docx_export_is_read_by_zip_and_quick_xml() {
    for case in cases() {
        assert_contents(&case, "docx", &docx_text(&export(&case, ProcedureFileFormat::Docx)));
    }
}

#[test]
fn pdf_export_is_read_by_lopdf() {
    for case in cases() {
        let document = lopdf::Document::load_mem(&export(&case, ProcedureFileFormat::Pdf)).expect("a pdf lopdf opens");
        let pages: Vec<u32> = document.get_pages().keys().copied().collect();
        assert_contents(&case, "pdf", &document.extract_text(&pages).unwrap());
    }
}

#[test]
fn hand_written_files_are_read() {
    for case in fixture()["imports"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let read = import_named_file(case["file"].as_str().unwrap(), case["text"].as_str().unwrap().as_bytes()).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(read.scene, scene(&case["expected"]), "{name}");
        let codes: Vec<&str> = read.notices.iter().map(|notice| notice.code.as_str()).collect();
        let expected: Vec<&str> = case["notices"].as_array().unwrap().iter().map(|code| code.as_str().unwrap()).collect();
        assert_eq!(codes, expected, "{name}");
    }
}

#[test]
fn foreign_files_are_refused_in_both_languages() {
    for case in fixture()["refused"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let error = import_named_file(case["file"].as_str().unwrap(), case["text"].as_str().unwrap().as_bytes()).expect_err(name);
        assert!(!error.english.is_empty() && !error.german.is_empty(), "{name}");
    }
}

#[test]
fn renumbered_steps_are_reported() {
    let mut renamed = scene(&cases()[1].file);
    renamed.path.steps[0].id = "kept-only-by-json".into();
    for format in ProcedureFileFormat::ALL {
        let codes: Vec<String> = export_scene(&renamed, format, None).unwrap().notices.into_iter().map(|notice| notice.code).collect();
        assert_eq!(codes.contains(&"procedure.step-ids-dropped".to_string()), format != ProcedureFileFormat::Json, "{}", format.extension());
    }
}

fn applied(base: &SemioTextSnapshot, leaves: Vec<SemioTextMutation>) -> SemioTextSnapshot {
    let mut next = base.clone();
    for leaf in leaves {
        match leaf {
            SemioTextMutation::InsertRun(InsertRun { index, run }) => next.runs.insert(index, run),
            SemioTextMutation::EditRun(EditRun { index, new_text }) => next.runs[index].content = new_text,
            SemioTextMutation::RemoveRun(RemoveRun { index }) => drop(next.runs.remove(index)),
            _ => panic!("the seed edit uses run leaves only"),
        }
    }
    next
}

#[test]
fn seed_leaves_reach_the_imported_variables() {
    let seeds: Vec<ProcedureScene> = cases().iter().map(|case| scene(&case.file)).collect();
    for from in &seeds {
        for to in &seeds {
            let base = crate::text_content_snapshot_from_seed(&from.seed);
            let leaves = seed_leaves(&base, &to.seed);
            assert_eq!(leaves.is_empty(), from.seed == to.seed);
            assert_eq!(crate::seed_from_text_content_snapshot(&applied(&base, leaves)), to.seed);
        }
    }
}

#[test]
fn a_parent_document_converts_only_derivable_content() {
    for snapshot in [ProcedureSnapshot::default(), crate::examples::demo::snapshot()] {
        for format in ProcedureFileFormat::IMPORTABLE {
            let written = export_snapshot(&snapshot, format).unwrap();
            assert_eq!(import_snapshot(&written.bytes, format).unwrap().0, snapshot, "{}", format.extension());
        }
    }
    let foreign = cases()[2].file.to_string();
    assert!(import_snapshot(foreign.as_bytes(), ProcedureFileFormat::Json).is_err());
}
