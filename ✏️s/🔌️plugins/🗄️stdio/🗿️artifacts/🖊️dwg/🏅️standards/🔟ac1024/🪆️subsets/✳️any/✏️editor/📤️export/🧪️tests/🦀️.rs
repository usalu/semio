use super::*;
use semio_s_artifact_stdio_contract::apply_mutation;
use semio_s_artifact_stdio_dwg_edits::{create_aligned_dimension, create_hatch, create_text, DwgEditSpace, DwgEditVertex};
use semio_s_artifact_stdio_dwg_examples::examples::demo;
use semio_s_artifact_stdio_dwg_scene::DwgSpace;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

fn scene() -> DwgScene {
    let snapshot = demo::snapshot();
    DwgScene::build(&snapshot.drawing, &snapshot.header, DwgSpace::Model)
}

#[test]
fn the_png_is_a_decodable_picture_with_ink_on_white() {
    let bytes = png(&scene()).expect("png");
    let image = semio_framework_pixels::decode_png(&bytes).expect("decodes");
    assert_eq!(image.width.max(image.height), 2048);
    let dark = image.pixels.chunks_exact(4).filter(|p| p[..3] != [255, 255, 255]).count();
    assert!(dark > 100 && dark < image.pixels.len() / 8, "{dark}");
}

#[test]
fn the_pdf_offsets_point_at_their_objects() {
    let bytes = pdf(&scene()).expect("pdf");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.5") && text.ends_with("%%EOF\n"));
    let table: usize = text.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
    assert!(bytes[table..].starts_with(b"xref\n0 5\n"));
    for (index, row) in String::from_utf8_lossy(&bytes[table..]).lines().skip(3).take(4).enumerate() {
        let at: usize = row.split_whitespace().next().unwrap().parse().unwrap();
        assert!(bytes[at..].starts_with(format!("{} 0 obj", index + 1).as_bytes()));
    }
}

const FIXTURE: &str = include_str!("../🧫️fixtures/📤️export/🔣️.json");

fn fixture() -> semio_framework_value::DslValue {
    let parsed = semio_framework_pack_json::parse_bytes(FIXTURE.as_bytes(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    semio_framework_pack_json::to_dsl_value(&parsed)
}

fn listed(value: &semio_framework_value::DslValue, key: &str) -> Vec<String> {
    value.get(key).and_then(|list| list.as_array()).expect("fixture list").iter().map(|entry| entry.as_str().expect("fixture text").to_string()).collect()
}

/// 🧾️ The group code and value pairs of an ASCII DXF.
fn pairs(text: &str) -> Vec<(u16, &str)> {
    let mut lines = text.lines();
    std::iter::from_fn(|| Some((lines.next()?.trim().parse().expect("group code"), lines.next().expect("group value")))).collect()
}

fn shown() -> (DwgSnapshot, DwgScene) {
    let mut snapshot = demo::snapshot();
    let square: Vec<DwgEditVertex> = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]].into_iter().map(|point| DwgEditVertex { point, bulge: 0.0 }).collect();
    let hatch = create_hatch(&snapshot.drawing, &snapshot.header, DwgEditSpace::Model, &[square], None).expect("hatch");
    for mutation in &hatch.mutations { apply_mutation(&mut snapshot, mutation); }
    let dimension = create_aligned_dimension(&snapshot.drawing, &snapshot.header, DwgEditSpace::Model, [0.0, 0.0], [10.0, 0.0], [5.0, -4.0]).expect("dimension");
    for mutation in &dimension.mutations { apply_mutation(&mut snapshot, mutation); }
    let text = fixture().get("text").and_then(|value| value.as_str()).expect("text").to_string();
    let label = create_text(&snapshot.drawing, &snapshot.header, DwgEditSpace::Model, [0.0, 20.0], 2.5, 0.0, &text).expect("text");
    for mutation in &label.mutations { apply_mutation(&mut snapshot, mutation); }
    let scene = DwgScene::build(&snapshot.drawing, &snapshot.header, DwgSpace::Model);
    (snapshot, scene)
}

