use super::*;
use std::io::Read;

const FIXTURE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🔁️exchange/🔣️.json");

fn fixture() -> PlaybookSpec {
    semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture")
}

fn headings(spec: &PlaybookSpec) -> Vec<(u8, String)> {
    let shown = |text: &str| {
        let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if joined.is_empty() { EMPTY_HEADING.to_string() } else if looks_attribute(&joined) { format!("{EMPTY_HEADING} {joined}") } else { joined }
    };
    let mut rows: Vec<(u8, String)> = spec.title.iter().map(|title| (1, shown(title))).collect();
    for step in &spec.steps {
        rows.push((2, shown(&step.title)));
        rows.extend(step.blocks.iter().map(|block| (3, shown(&block.label))));
    }
    rows
}

fn exported(format: PlaybookFileFormat) -> Vec<u8> {
    export_file(&fixture(), format).expect("export").bytes
}

fn demo() -> PlaybookSpec {
    let content = crate::examples::demo::flow().expect("demo flow");
    PlaybookSpec { schema: PLAYBOOK_DOCUMENT_SCHEMA.into(), id: "demo".into(), version: "1".into(), title: Some("Demo".into()), steps: crate::steps_from_flow_content(&content).expect("demo steps") }
}

#[test]
fn every_imported_format_returns_the_exported_playbook() {
    for spec in [fixture(), demo(), PlaybookSpec { title: None, ..fixture() }] {
        for format in PlaybookFileFormat::ALL.into_iter().filter(|format| *format != PlaybookFileFormat::Pdf) {
            let file = export_file(&spec, format).expect("export");
            let read = import_file(&file.name, &file.bytes).expect("import");
            assert_eq!(read.spec, spec, "{format:?}\n{}", String::from_utf8_lossy(&file.bytes));
        }
    }
}

#[test]
fn json_is_read_by_serde_json_and_holds_every_value() {
    let ours: serde_json::Value = serde_json::from_slice(&exported(PlaybookFileFormat::Json)).expect("json");
    let theirs: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    assert_eq!(ours["steps"][1]["blocks"][1]["params"]["name"], theirs["steps"][1]["blocks"][1]["params"]["name"]);
    assert_eq!(ours["steps"][0]["blocks"][3]["fields"][1]["value"].as_f64(), Some(-2.0));
    assert_eq!(ours["steps"].as_array().map(Vec::len), Some(3));
}

#[test]
fn comrak_reads_the_markdown_headings() {
    let text = String::from_utf8(exported(PlaybookFileFormat::Md)).expect("utf-8");
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, &text, &comrak::Options::default());
    let found: Vec<(u8, String)> = root
        .descendants()
        .filter_map(|node| match &node.data.borrow().value {
            comrak::nodes::NodeValue::Heading(heading) => {
                Some((heading.level, node.descendants().filter_map(|child| match &child.data.borrow().value { comrak::nodes::NodeValue::Text(text) => Some(text.to_string()), _ => None }).collect()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(found, headings(&fixture()));
}

#[test]
fn html5ever_reads_the_html_headings() {
    use html5ever::tendril::TendrilSink;
    use markup5ever_rcdom::{Handle, NodeData, RcDom};
    fn text_of(node: &Handle) -> String {
        match &node.data {
            NodeData::Text { contents } => contents.borrow().to_string(),
            _ => node.children.borrow().iter().map(text_of).collect(),
        }
    }
    fn walk(node: &Handle, found: &mut Vec<(u8, String)>) {
        if let NodeData::Element { name, .. } = &node.data {
            if let Some(level) = name.local.strip_prefix('h').and_then(|level| level.parse::<u8>().ok()) {
                found.push((level, text_of(node).trim().to_string()));
            }
        }
        node.children.borrow().iter().for_each(|child| walk(child, found));
    }
    let bytes = exported(PlaybookFileFormat::Html);
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).from_utf8().read_from(&mut bytes.as_slice()).expect("html");
    let mut found = Vec::new();
    walk(&dom.document, &mut found);
    assert_eq!(found, headings(&fixture()));
}

#[test]
fn zip_and_quick_xml_read_the_word_paragraphs() {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(exported(PlaybookFileFormat::Docx))).expect("zip");
    let mut xml = String::new();
    archive.by_name("word/document.xml").expect("document part").read_to_string(&mut xml).expect("xml");
    let mut reader = quick_xml::Reader::from_str(&xml);
    let mut paragraphs = vec![String::new()];
    let mut inside = false;
    loop {
        match reader.read_event().expect("well formed") {
            quick_xml::events::Event::Start(start) if start.name().as_ref() == b"w:t" => inside = true,
            quick_xml::events::Event::End(end) if end.name().as_ref() == b"w:t" => inside = false,
            quick_xml::events::Event::End(end) if end.name().as_ref() == b"w:p" => paragraphs.push(String::new()),
            quick_xml::events::Event::Text(text) if inside => {
                if let Some(paragraph) = paragraphs.last_mut() {
                    paragraph.push_str(&text.decode().expect("text"));
                }
            }
            quick_xml::events::Event::GeneralRef(reference) if inside => {
                let name = reference.decode().expect("reference");
                if let Some(paragraph) = paragraphs.last_mut() {
                    paragraph.push_str(match name.as_ref() { "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", _ => "" });
                }
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    for (_, heading) in headings(&fixture()) {
        assert!(paragraphs.contains(&heading), "{heading}");
    }
    assert!(paragraphs.iter().any(|paragraph| paragraph == "Take photos of every corner."));
}

#[test]
fn lopdf_reads_the_pdf_text_and_pdf_is_not_imported() {
    let bytes = exported(PlaybookFileFormat::Pdf);
    let document = lopdf::Document::load_mem(&bytes).expect("pdf");
    let pages: Vec<u32> = document.get_pages().keys().copied().collect();
    let text = document.extract_text(&pages).expect("text");
    for word in ["Prepare", "Attach", "Project", "helmet"] {
        assert!(text.contains(word), "{word}");
    }
    assert!(import_file("playbook.pdf", &bytes).is_err());
}

#[test]
fn hand_written_markdown_becomes_steps_and_note_blocks() {
    let read = import_file("plan.md", b"# Plan\n\nIntro line.\n\n## First step\n\nWhat to do.\n\n### Remember\n\n- **bring** tools\n").expect("import");
    assert_eq!(read.spec.title.as_deref(), Some("Plan"));
    assert_eq!(read.spec.steps.iter().map(|step| step.title.as_str()).collect::<Vec<_>>(), ["Steps", "First step"]);
    assert_eq!(read.spec.steps[0].blocks[0].text.as_deref(), Some("Intro line."));
    assert_eq!(read.spec.steps[1].description.as_deref(), Some("What to do."));
    let block = &read.spec.steps[1].blocks[0];
    assert_eq!((block.kind.as_str(), block.id.as_str(), block.text.as_deref()), ("note", "remember", Some("bring tools")));
    assert!(!read.notices.is_empty());
    assert!(read.notices.iter().all(|notice| !notice.english.is_empty() && !notice.german.is_empty()));
}

#[test]
fn unreadable_files_are_refused() {
    assert!(import_file("plan.md", b"").is_err());
    assert!(import_file("plan.json", b"{}").is_err());
    assert!(import_file("plan.xyz", b"x").is_err());
}
