//! 🔁️ Documents (md, docx, html, pdf, txt) to bytes and back, each against an independent reader or writer.
use super::*;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::io::{Cursor, Read};

const FIXTURE: &str = include_str!("../🧫️fixtures/📑️document.json");

fn fixture() -> SemioDocumentSnapshot {
    semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture reads")
}

/// 🧾️ Every literal text of the fixture as serde_json sees it, in document order.
fn fixture_texts() -> Vec<String> {
    fn walk(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Array(items) => items.iter().for_each(|item| walk(item, out)),
            serde_json::Value::Object(object) => {
                if let Some(serde_json::Value::String(text)) = object.get("text") {
                    out.push(text.clone());
                }
                for key in ["blocks", "runs", "items", "rows", "cells"] {
                    if let Some(value) = object.get(key) {
                        walk(value, out);
                    }
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&serde_json::from_str(FIXTURE).expect("fixture is JSON"), &mut out);
    out
}

fn assert_contains_all(haystack: &str, what: &str) {
    for text in fixture_texts() {
        for word in text.split_whitespace() {
            assert!(haystack.contains(word), "{what} lacks {word:?} in {haystack:?}");
        }
    }
}

fn round_trip(format: DocumentFormat) -> Vec<u8> {
    let exported = export_document(&fixture(), format).expect("exports");
    assert_eq!(exported.losses, Vec::new(), "{format:?} export");
    let imported = import_document(&exported.bytes, format).expect("imports");
    assert_eq!(imported.losses, Vec::new(), "{format:?} import");
    assert_eq!(imported.document, fixture(), "{format:?} round trip");
    exported.bytes
}

fn elements(node: &Handle, name: &str, out: &mut Vec<Handle>) {
    if matches!(&node.data, NodeData::Element { name: found, .. } if found.local.as_ref() == name) {
        out.push(node.clone());
    }
    node.children.borrow().iter().for_each(|child| elements(child, name, out));
}

fn dom_text(node: &Handle, out: &mut String) {
    if let NodeData::Text { contents } = &node.data {
        out.push_str(&contents.borrow());
    }
    node.children.borrow().iter().for_each(|child| dom_text(child, out));
}

fn dom_attribute(node: &Handle, name: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else { return None };
    attrs.borrow().iter().find(|attribute| attribute.name.local.as_ref() == name).map(|attribute| attribute.value.to_string())
}

fn dom(bytes: &[u8]) -> Handle {
    html5ever::parse_document(RcDom::default(), Default::default()).from_utf8().read_from(&mut Cursor::new(bytes)).expect("html5ever reads").document
}

#[test]
fn html_round_trips_and_html5ever_reads_the_structure() {
    let bytes = round_trip(DocumentFormat::Html);
    let document = dom(&bytes);
    let find = |name: &str| {
        let mut out = Vec::new();
        elements(&document, name, &mut out);
        out
    };
    let mut text = String::new();
    dom_text(&find("body")[0], &mut text);
    assert_contains_all(&text, "html");
    assert_eq!([find("h1").len(), find("h2").len(), find("ul").len(), find("ol").len(), find("li").len(), find("tr").len(), find("td").len(), find("blockquote").len(), find("pre").len()], [1, 1, 1, 1, 4, 3, 6, 1, 1]);
    assert_eq!(dom_attribute(&find("a")[0], "href").as_deref(), Some("https://example.org/a?b=1&c=2"));
    assert!(dom_attribute(&find("img")[0], "src").is_some_and(|source| source.starts_with("data:image/png;base64,iVBOR")));
}

#[test]
fn html_written_elsewhere_reads_with_collapsed_blanks() {
    let source = "<!DOCTYPE html>\n<html>\n  <body>\n    <h3>Title</h3>\n    <div>\n      <p>Some   <b>bold</b>\n      text</p>\n      <ul>\n        <li>one</li>\n        <li>two</li>\n      </ul>\n    </div>\n  </body>\n</html>";
    let document = import_document(source.as_bytes(), DocumentFormat::Html).unwrap().document;
    let bold = DocRun { text: "bold".into(), style: RunStyle { bold: true, ..RunStyle::default() } };
    let item = |text: &str| DocListItem { blocks: vec![DocBlock::paragraph(text)] };
    assert_eq!(document.blocks, vec![
        DocBlock::Heading { level: 3, style_id: None, runs: vec![DocRun::plain("Title")] },
        DocBlock::Paragraph { style_id: None, runs: vec![DocRun::plain("Some "), bold, DocRun::plain(" text")] },
        DocBlock::List { ordered: false, items: vec![item("one"), item("two")] },
    ]);
}

#[test]
fn md_round_trips_and_pulldown_cmark_agrees() {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let bytes = round_trip(DocumentFormat::Md);
    let source = std::str::from_utf8(&bytes).unwrap();
    let mut text = String::new();
    let mut counts = [0usize; 8];
    for event in Parser::new_ext(source, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Heading { .. }) => counts[0] += 1,
            Event::Start(Tag::Item) => counts[1] += 1,
            Event::Start(Tag::TableCell) => counts[2] += 1,
            Event::Start(Tag::CodeBlock(_)) => counts[3] += 1,
            Event::Start(Tag::BlockQuote(_)) => counts[4] += 1,
            Event::Start(Tag::Image { .. }) => counts[5] += 1,
            Event::Start(Tag::Strong) => counts[6] += 1,
            Event::Start(Tag::Link { .. }) => counts[7] += 1,
            Event::Text(part) | Event::Code(part) => text.push_str(&part),
            Event::SoftBreak | Event::HardBreak | Event::End(_) => text.push(' '),
            _ => {}
        }
    }
    assert_eq!(counts, [2, 4, 6, 1, 1, 1, 2, 1], "{source}");
    for word in ["*stars*", "snake_case_name,", "[brackets]", "<tags>", "Quitten", "println!(\"hi\");"] {
        assert!(text.contains(word), "pulldown lacks {word} in {text:?}");
    }
}