#[test]
fn the_dxf_keeps_blocks_hatches_dimensions_and_unicode() {
    let (snapshot, scene) = shown();
    let text = dxf(&snapshot, &scene, 0);
    let pairs = pairs(&text);
    let expected = fixture();
    let sections: Vec<&str> = pairs.windows(2).filter(|pair| pair[0] == (0, "SECTION")).map(|pair| pair[1].1).collect();
    assert_eq!(sections, listed(&expected, "sections"));
    for kind in listed(&expected, "records") {
        assert!(pairs.iter().any(|&(code, value)| code == 0 && value == kind), "{kind}");
    }
    assert!(pairs.contains(&(1, "AC1021")));
    assert!(pairs.iter().any(|&(code, value)| code == 1 && value == expected.get("text").and_then(|value| value.as_str()).unwrap()));
    let names: Vec<&str> = pairs.windows(2).filter(|pair| pair[0] == (100, "AcDbBlockBegin")).map(|pair| pair[1].1).collect();
    for window in pairs.windows(2).filter(|pair| pair[0] == (100, "AcDbBlockReference")) {
        assert_eq!(window[1].0, 2);
    }
    for (index, &pair) in pairs.iter().enumerate() {
        if pair == (100, "AcDbBlockReference") || pair == (100, "AcDbDimension") {
            let name = pairs[index..].iter().find(|(code, _)| *code == 2).expect("block name").1;
            assert!(names.contains(&name), "{name}");
        }
    }
    let handles: Vec<&str> = pairs.iter().filter(|(code, _)| *code == 5 || *code == 105).map(|(_, value)| *value).skip(1).collect();
    assert_eq!(handles.len(), handles.iter().collect::<std::collections::HashSet<_>>().len());
}

#[test]
fn exported_text_is_outlines_of_every_character() {
    let (_, scene) = shown();
    let text = fixture().get("text").and_then(|value| value.as_str()).unwrap().to_string();
    let line = outline::shape(&text).expect("shapes");
    assert!(!line.missing && !line.segments.is_empty() && line.advance > 0.0);
    let pdf = pdf(&scene).expect("pdf");
    let mut marked = String::from("/ActualText <FEFF");
    for unit in text.encode_utf16() { marked.push_str(&format!("{unit:04X}")); }
    assert!(String::from_utf8_lossy(&pdf).contains(&marked));
}

#[test]
fn dashes_split_a_segment_and_an_empty_pattern_keeps_it_whole() {
    let line = [[0.0, 0.0], [10.0, 0.0]];
    assert_eq!(dashed(&line, &[]).len(), 1);
    assert_eq!(dashed(&line, &[2.0, 2.0]), vec![[[0.0, 0.0], [2.0, 0.0]], [[4.0, 0.0], [6.0, 0.0]], [[8.0, 0.0], [10.0, 0.0]]]);
}

#[test]
fn an_empty_drawing_exports_in_every_format() {
    let empty = DwgScene::default();
    assert!(png(&empty).is_ok());
    assert!(!pdf(&empty).expect("pdf").is_empty());
    assert!(dxf(&DwgSnapshot::default(), &empty, 0).contains("EOF"));
}

#[test]
fn an_export_in_slices_reports_progress_and_writes_the_same_file() {
    let snapshot = semio_s_artifact_stdio_dwg_examples::examples::demo::snapshot();
    let scene = crate::viewer::dwg_ac1024::canvas::scene(&snapshot, 0);
    for (kind, whole) in [(DwgExportKind::Png, png(&scene)), (DwgExportKind::Pdf, pdf(&scene))] {
        let mut job = DwgExportJob::new(kind);
        let mut steps = 0;
        let file = loop {
            if let std::task::Poll::Ready(file) = job.step(&scene, 1) { break file; }
            steps += 1;
            assert_eq!(job.progress(&scene), (steps, scene.items().len()));
        };
        assert_eq!(steps, scene.items().len());
        assert_eq!(file, whole);
    }
}
