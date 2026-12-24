//! 🧪️ Layout's graph edges against one two-page witness; the package is rewritten by an independent ZIP writer and the JSON
//! read back by an independent JSON reader.
use semio_framework_test_fixtures::fixture_text;
use semio_os_kernel::io::io_mechanism::{io_register, io_route};
use semio_s_artifact_layout_layout_io::export::serializers::artifacts::semio::v1::{document::layout_into_document, drawing::layout_into_drawing, presentation::layout_into_presentation};
use semio_s_artifact_layout_layout_io::import::deserializers::artifacts::semio::v1::{document::document_into_layout, drawing::drawing_into_layout, image::image_into_layout};
use semio_s_artifact_layout_layout_io::interchange::{export_document, import_document, LayoutImportSourcePlan};
use semio_s_artifact_layout_layout_io::routes;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Frame;

fn witness() -> LayoutSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️.json")).unwrap();
    semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn sizes(doc: &LayoutSnapshot) -> Vec<(f64, f64)> {
    doc.pages.iter().map(|page| (page.width, page.height)).collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn every_edge_is_registered_and_routes_in_one_hop() {
    io_register(routes::entries()).unwrap();
    io_register(routes::entries()).unwrap();
    for entry in routes::entries() {
        let route = semio_framework_async::poll::resolve_ready(io_route(&entry.from.into(), &entry.into.into(), 1)).unwrap().value;
        assert_eq!(route.hops.len(), 1, "{:?} -> {:?}", entry.from, entry.into);
        assert_eq!(route.fidelity, entry.fidelity);
    }
}

#[test]
fn drawing_round_trip_keeps_pages_frames_and_text() {
    let doc = witness();
    let (drawing, losses) = layout_into_drawing(&doc, || true).unwrap();
    assert_eq!(drawing.layers.len(), 2);
    assert!(losses.iter().any(|loss| loss.code == "layout.export.trace"));
    let (back, losses) = drawing_into_layout(&drawing, || true).unwrap();
    assert!(!losses.iter().any(|loss| loss.code == "layout.import.paths-dropped"), "{losses:?}");
    assert_eq!(sizes(&back), sizes(&doc));
    for (page, expected) in back.pages.iter().zip(&doc.pages) {
        assert_eq!(page.frames.len(), expected.frames.len());
        for (frame, expected) in page.frames.iter().zip(&expected.frames) {
            assert_eq!(frame.kind_str(), expected.kind_str());
            let (a, b) = (frame.bounds(), expected.bounds());
            assert!(close(a.x, b.x) && close(a.y, b.y) && close(a.width, b.width) && close(a.height, b.height) && close(a.rotation, b.rotation), "{a:?} {b:?}");
        }
    }
    assert_eq!(back.stories[0].content, doc.stories[0].content);
    let Frame::Text { inset, .. } = &back.pages[0].frames[1] else { panic!("text frame") };
    assert!(close(inset.x, 4.0) && close(inset.y, 6.0), "{inset:?}");
    assert_eq!(back.paragraph_styles[0].font_size, 18.0);
    assert_eq!(back.links[0].proxy_data_url, doc.links[0].proxy_data_url);
    assert_eq!(layout_into_drawing(&doc, || false).unwrap_err(), "layout.export.cancelled");
}

#[test]
fn document_round_trip_keeps_page_count_and_text() {
    let doc = witness();
    let (document, losses) = layout_into_document(&doc).unwrap();
    assert!(losses.iter().any(|loss| loss.code == "layout.export.page-geometry"));
    assert!(losses.iter().any(|loss| loss.code == "layout.export.shape-dropped" && loss.subject.as_deref() == Some("rect-1")));
    assert_eq!(document.images.len(), 1);
    let (back, losses) = document_into_layout(&document).unwrap();
    assert!(losses.iter().any(|loss| loss.code == "layout.import.page-geometry-assumed"));
    assert_eq!(back.pages.len(), 2);
    assert_eq!(back.stories.iter().map(|story| story.content.as_str()).collect::<Vec<_>>(), [doc.stories[0].content.as_str()]);
    assert!(matches!(back.pages[1].frames.as_slice(), [Frame::Image { .. }]));
}

#[test]
fn image_becomes_a_page_with_one_picture_frame() {
    use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioImageFrame, SemioImageSnapshot};
    let image = SemioImageSnapshot { width: 3, height: 2, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: vec![128; 24] }], ..SemioImageSnapshot::default() };
    let (doc, losses) = image_into_layout(&image).unwrap();
    assert!(losses.is_empty(), "{losses:?}");
    assert_eq!(sizes(&doc), [(3.0, 2.0)]);
    let bounds = doc.pages[0].frames[0].bounds();
    assert_eq!((bounds.x, bounds.y, bounds.width, bounds.height), (0.0, 0.0, 3.0, 2.0));
    assert_eq!((doc.links[0].width, doc.links[0].height), (3, 2));
}

