use super::*;
use crate::writer_snapshot_with_text;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::io::Read;

struct Case {
    name: String,
    snapshot: WriterSnapshot,
    words: Vec<String>,
    headings: Vec<String>,
    list_items: Vec<String>,
    code_blocks: Vec<String>,
}

fn cases() -> Vec<Case> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect::<Vec<_>>();
    fixture["documents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|document| {
            let field = |key: &str| document[key].as_str().unwrap();
            Case {
                name: field("name").to_string(),
                snapshot: writer_snapshot_with_text(WRITER_DOCUMENT_SCHEMA, field("id"), field("languageId"), &format!("writer://{}", field("id")), field("text")),
                words: strings(&document["words"]),
                headings: strings(&document["headings"]),
                list_items: strings(&document["listItems"]),
                code_blocks: strings(&document["codeBlocks"]),
            }
        })
        .collect()
}

fn export(case: &Case, format: WriterFileFormat) -> Vec<u8> {
    export_file(&case.snapshot, format).unwrap_or_else(|error| panic!("{} {}: {error}", case.name, format.extension())).bytes
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn assert_words(case: &Case, format: &str, readable: &str) {
    let readable = squash(readable);
    for word in &case.words {
        assert!(readable.contains(&squash(word)), "{} {format}: {word:?} missing in {readable:?}", case.name);
    }
}

fn markdown_projection(markdown: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, markdown, &comrak::Options::default());
    let text = |node: &comrak::nodes::AstNode<'_>| {
        node.descendants()
            .filter_map(|child| match &child.data.borrow().value {
                comrak::nodes::NodeValue::Text(text) => Some(text.to_string()),
                _ => None,
            })
            .collect::<String>()
    };
    let (mut headings, mut items, mut code) = (Vec::new(), Vec::new(), Vec::new());
    for node in root.descendants() {
        match &node.data.borrow().value {
            comrak::nodes::NodeValue::Heading(_) => headings.push(text(node)),
            comrak::nodes::NodeValue::Item(_) => items.push(text(node)),
            comrak::nodes::NodeValue::CodeBlock(block) => code.push(block.literal.trim_end_matches('\n').to_string()),
            _ => {}
        }
    }
    (headings, items, code)
}

