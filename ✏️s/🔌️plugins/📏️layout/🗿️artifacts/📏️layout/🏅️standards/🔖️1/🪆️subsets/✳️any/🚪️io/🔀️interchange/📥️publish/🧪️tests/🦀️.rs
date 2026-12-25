//! 📥️ Imported files publish an editable document; independent readers check what each export states.
use super::{document, finish_document, page};
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, PathSegment};
use semio_s_artifact_layout_layout_io::interchange::{ImportedDocument, export_document, import_for_publication};
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, LayoutRect, ParagraphStyle, TextStory, TextStyleRun, snapshot::LayoutSnapshot};

fn fixture() -> serde_json::Value { serde_json::from_str(fixture_text!("../../🔀️interchange/📥️publish/🧪️fixtures/🔣️.json")).unwrap() }

fn publish(format: &str, bytes: &[u8]) -> Result<ImportedDocument, String> {
    import_for_publication(format, bytes, "Imported", &mut |index| Ok(format!("drawing-{index}")), &mut |_| true)
}

fn paths(layers: impl Iterator<Item = DrawingLayerNode>, out: &mut Vec<(String, semio_s_artifact_draw_drawing_model::DrawingPathBody)>, group: &str) {
    for layer in layers {
        match layer {
            DrawingLayerNode::Group(body) => { let name = body.base.name.to_string(); paths(body.children.iter().cloned(), out, if group.is_empty() { &name } else { group }) }
            DrawingLayerNode::Path(body) => out.push((group.to_string(), body)),
            _ => {}
        }
    }
}

#[test]
fn drawings_publish_editable_text_frames_and_owned_geometry() {
    for case in fixture()["drawings"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let imported = publish(case["format"].as_str().unwrap(), case["source"].as_str().unwrap().as_bytes()).unwrap_or_else(|error| panic!("{id}: {error}"));
        let page = &imported.document.pages[0];
        assert!((page.width - case["width"].as_f64().unwrap()).abs() < 1e-6 && (page.height - case["height"].as_f64().unwrap()).abs() < 1e-6, "{id}: {}x{}", page.width, page.height);
        assert_eq!(page.background_drawing.is_some(), !imported.drawings.is_empty(), "{id}");
        let texts = case["texts"].as_array().unwrap();
        assert_eq!(imported.document.stories.len(), texts.len(), "{id}");
        for (text, story) in texts.iter().zip(&imported.document.stories) {
            assert_eq!(story.content, text["content"].as_str().unwrap(), "{id}");
            let frame = page.frames.iter().find(|frame| matches!(frame, Frame::Text { story_id, .. } if story_id == &story.id)).unwrap();
            let size = text["size"].as_f64().unwrap();
            assert!((frame.bounds().x - text["x"].as_f64().unwrap()).abs() < 1e-6 && (frame.bounds().y + size - text["baseline"].as_f64().unwrap()).abs() < 1e-6, "{id}: {:?}", frame.bounds());
            assert_eq!(imported.document.paragraph_styles[0].font_size, size, "{id}");
            assert_eq!(serde_json::json!(imported.document.character_styles[0].color.unwrap().map(f64::from)), serde_json::json!([text["color"][0].as_f64(), text["color"][1].as_f64(), text["color"][2].as_f64(), text["color"][3].as_f64()]), "{id}");
        }
        let mut found = Vec::new();
        for drawing in &imported.drawings { paths(drawing.drawing.layers.iter().cloned(), &mut found, ""); }
        let curves = found.iter().flat_map(|(_, path)| path.segments.iter()).filter(|segment| matches!(segment, PathSegment::Cubic { .. })).count();
        assert_eq!(curves as u64, case["curves"].as_u64().unwrap(), "{id}: curves stay curves");
        if let Some(width) = case["strokeWidth"].as_f64() {
            let stroke = found.iter().find_map(|(_, path)| path.base.attributes.stroke.as_ref()).unwrap_or_else(|| panic!("{id}: stroke"));
            assert_eq!(stroke.width, width, "{id}");
        }
        if let Some(layer) = case["layer"].as_str() {
            assert!(found.iter().any(|(name, _)| name == layer), "{id}: {:?}", found.iter().map(|(name, _)| name).collect::<Vec<_>>());
        }
        assert!(found.iter().all(|(_, path)| path.base.attributes.stroke.is_some() || matches!(path.base.attributes.fill, Some(FillStyle::Solid { .. }))), "{id}: no invisible geometry");
    }
}