fn zip_part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip reads");
    let mut out = String::new();
    archive.by_name(name).expect("part exists").read_to_string(&mut out).expect("part is text");
    out
}

/// 🔎️ Element names, their `val` attributes and all text of a part, as quick-xml reads it.
fn scan(source: &str) -> (Vec<(String, Option<String>)>, String) {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(source);
    let (mut elements, mut text) = (Vec::new(), String::new());
    loop {
        match reader.read_event().expect("well-formed XML") {
            Event::Start(element) | Event::Empty(element) => {
                let value = element.attributes().map(|attribute| attribute.expect("attribute")).find(|attribute| attribute.key.as_ref() == b"w:val").map(|attribute| String::from_utf8_lossy(&attribute.value).into_owned());
                elements.push((String::from_utf8_lossy(element.name().as_ref()).into_owned(), value));
            }
            Event::Text(part) => text.push_str(&part.decode().expect("text")),
            Event::GeneralRef(entity) => text.push_str(match &*entity.decode().expect("entity") {
                "amp" => "&",
                "lt" => "<",
                "gt" => ">",
                "quot" => "\"",
                _ => "'",
            }),
            Event::End(element) if element.name().as_ref() == b"w:t" => text.push(' '),
            Event::Eof => return (elements, text),
            _ => {}
        }
    }
}

#[test]
fn docx_round_trips_and_an_independent_reader_finds_word_structures() {
    let bytes = round_trip(DocumentFormat::Docx);
    let (elements, text) = scan(&zip_part(&bytes, "word/document.xml"));
    assert_contains_all(&text, "docx");
    let count = |name: &str| elements.iter().filter(|(found, _)| found == name).count();
    let styled = |style: &str| elements.iter().filter(|(found, value)| found == "w:pStyle" && value.as_deref() == Some(style)).count();
    assert_eq!([styled("Heading1"), styled("Heading2"), styled("Quote"), styled("SourceCode_rust")], [1, 1, 2, 1]);
    assert_eq!([count("w:numPr"), count("w:tbl"), count("w:tc"), count("w:drawing"), count("w:hyperlink")], [4, 1, 6, 1, 1]);
    assert!(elements.iter().any(|(found, value)| found == "w:br" && value.is_none()));
    let (numbering, _) = scan(&zip_part(&bytes, "word/numbering.xml"));
    assert!(numbering.iter().any(|(found, value)| found == "w:numFmt" && value.as_deref() == Some("decimal")));
    let (styles, _) = scan(&zip_part(&bytes, "word/styles.xml"));
    assert!(styles.iter().any(|(found, value)| found == "w:name" && value.as_deref() == Some("heading 1")));
    assert!(zip_part(&bytes, "word/_rels/document.xml.rels").contains("TargetMode=\"External\""));
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut media = Vec::new();
    archive.by_name("word/media/image1.png").unwrap().read_to_end(&mut media).unwrap();
    assert_eq!(media, fixture().images[0].bytes);
}

