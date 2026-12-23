//! 🧪️ Every format against the shared fixtures, read back by ourselves and by third-party readers.

use super::*;

const EQUATION: &str = include_str!("../../🧫️fixtures/🧮️equation.json");
const FORMULAS: &str = include_str!("../../🧫️fixtures/🔣️formulas.json");

fn fixture() -> EquationCarrierSnapshot {
    semio_framework_pack_json::from_json_str(EQUATION, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture")
}

fn term(carrier: &EquationCarrierSnapshot) -> Term {
    Term::from_node(&carrier.equation.expr).expect("term")
}

fn exported(format: Format) -> ExportedFile {
    export_file(&fixture(), format).unwrap_or_else(|error| panic!("{format:?}: {error}"))
}

fn round_trip(format: Format) -> Held {
    let file = exported(format);
    import_file(&file.name, &file.bytes).unwrap_or_else(|error| panic!("{format:?}: {error}"))
}

fn xml_elements(bytes: &[u8]) -> Vec<(String, String)> {
    let mut reader = quick_xml::Reader::from_reader(bytes);
    let mut found: Vec<(String, String)> = Vec::new();
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer).expect("well-formed xml") {
            quick_xml::events::Event::Start(start) | quick_xml::events::Event::Empty(start) => found.push((String::from_utf8_lossy(start.local_name().as_ref()).into_owned(), String::new())),
            quick_xml::events::Event::Text(text) => {
                if let Some(last) = found.last_mut() {
                    last.1.push_str(String::from_utf8_lossy(&text).trim());
                }
            }
            quick_xml::events::Event::Eof => return found,
            _ => {}
        }
        buffer.clear();
    }
}

#[test]
fn latex_and_mathml_agree_on_every_fixture_formula() {
    let formulas: serde_json::Value = serde_json::from_str(FORMULAS).expect("formulas");
    for case in formulas["accepted"].as_array().expect("accepted") {
        let source = case["latex"].as_str().expect("latex");
        let parsed = latex::read(source).unwrap_or_else(|error| panic!("{source}: {error}")).term;
        let written = latex::write(&parsed).expect("writable");
        assert_eq!(written, case["canonical"].as_str().expect("canonical"), "{source}");
        assert_eq!(latex::read(&written).expect("rereadable").term, parsed, "{source}");
        let markup = mathml::write(&parsed).expect("mathml");
        xml_elements(&markup);
        assert_eq!(mathml::read(&markup).unwrap_or_else(|error| panic!("{source}: {error}")).term, parsed, "{source}");
    }
}

#[test]
fn unsupported_constructs_are_refused_with_a_reason() {
    let formulas: serde_json::Value = serde_json::from_str(FORMULAS).expect("formulas");
    for source in formulas["refused"].as_array().expect("refused") {
        let source = source.as_str().expect("source");
        assert!(latex::read(source).is_err(), "{source} must be refused");
    }
    assert!(mathml::read(b"<math><mi>x</mi><mo>&lt;</mo><mn>1</mn></math>").is_err());
    assert!(mathml::read(b"<math><mtable/></math>").expect_err("mtable").message.contains("mtable"));
    assert!(mathml::read(b"<root/>").is_err());
}

