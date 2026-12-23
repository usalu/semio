use super::*;
use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Read, Write};

const DECK: &str = include_str!("../🧫️fixtures/📽️deck.json");
const OUTLINE: &str = include_str!("../🧫️fixtures/📝️outline.json");

fn fixture(text: &str) -> SemioPresentationSnapshot {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture reads")
}

/// 🧾️ Every non-empty string under a `text` key of the fixture, as serde_json sees it.
fn expected_texts(text: &str) -> Vec<String> {
    fn walk(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(object) => object.iter().for_each(|(key, value)| match value.as_str() {
                Some(text) if key == "text" && !text.trim().is_empty() => out.push(text.trim().to_string()),
                _ => walk(value, out),
            }),
            serde_json::Value::Array(items) => items.iter().for_each(|item| walk(item, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&serde_json::from_str(text).expect("fixture is JSON"), &mut out);
    out
}

fn image_bytes() -> Vec<u8> {
    let json: serde_json::Value = serde_json::from_str(DECK).unwrap();
    json["slides"][0]["shapes"][2]["image"]["bytes"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect()
}

fn entries(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a zip");
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).unwrap();
            let mut content = Vec::new();
            file.read_to_end(&mut content).unwrap();
            (file.name().to_string(), content)
        })
        .collect()
}