#[test]
fn docx_written_by_docx_rs_reads() {
    use docx_rs::{Docx, Paragraph, Run, Style, StyleType, Table, TableCell, TableRow};
    let docx = Docx::new()
        .add_style(Style::new("Heading1", StyleType::Paragraph).name("heading 1"))
        .add_paragraph(Paragraph::new().style("Heading1").add_run(Run::new().add_text("Title")))
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text("bold").bold()).add_run(Run::new().add_text(" rest")))
        .add_table(Table::new(vec![TableRow::new(vec![TableCell::new().add_paragraph(Paragraph::new().add_run(Run::new().add_text("cell")))])]));
    let mut bytes = Cursor::new(Vec::new());
    docx.build().pack(&mut bytes).expect("docx-rs writes");
    let document = import_document(&bytes.into_inner(), DocumentFormat::Docx).unwrap().document;
    assert!(matches!(&document.blocks[0], DocBlock::Heading { level: 1, runs, .. } if runs[0].text == "Title"));
    assert!(matches!(&document.blocks[1], DocBlock::Paragraph { runs, .. } if runs[0].style.bold && runs[0].text == "bold" && runs[1].text == " rest"));
    let DocBlock::Table { rows } = &document.blocks[2] else { panic!("{:?}", document.blocks) };
    assert!(matches!(&rows[0].cells[0].blocks[0], DocBlock::Paragraph { runs, .. } if runs[0].text == "cell"));
}

#[test]
fn pdf_export_paginates_and_lopdf_reads_the_text() {
    let exported = export_document(&fixture(), DocumentFormat::Pdf).unwrap();
    let pdf = lopdf::Document::load_mem(&exported.bytes).expect("lopdf reads");
    let numbers: Vec<u32> = pdf.get_pages().keys().copied().collect();
    assert_eq!(numbers.len(), 2);
    let text = pdf.extract_text(&numbers).expect("lopdf extracts");
    for word in ["Quarterly", "report", "bold", "linked", "Boskoop", "Quitten", "println!(\"hi\");", "Quoted", "Last"] {
        assert!(text.contains(word), "pdf lacks {word} in {text:?}");
    }
    assert!(exported.losses.iter().any(|loss| loss.kind == LossKind::LinkTargetDropped));
    let imported = import_document(&exported.bytes, DocumentFormat::Pdf).unwrap();
    assert!(imported.losses.iter().any(|loss| loss.kind == LossKind::TextRecoveredOnly));
    assert_eq!(imported.document.blocks.iter().filter(|block| matches!(block, DocBlock::PageBreak)).count(), 1);
}

#[test]
fn pdf_export_wraps_long_text_instead_of_running_off_the_page() {
    let words = "wrapping ".repeat(3000);
    let document = SemioDocumentSnapshot { blocks: vec![DocBlock::paragraph(words.trim_end())], ..SemioDocumentSnapshot::default() };
    let exported = export_document(&document, DocumentFormat::Pdf).unwrap();
    let pdf = lopdf::Document::load_mem(&exported.bytes).expect("lopdf reads");
    let numbers: Vec<u32> = pdf.get_pages().keys().copied().collect();
    assert!(numbers.len() > 1);
    assert_eq!(pdf.extract_text(&numbers).unwrap().split_whitespace().count(), 3000);
    let imported = import_document(&exported.bytes, DocumentFormat::Pdf).unwrap();
    let lines: Vec<usize> = imported.document.blocks.iter().filter_map(|block| match block {
        DocBlock::Paragraph { runs, .. } => Some(runs.iter().map(|run| run.text.len()).sum()),
        _ => None,
    }).collect();
    assert!(lines.iter().all(|length| *length < 100), "{lines:?}");
}

#[test]
fn txt_holds_the_text_and_reports_the_rest() {
    let exported = export_document(&fixture(), DocumentFormat::Txt).unwrap();
    let text = std::str::from_utf8(&exported.bytes).unwrap();
    assert_contains_all(text, "txt");
    for kind in [LossKind::FormattingDropped, LossKind::LinkTargetDropped, LossKind::ListFlattened, LossKind::LayoutDropped, LossKind::ImageDropped] {
        assert!(exported.losses.iter().any(|loss| loss.kind == kind), "{kind:?}");
    }
    let imported = import_document(&exported.bytes, DocumentFormat::Txt).unwrap().document;
    assert!(imported.blocks.contains(&DocBlock::PageBreak));
    assert_eq!(imported.blocks[0], DocBlock::paragraph("Quarterly report"));
    let again = export_document(&imported, DocumentFormat::Txt).unwrap();
    assert_eq!(again.bytes, exported.bytes);
}