fn element_texts(node: &Handle, names: &[&str], found: &mut Vec<String>) {
    fn text(node: &Handle, out: &mut String) {
        if let NodeData::Text { contents } = &node.data {
            out.push_str(&contents.borrow());
        }
        node.children.borrow().iter().for_each(|child| text(child, out));
    }
    if let NodeData::Element { name, .. } = &node.data {
        if names.contains(&name.local.as_ref()) {
            let mut content = String::new();
            text(node, &mut content);
            found.push(content.trim().to_string());
            return;
        }
    }
    node.children.borrow().iter().for_each(|child| element_texts(child, names, found));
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
fn markdown_export_is_read_by_comrak() {
    for case in cases() {
        let markdown = String::from_utf8(export(&case, WriterFileFormat::Md)).unwrap();
        let (headings, items, code) = markdown_projection(&markdown);
        assert_eq!(headings, case.headings, "{}: {markdown}", case.name);
        assert_eq!(items, case.list_items, "{}", case.name);
        assert_eq!(code, case.code_blocks, "{}", case.name);
    }
}

#[test]
fn html_export_is_read_by_html5ever() {
    for case in cases() {
        let dom = html5ever::parse_document(RcDom::default(), Default::default()).from_utf8().read_from(&mut export(&case, WriterFileFormat::Html).as_slice()).unwrap();
        let of = |names: &[&str]| {
            let mut found = Vec::new();
            element_texts(&dom.document, names, &mut found);
            found
        };
        assert_eq!(of(&["h1", "h2", "h3"]), case.headings, "{}", case.name);
        assert_eq!(of(&["li"]), case.list_items, "{}", case.name);
        assert_eq!(of(&["pre"]), case.code_blocks, "{}", case.name);
        assert_words(&case, "html", &of(&["body"]).join(" "));
    }
}

#[test]
fn docx_export_is_read_by_zip_and_quick_xml() {
    for case in cases() {
        assert_words(&case, "docx", &docx_text(&export(&case, WriterFileFormat::Docx)));
    }
}

#[test]
fn pdf_export_is_read_by_lopdf() {
    for case in cases() {
        let document = lopdf::Document::load_mem(&export(&case, WriterFileFormat::Pdf)).expect("a pdf lopdf opens");
        let pages: Vec<u32> = document.get_pages().keys().copied().collect();
        assert_words(&case, "pdf", &document.extract_text(&pages).unwrap());
    }
}

#[test]
fn text_export_is_the_readable_document() {
    for case in cases() {
        let text = String::from_utf8(export(&case, WriterFileFormat::Txt)).unwrap();
        assert_words(&case, "txt", &text);
        assert!(!text.contains("**"), "{}: markdown markers are rendered away", case.name);
    }
}

#[test]
fn json_export_is_the_whole_snapshot_and_reads_back_exactly() {
    for case in cases() {
        let bytes = export(&case, WriterFileFormat::Json);
        let oracle: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(oracle["text"], case.snapshot.text.as_str());
        assert_eq!(oracle["languageId"], case.snapshot.language_id.as_str());
        let back = import_bytes(&bytes, WriterFileFormat::Json).unwrap();
        assert_eq!((back.text.as_str(), back.language_id.as_str()), (case.snapshot.text.as_str(), case.snapshot.language_id.as_str()));
        assert_eq!(back.identity, Some((case.snapshot.id.clone(), case.snapshot.uri.clone())));
        assert!(back.notices.is_empty());
    }
    assert!(import_bytes(b"{\"text\":\"x\"}", WriterFileFormat::Json).is_err());
}

#[test]
fn markdown_and_plain_text_round_trip_verbatim() {
    for case in cases() {
        match case.snapshot.language_id.as_str() {
            LANGUAGE_MARKDOWN => {
                let back = import_file("a.md", &export(&case, WriterFileFormat::Md)).unwrap();
                assert_eq!((back.text, back.language_id.as_str()), (case.snapshot.text.clone(), LANGUAGE_MARKDOWN));
            }
            _ => {
                let back = import_file("a.txt", &export(&case, WriterFileFormat::Txt)).unwrap();
                assert_eq!((back.text, back.language_id.as_str()), (case.snapshot.text.clone(), LANGUAGE_PLAINTEXT));
            }
        }
    }
}

#[test]
fn structured_formats_round_trip_what_they_hold() {
    for case in cases() {
        for format in [WriterFileFormat::Docx, WriterFileFormat::Html, WriterFileFormat::Pdf] {
            let back = import_bytes(&export(&case, format), format).unwrap();
            assert_words(&case, format.extension(), &back.text);
            if format != WriterFileFormat::Pdf && case.snapshot.language_id == LANGUAGE_MARKDOWN {
                assert_eq!(back.language_id, LANGUAGE_MARKDOWN, "{}", format.extension());
                assert_eq!(markdown_projection(&back.text).0, case.headings, "{}", format.extension());
                assert_eq!(markdown_projection(&back.text).1, case.list_items, "{}", format.extension());
            }
        }
    }
}

#[test]
fn what_a_format_cannot_hold_is_reported() {
    let code = &cases()[2];
    let dropped = export_file(&code.snapshot, WriterFileFormat::Docx).unwrap();
    assert!(dropped.notices.iter().any(|notice| notice.code == "writer.code-language-dropped" && notice.german.contains("jack")));
    assert!(export_file(&code.snapshot, WriterFileFormat::Md).unwrap().notices.is_empty());
    let markdown = &cases()[0];
    let pdf = export(markdown, WriterFileFormat::Pdf);
    assert!(!import_bytes(&pdf, WriterFileFormat::Pdf).unwrap().notices.is_empty(), "pdf import recovers text only");
}

#[test]
fn unknown_and_broken_files_are_refused() {
    assert!(import_file("a.pptx", b"x").is_err());
    assert!(import_file("a.docx", b"not a zip").is_err());
    assert!(import_file("a.txt", &[0xff, 0xfe, 0x00]).is_err());
}

#[semio_framework_async_macros::async_test]
async fn every_leaf_round_trips_through_its_stdio_payload() {
    use crate::standards::v1::subsets::any::io::{export::serializers::artifacts as export, import::deserializers::artifacts as import};
    use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
    let case = &cases()[1];
    macro_rules! round_trip {
        ($serializer:ty, $deserializer:ty) => {{
            let written = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(<$serializer>::serialize(&case.snapshot, &ArchiveChildren::empty(), &mut IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("serialize");
            let read = semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(<$deserializer>::deserialize(&written.value, &mut IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("deserialize");
            assert_words(case, stringify!($serializer), &read.value.text);
        }};
    }
    round_trip!(export::txt::v_utf_8::any::WriterIntoTxt, import::txt::v_utf_8::any::TxtIntoWriter);
    round_trip!(export::md::v_commonmark::any::WriterIntoMd, import::md::v_commonmark::any::MdIntoWriter);
    round_trip!(export::json::v_rfc8259::any::WriterIntoJson, import::json::v_rfc8259::any::JsonIntoWriter);
    round_trip!(export::docx::v_ecma_376::any::WriterIntoDocx, import::docx::v_ecma_376::any::DocxIntoWriter);
    round_trip!(export::html::v_5::any::WriterIntoHtml, import::html::v_5::any::HtmlIntoWriter);
    round_trip!(export::pdf::v1_7::any::WriterIntoPdf, import::pdf::v1_7::any::PdfIntoWriter);
}