/// 🔎️ Elements with their attributes and the character data, read by quick-xml.
fn xml(content: &[u8]) -> (Vec<(String, BTreeMap<String, String>)>, Vec<String>) {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(std::str::from_utf8(content).expect("UTF-8"));
    let (mut elements, mut texts, mut current) = (Vec::new(), Vec::new(), String::new());
    let mut inside = false;
    loop {
        match reader.read_event().expect("well-formed XML") {
            Event::Start(start) | Event::Empty(start) => {
                let name = start.name().as_ref().to_string();
                let attributes = start.attributes().map(|attribute| attribute.unwrap()).map(|attribute| (attribute.key.as_ref().to_string(), attribute.unescape_value().unwrap().into_owned())).collect();
                inside = name == "a:t";
                elements.push((name, attributes));
            }
            Event::Text(text) if inside => current.push_str(text.as_ref()),
            Event::GeneralRef(reference) if inside => match reference.resolve_char_ref().unwrap() {
                Some(character) => current.push(character),
                None => current.push_str(quick_xml::escape::resolve_predefined_entity(reference.as_ref()).expect("predefined entity")),
            },
            Event::End(end) if end.name().as_ref() == "a:t" => {
                texts.push(std::mem::take(&mut current));
                inside = false;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    (elements, texts)
}

fn resolve(owner: &str, target: &str) -> String {
    let mut segments: Vec<&str> = owner.split('/').collect();
    segments.pop();
    for segment in target.split('/') {
        match segment {
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    segments.join("/")
}

#[test]
fn pptx_round_trips_without_loss() {
    let deck = fixture(DECK);
    let exported = export_deck(&deck, DeckFormat::Pptx).unwrap();
    assert_eq!(exported.losses, Vec::new());
    let imported = import_deck(&exported.bytes, DeckFormat::Pptx).unwrap();
    assert_eq!(imported.losses, Vec::new());
    assert_eq!(imported.deck, deck);
}

#[test]
fn pptx_is_a_complete_package_for_independent_readers() {
    let exported = export_deck(&fixture(DECK), DeckFormat::Pptx).unwrap();
    let package = entries(&exported.bytes);
    let (types, _) = xml(&package["[Content_Types].xml"]);
    let overrides: HashSet<String> = types.iter().filter_map(|(_, attributes)| attributes.get("PartName").map(|name| name.trim_start_matches('/').to_string())).collect();
    let defaults: HashSet<String> = types.iter().filter_map(|(_, attributes)| attributes.get("Extension").cloned()).collect();
    for (name, content) in &package {
        assert!(overrides.contains(name) || name.rsplit('.').next().is_some_and(|extension| defaults.contains(extension)), "{name} has no content type");
        if name.ends_with(".xml") || name.ends_with(".rels") {
            xml(content);
        }
        if let Some((folder, file)) = name.strip_suffix(".rels").and_then(|path| path.rsplit_once("_rels/")) {
            let owner = format!("{folder}{file}");
            for (_, attributes) in xml(content).0 {
                if attributes.get("TargetMode").is_none_or(|mode| mode != "External") {
                    if let Some(target) = attributes.get("Target") {
                        let target = if file.is_empty() { target.clone() } else { resolve(&owner, target) };
                        assert!(package.contains_key(&target), "{name} points at missing {target}");
                    }
                }
            }
        }
    }
    for part in ["ppt/presentation.xml", "ppt/slideMasters/slideMaster1.xml", "ppt/slideLayouts/slideLayout1.xml", "ppt/theme/theme1.xml", "ppt/notesMasters/notesMaster1.xml", "ppt/notesSlides/notesSlide1.xml", "ppt/slides/slide2.xml"] {
        assert!(package.contains_key(part), "missing {part}");
    }
    let (elements, texts) = xml(&package["ppt/slides/slide1.xml"]);
    let count = |name: &str| elements.iter().filter(|(element, _)| element == name).count();
    assert_eq!((count("p:pic"), count("a:tbl"), count("a:gridCol"), count("a:tr")), (1, 1, 2, 2));
    assert!(elements.iter().any(|(name, attributes)| name == "p:ph" && attributes["type"] == "title"));
    assert!(elements.iter().any(|(name, attributes)| name == "a:buAutoNum" && attributes["type"] == "arabicPeriod"));
    assert_eq!(package["ppt/media/image1.png"], image_bytes());
    let notes = xml(&package["ppt/notesSlides/notesSlide1.xml"]).1;
    assert_eq!(notes, ["Remember the demo", "Second note line"]);
    let mut all = texts;
    all.extend(notes);
    all.extend(xml(&package["ppt/slides/slide2.xml"]).1);
    let all: Vec<&str> = all.iter().map(|text| text.trim()).collect();
    for expected in expected_texts(DECK) {
        assert!(all.contains(&expected.as_str()), "{expected:?} missing in {all:?}");
    }
}

#[test]
fn pptx_written_by_an_independent_writer_reads_with_its_losses_named() {
    let namespaces = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
    let relationships = |list: &[(&str, &str, &str)]| {
        let body: String = list.iter().map(|(id, kind, target)| format!(r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}" Target="{target}"/>"#)).collect();
        format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{body}</Relationships>"#)
    };
    let tree = |root: &str, shapes: &str| format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><{root} {namespaces}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{shapes}</p:spTree></p:cSld></{root}>"#);
    let part = "application/vnd.openxmlformats-officedocument.presentationml";
    let files = [
        ("[Content_Types].xml", format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/ppt/presentation.xml" ContentType="{part}.presentation.main+xml"/><Override PartName="/ppt/slides/slide1.xml" ContentType="{part}.slide+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="{part}.slideLayout+xml"/></Types>"#)),
        ("_rels/.rels", relationships(&[("rId1", "officeDocument", "ppt/presentation.xml")])),
        ("ppt/presentation.xml", format!(r#"<p:presentation {namespaces}><p:sldIdLst><p:sldId id="256" r:id="rId7"/></p:sldIdLst></p:presentation>"#)),
        ("ppt/_rels/presentation.xml.rels", relationships(&[("rId7", "slide", "slides/slide1.xml")])),
        ("ppt/slideLayouts/slideLayout1.xml", tree("p:sldLayout", r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Body"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="100" y="200"/><a:ext cx="300" cy="400"/></a:xfrm></p:spPr></p:sp>"#)),
        ("ppt/slides/slide1.xml", tree("p:sld", r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Body"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p><a:r><a:rPr lang="en-US"/><a:t>inherited</a:t></a:r></a:p></p:txBody></p:sp><p:cxnSp/>"#)),
        ("ppt/slides/_rels/slide1.xml.rels", relationships(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml")])),
    ];
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        writer.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    let imported = import_deck(&writer.finish().unwrap().into_inner(), DeckFormat::Pptx).unwrap();
    let SlideShape::TextBox { frame, blocks } = &imported.deck.slides[0].shapes[0] else { panic!("a text box: {:?}", imported.deck) };
    assert_eq!(*frame, SlideFrame { origin: SemioPoint2 { x: 100.0, y: 200.0 }, width: 300.0, height: 400.0 });
    assert_eq!(*blocks, vec![DocBlock::List { ordered: false, items: vec![DocListItem { blocks: vec![DocBlock::paragraph("inherited")] }] }]);
    assert_eq!(imported.losses, vec![Loss::new(LossKind::UnsupportedBlock, "slide 1", 1), Loss::new(LossKind::LayoutDropped, "slide 1", 1)]);
}

#[test]
fn pdf_has_a_page_per_slide_that_an_independent_reader_reads() {
    let exported = export_deck(&fixture(DECK), DeckFormat::Pdf).unwrap();
    let document = lopdf::Document::load_mem(&exported.bytes).expect("lopdf reads");
    let pages = document.get_pages();
    assert_eq!(pages.len(), 2);
    let text = document.extract_text(&pages.keys().copied().collect::<Vec<_>>()).unwrap();
    let squeezed: String = text.split_whitespace().collect();
    for expected in expected_texts(DECK).iter().filter(|text| !text.contains("note") && !text.contains("demo")) {
        assert!(squeezed.contains(&expected.split_whitespace().collect::<String>()), "{expected:?} missing in {text:?}");
    }
    let images = document.objects.values().filter_map(|object| object.as_stream().ok()).filter(|stream| stream.dict.get(b"Subtype").and_then(lopdf::Object::as_name).is_ok_and(|name| name == b"Image")).count();
    assert_eq!(images, 2, "the picture and its soft mask");
    let kinds: Vec<LossKind> = exported.losses.iter().map(|loss| loss.kind).collect();
    assert_eq!(kinds, [LossKind::FormattingDropped, LossKind::LinkTargetDropped, LossKind::NotesDropped]);
    let imported = import_deck(&exported.bytes, DeckFormat::Pdf).unwrap();
    assert_eq!(imported.losses, vec![Loss::new(LossKind::TextRecoveredOnly, "", 2)]);
    assert_eq!(imported.deck.slides.len(), 2);
    let SlideShape::TextBox { blocks, .. } = &imported.deck.slides[1].shapes[0] else { panic!("a text box") };
    assert_eq!(blocks[0], DocBlock::paragraph("Grüße aus Zürich"));
}

fn without_frames(mut deck: SemioPresentationSnapshot) -> SemioPresentationSnapshot {
    for shape in deck.slides.iter_mut().flat_map(|slide| &mut slide.shapes) {
        let (SlideShape::TextBox { frame, .. } | SlideShape::Picture { frame, .. } | SlideShape::Table { frame, .. } | SlideShape::Placeholder { frame, .. }) = shape;
        *frame = SlideFrame::default();
    }
    deck
}

#[test]
fn markdown_round_trips_an_outline_and_names_the_dropped_layout() {
    let deck = fixture(OUTLINE);
    let exported = export_deck(&deck, DeckFormat::Md).unwrap();
    assert!(exported.losses.iter().all(|loss| loss.kind == LossKind::LayoutDropped), "{:?}", exported.losses);
    let imported = import_deck(&exported.bytes, DeckFormat::Md).unwrap();
    assert_eq!(imported.losses, Vec::new(), "{}", String::from_utf8_lossy(&exported.bytes));
    assert_eq!(without_frames(imported.deck), without_frames(deck));
}

#[test]
fn markdown_has_a_section_per_slide_for_an_independent_parser() {
    use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
    let exported = export_deck(&fixture(OUTLINE), DeckFormat::Md).unwrap();
    let text = String::from_utf8(exported.bytes).unwrap();
    let (mut sections, mut title, mut in_title, mut words, mut images) = (1, String::new(), false, String::new(), 0);
    for event in Parser::new_ext(&text, Options::ENABLE_TABLES) {
        match event {
            Event::Rule => sections += 1,
            Event::Start(Tag::Heading { level: HeadingLevel::H1, .. }) => in_title = true,
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => in_title = false,
            Event::Start(Tag::Image { .. }) => images += 1,
            Event::Text(found) => {
                if in_title {
                    title.push_str(&found);
                }
                words.push_str(&found);
            }
            _ => {}
        }
    }
    assert_eq!((sections, title.as_str(), images), (2, "Project Aurora", 1), "{text}");
    let squeezed: String = words.split_whitespace().collect();
    for expected in expected_texts(OUTLINE) {
        assert!(squeezed.contains(&expected.split_whitespace().collect::<String>()), "{expected:?} missing in {text}");
    }
}

#[test]
fn what_a_format_cannot_hold_is_reported() {
    let mut deck = fixture(OUTLINE);
    deck.masters.push(SlideMaster { id: "m".into(), shapes: vec![SlideShape::Placeholder { frame: SlideFrame::default(), kind: PlaceholderKind::Title }] });
    deck.slides[0].shapes = vec![SlideShape::Picture { frame: SlideFrame::default(), image: SlidePictureImage { asset_id: "v".into(), mime: "image/svg+xml".into(), bytes: b"<svg/>".to_vec() } }];
    for format in [DeckFormat::Pptx, DeckFormat::Pdf] {
        let losses = export_deck(&deck, format).unwrap().losses;
        assert!(losses.iter().any(|loss| loss.kind == LossKind::LayoutDropped && loss.place == "master m"), "{format:?}: {losses:?}");
        assert!(losses.iter().any(|loss| loss.kind == LossKind::ImageDropped && loss.place == "slide 1"), "{format:?}: {losses:?}");
    }
    assert!(import_deck(b"not a package", DeckFormat::Pptx).is_err());
    assert!(import_deck(b"not a pdf", DeckFormat::Pdf).is_err());
}

#[test]
fn formats_are_named_in_both_languages() {
    for format in DeckFormat::ALL {
        assert_eq!(DeckFormat::from_extension(format.extension()), Some(format));
        assert!(!format.label(Language::En).is_empty() && !format.label(Language::De).is_empty() && format.media_type().contains('/'));
    }
}