#[test]
fn foreign_mathml_is_read() {
    let parsed = mathml::read(br#"<?xml version="1.0"?><m:math xmlns:m="http://www.w3.org/1998/Math/MathML"><m:semantics><m:mrow><m:msup><m:mi>x</m:mi><m:mn>2</m:mn></m:msup><m:mo>+</m:mo><m:mfrac><m:mn>1</m:mn><m:mn>2</m:mn></m:mfrac><m:mo>=</m:mo><m:mn>0</m:mn></m:mrow></m:semantics></m:math>"#).expect("mathml");
    assert_eq!(parsed.term, latex::read("x^{2} + \\frac{1}{2}").expect("latex").term);
    assert!(parsed.dropped_equals_zero);
}

#[test]
fn mathml_export_is_well_formed_for_an_independent_reader() {
    let elements = xml_elements(&exported(Format::MathMl).bytes);
    assert_eq!(elements[0].0, "math");
    assert!(elements.iter().any(|(name, _)| name == "msup"));
    assert!(elements.iter().any(|(name, _)| name == "mfrac"));
    assert!(elements.iter().any(|(name, text)| name == "mi" && text == "x"));
}

#[test]
fn json_round_trips_the_whole_equation() {
    let held = round_trip(Format::Json);
    assert!(held.losses.is_empty());
    assert_eq!(carrier(held), fixture());
    let value: serde_json::Value = serde_json::from_slice(&exported(Format::Json).bytes).expect("json");
    assert_eq!(value, serde_json::from_str::<serde_json::Value>(EQUATION).expect("fixture"));
}

#[test]
fn documents_round_trip_expression_graph_and_points() {
    for format in [Format::Md, Format::Docx, Format::Html, Format::Txt] {
        let held = round_trip(format);
        assert_eq!(held.graph.as_ref(), Some(&fixture().graph), "{format:?}");
        assert_eq!(held.geometry.as_ref(), Some(&fixture().geometry), "{format:?}");
        assert_eq!(term(&carrier(held)), term(&fixture()), "{format:?}");
    }
}

#[test]
fn formula_files_round_trip_the_expression_and_report_the_rest() {
    for format in [Format::Latex, Format::MathMl] {
        let file = exported(format);
        assert!(file.losses.iter().any(|loss| loss.code == "equation.io.parts-not-held"), "{format:?}");
        let held = import_file(&file.name, &file.bytes).expect("import");
        assert!(held.graph.is_none() && held.geometry.is_none());
        assert_eq!(term(&carrier(held)), term(&fixture()));
    }
    assert_eq!(import_file("f.txt", b"x^{2} - 1").expect("bare formula").expression, Some(latex::read("x^{2} - 1").expect("latex").term.to_snapshot()));
}

#[test]
fn csv_holds_the_nodes_and_says_what_it_lacks() {
    let file = exported(Format::Csv);
    assert!(!file.losses.is_empty());
    let held = import_file(&file.name, &file.bytes).expect("import");
    assert_eq!(held.graph.expect("graph").nodes, fixture().graph.nodes);
    assert!(!held.losses.is_empty());
}

#[test]
fn readers_refuse_what_holds_no_equation() {
    assert!(import_file("a.md", b"# Just prose\n\nhello").is_err());
    assert!(import_file("a.png", b"").is_err());
    assert!(import_file("a.tex", &vec![b'1'; MAXIMUM_IMPORT_BYTES + 1]).is_err());
}

#[test]
fn independent_readers_open_the_documents() {
    let markdown = String::from_utf8(exported(Format::Md).bytes).expect("utf-8");
    let arena = comrak::Arena::new();
    let mut options = comrak::Options::default();
    options.extension.table = true;
    let nodes: Vec<_> = comrak::parse_document(&arena, &markdown, &options).descendants().collect();
    assert!(nodes.iter().any(|node| matches!(&node.data.borrow().value, comrak::nodes::NodeValue::CodeBlock(code) if code.info == "latex" && code.literal.contains("x^{2}"))));
    assert_eq!(nodes.iter().filter(|node| matches!(node.data.borrow().value, comrak::nodes::NodeValue::Table(_))).count(), 3);

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(exported(Format::Docx).bytes)).expect("docx zip");
    let mut body = Vec::new();
    std::io::Read::read_to_end(&mut archive.by_name("word/document.xml").expect("document part"), &mut body).expect("read");
    let elements = xml_elements(&body);
    assert_eq!(elements.iter().filter(|(name, _)| name == "tbl").count(), 3);
    assert!(elements.iter().any(|(name, text)| name == "t" && text == "Ende"));

    use html5ever::tendril::TendrilSink;
    let dom = html5ever::parse_document(markup5ever_rcdom::RcDom::default(), Default::default()).from_utf8().one(&exported(Format::Html).bytes[..]);
    fn count(node: &markup5ever_rcdom::Handle, tag: &str) -> usize {
        let own = matches!(&node.data, markup5ever_rcdom::NodeData::Element { name, .. } if &*name.local == tag);
        usize::from(own) + node.children.borrow().iter().map(|child| count(child, tag)).sum::<usize>()
    }
    assert_eq!(count(&dom.document, "table"), 3);

    let pdf = lopdf::Document::load_mem(&exported(Format::Pdf).bytes).expect("pdf");
    let pages: Vec<u32> = pdf.get_pages().keys().copied().collect();
    let text = pdf.extract_text(&pages).expect("text");
    assert!(text.contains("Equation") && text.contains("Ende"), "{text}");
}

#[test]
fn independent_readers_render_the_pictures() {
    let svg = exported(Format::Svg);
    assert!(!svg.losses.is_empty());
    let elements = xml_elements(&svg.bytes);
    assert_eq!(elements[0].0, "svg");
    assert!(elements.iter().any(|(name, text)| name == "text" && text == "Ende"));
    let tree = resvg::usvg::Tree::from_data(&svg.bytes, &resvg::usvg::Options::default()).expect("svg tree");
    let (width, height) = (tree.size().width() as u32, tree.size().height() as u32);

    let png = exported(Format::Png);
    let mut reader = png::Decoder::new(std::io::Cursor::new(&png.bytes)).read_info().expect("png header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut pixels).expect("png frame");
    assert_eq!((info.width, info.height), (width, height));
    assert!(pixels[..info.buffer_size()].chunks(4).any(|pixel| pixel[0] < 64));
    assert!(pixels[..info.buffer_size()].chunks(4).any(|pixel| pixel[0] > 192));
}