#[test]
fn package_written_by_an_independent_zip_writer_imports_its_document() {
    use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
    use semio_s_artifact_stdio_zip::{schema::snapshot::ZipEntry, ZipSnapshot};
    use semio_s_artifact_stdio_zip_test_oracle::standards::v2_0::subsets::base::oracle_round_trip;
    let doc = witness();
    let mut archive = ZipSnapshot::default();
    let entry = |name: &str, data: String| ZipEntry { name: name.into(), data: data.into_bytes(), ..ZipEntry::default() };
    archive.entries.push(entry("document.json", semio_framework_pack_json::to_json_string(&doc)));
    archive.entries.push(entry("package-manifest.json", r#"{"schema":"layout.package-manifest/v1","document":"document.json","preflight":"preflight-report.json","links":[],"generatedAt":"2026-07-02T00:00:00Z"}"#.into()));
    let bytes = oracle_round_trip(&encode_zip(&archive).unwrap()).unwrap();
    let imported = import_document("zip", &bytes, "Package", &mut |_| true).unwrap();
    let LayoutImportSourcePlan::Document { document, .. } = imported.value else { panic!("document") };
    assert_eq!(document, doc);
}

#[test]
fn json_edge_is_exact_for_an_independent_reader() {
    let doc = witness();
    let written = export_document("json", &doc, &mut |_| true).unwrap().value;
    let read: serde_json::Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(read["pages"].as_array().unwrap().len(), 2);
    assert_eq!(read["stories"][0]["content"].as_str(), Some(doc.stories[0].content.as_str()));
    let imported = import_document("json", &written, "Layout", &mut |_| true).unwrap();
    let LayoutImportSourcePlan::Document { document, .. } = imported.value else { panic!("document") };
    assert_eq!(document, doc);
}

#[test]
fn presentation_keeps_one_slide_per_page_at_its_positions() {
    use semio_s_artifact_stdio_semio_presentation::schema::snapshot::SlideShape;
    let (presentation, losses) = layout_into_presentation(&witness()).unwrap();
    assert_eq!(presentation.slides.len(), 2);
    assert!(losses.iter().any(|loss| loss.code == "layout.export.page-geometry"));
    let [SlideShape::TextBox { frame, .. }] = presentation.slides[0].shapes.as_slice() else { panic!("text box") };
    assert_eq!((frame.origin.x, frame.origin.y, frame.width, frame.height), (72.0, 200.0, 300.0, 90.0));
}

#[test]
fn entries_match_the_neutral_descriptor_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).unwrap();
    let dialect = |value: semio_framework_artifact_reference::Dialect| serde_json::json!({ "artifactKind": value.artifact_kind, "standard": value.standard.0, "subset": value.subset.0 });
    let entries: Vec<_> = routes::entries().iter().map(|entry| serde_json::json!({ "from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some() })).collect();
    assert_eq!(serde_json::json!(entries), fixture["entries"]);
    for pair in fixture["unsupportedPairs"].as_array().unwrap() {
        assert!(!entries.iter().any(|entry| entry["from"] == pair["from"] && entry["into"] == pair["into"]));
    }
}