#[test]
fn unreadable_and_empty_files_are_refused() {
    for case in fixture()["refusals"].as_array().unwrap() {
        let error = publish(case["format"].as_str().unwrap(), case["source"].as_str().unwrap().as_bytes()).err().unwrap_or_else(|| panic!("{}", case["id"]));
        assert_eq!(error, case["error"].as_str().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn cancelling_stops_an_import_before_anything_is_published() {
    let case = &fixture()["drawings"][0];
    let result = import_for_publication("svg", case["source"].as_str().unwrap().as_bytes(), "Imported", &mut |_| Ok("drawing".into()), &mut |_| false);
    assert_eq!(result.err().unwrap(), "layout.interchange.cancelled");
}

fn seed() -> LayoutSnapshot {
    let cases = fixture();
    let case = &cases["exports"];
    let mut doc = document("Export");
    let mut page = page("page-1".into(), case["width"].as_f64().unwrap(), case["height"].as_f64().unwrap());
    let size = case["size"].as_f64().unwrap();
    let text = case["text"].as_str().unwrap();
    doc.paragraph_styles.push(ParagraphStyle { id: "body".into(), name: "Body".into(), font_family: case["family"].as_str().unwrap().into(), font_size: size, font_weight: 400, leading: size * 1.2, tracking: 0.0, alignment: "left".into(), ..Default::default() });
    doc.stories.push(TextStory { id: "story".into(), content: text.into(), style_runs: vec![TextStyleRun { start: 0, end: text.len() as u64, paragraph_style_id: Some("body".into()), character_style_id: None }] });
    page.layers[0].object_ids = vec!["box".into(), "label".into()];
    page.frames.push(Frame::Rect { id: "box".into(), layer_id: page.layer_ids[0].clone(), bounds: LayoutBounds { x: 10.0, y: 10.0, width: 80.0, height: 40.0, rotation: 0.0 }, fill: Some([1.0, 0.0, 0.0, 1.0]), stroke: Some([0.0, 0.0, 0.0, 1.0]), locked: None, visible: None });
    page.frames.push(Frame::Text { id: "label".into(), layer_id: page.layer_ids[0].clone(), bounds: LayoutBounds { x: 20.0, y: 80.0, width: 200.0, height: 40.0, rotation: 0.0 }, story_id: "story".into(), thread_next: None, columns: 1, inset: LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, wrap_mode: "none".into(), locked: None, visible: None, vertical_align: None });
    doc.pages.push(page);
    finish_document(&mut doc);
    doc
}

#[test]
fn svg_export_states_text_size_family_and_paint_to_an_independent_reader() {
    let cases = fixture();
    let case = &cases["exports"];
    let output = export_document("svg", &seed(), &mut |_| true).unwrap();
    let text = String::from_utf8(output.value).unwrap();
    let xml = roxmltree::Document::parse(&text).unwrap();
    let node = xml.descendants().find(|node| node.has_tag_name("text")).expect("text stays text");
    assert_eq!(node.text().unwrap(), case["text"].as_str().unwrap());
    let inherited = |name: &str| node.ancestors().find_map(|ancestor| ancestor.attribute(name).map(str::to_string));
    assert_eq!(inherited("font-size").expect("size").parse::<f64>().unwrap(), case["size"].as_f64().unwrap());
    assert_eq!(inherited("font-family").as_deref(), case["family"].as_str());
    assert!(xml.descendants().any(|node| node.attribute("fill").is_some_and(|fill| fill.eq_ignore_ascii_case("#ff0000") || fill.replace(' ', "") == "rgb(255,0,0)")), "{text}");
    assert!(output.diagnostics.iter().any(|diagnostic| diagnostic.code == "layout.export.trace"));
}

#[test]
fn png_export_is_read_by_an_independent_decoder() {
    let cases = fixture();
    let case = &cases["exports"];
    let output = export_document("png", &seed(), &mut |_| true).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(output.value)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((f64::from(info.width), f64::from(info.height)), (case["width"].as_f64().unwrap(), case["height"].as_f64().unwrap()));
    let at = (30 * info.width as usize + 50) * 4;
    assert_eq!(&pixels[at..at + 4], &[255, 0, 0, 255], "the filled frame");
}

#[test]
fn drawing_exports_reimport_with_their_text_and_geometry() {
    let cases = fixture();
    let expected = cases["exports"]["text"].as_str().unwrap();
    for format in ["svg", "dxf", "dwg"] {
        let output = export_document(format, &seed(), &mut |_| true).unwrap_or_else(|error| panic!("{format}: {error}"));
        let imported = publish(format, &output.value).unwrap_or_else(|error| panic!("{format}: {error}"));
        assert!(imported.document.stories.iter().any(|story| story.content == expected), "{format}: text stays text, got {:?}", imported.document.stories);
        assert!(!imported.drawings.is_empty(), "{format}: geometry");
    }
}

#[test]
fn documents_publish_from_pdf_step_idml_and_json() {
    let cases = fixture();
    let expected = cases["exports"]["text"].as_str().unwrap();
    for format in ["pdf", "step", "idml", "json"] {
        let output = export_document(format, &seed(), &mut |_| true).unwrap_or_else(|error| panic!("{format}: {error}"));
        let imported = publish(format, &output.value).unwrap_or_else(|error| panic!("{format}: {error}"));
        assert!(imported.document.stories.iter().any(|story| story.content == expected), "{format}: {:?}", imported.document.stories);
    }
    let output = export_document("json", &seed(), &mut |_| true).unwrap();
    assert!(serde_json::from_slice::<serde_json::Value>(&output.value).is_ok(), "an independent JSON reader");
    assert_eq!(publish("json", &output.value).unwrap().document, seed());
}

#[test]
fn every_diagnostic_code_has_english_and_german_sentences() {
    use semio_s_artifact_layout_layout_io::interchange::sentences::sentences;
    let output = export_document("dxf", &seed(), &mut |_| true).unwrap();
    for diagnostic in output.diagnostics.iter().filter(|diagnostic| diagnostic.code.starts_with("layout.")) {
        let (en, de) = sentences(&diagnostic.code);
        assert!(en != de && en != diagnostic.code, "{}", diagnostic.code);
    }
}
