//! 🧪️ A page of cards of all five kinds (shape, vector, image, text, model) exported to PNG, SVG, PDF, DXF, DWG and IDML.
//! `SEMIO_CARD_EXPORT` keeps the SVG, PDF and reference for the third-party renderer oracle in the ticket folder.

use semio_s_artifact_layout_layout_engine::scene::cards::{advance_exact, host::contract, DisplayCard};
use semio_s_artifact_layout_layout_engine_export::{export_document_pdf_headless_batch, export_document_png_headless_batch, export_document_svg_headless_batch, headless_batch_export, LayoutExportKind};
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};
use contract::drawing::placement;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use contract::{CardDrawing, CardNode};

fn document() -> LayoutSnapshot {
    let mut doc = default_document();
    let page = &mut doc.pages[0];
    (page.width, page.height, page.background_drawing, page.parent_page_id) = (260.0, 260.0, None, None);
    let layer = page.layers[0].id.clone();
    let pixels = (0..4096u32).flat_map(|index| { let (x, y) = ((index % 64) as u8 * 4, (index / 64) as u8 * 4); [x, y, 255 - x, 255] }).collect();
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 64, height: 64, pixels }).expect("png");
    doc.links[0].proxy_data_url = Some(format!("data:image/png;base64,{}", semio_s_artifact_layout_card_host::encode::base64(&png)));
    let link = doc.links[0].id.clone();
    let mut mesh = doc.links[0].clone();
    (mesh.id, mesh.path, mesh.proxy_data_url) = ("mesh".into(), "bracket.obj".into(), Some(format!("data:model/obj;base64,{}", semio_s_artifact_layout_card_host::encode::base64(include_bytes!("../../../../../../../../../🔨️modules/🃏️card/🧩️extensions/🧊️model/🧫️fixtures/bracket.obj")))));
    let mesh_id = mesh.id.clone();
    doc.links.push(mesh);
    let card = |id: &str, kind: &str, content: &str, [x, y, width, height, rotation]: [f64; 5], link_id: Option<&String>| Frame::Card { id: id.into(), layer_id: layer.clone(), bounds: LayoutBounds { x, y, width, height, rotation }, locked: None, visible: None, card_kind: kind.into(), content: content.into(), link_id: link_id.cloned() };
    doc.pages[0].frames = vec![
        card("plain", "shape", "{}", [10.0, 10.0, 90.0, 70.0, 0.0], None),
        card("star", "shape", r##"{"fill":"#ef444480","inset":0.5,"shape":"star","strokeWidth":0}"##, [60.0, 30.0, 90.0, 90.0, 0.0], None),
        card("dashed", "shape", r##"{"dash":6,"radius":20,"shape":"rectangle","strokeWidth":4}"##, [160.0, 20.0, 90.0, 60.0, 0.0], None),
        card("turned", "shape", "{}", [40.0, 130.0, 90.0, 40.0, 0.5], None),
        card("faded", "vector", r##"{"opacity":0.5,"source":"<svg xmlns='http://www.w3.org/2000/svg' width='60' height='40'><rect width='40' height='30' fill='#008000'/><rect x='20' y='10' width='40' height='30' fill='#000080'/></svg>"}"##, [100.0, 120.0, 60.0, 40.0, 0.0], None),
        card("picture", "image", r##"{"fit":"cover","radius":24}"##, [160.0, 110.0, 90.0, 70.0, 0.0], Some(&link)),
        card("words", "text", r##"{"fontSize":10,"markdown":"# Heading\n\nBody with **bold** and *italic* words."}"##, [10.0, 188.0, 120.0, 68.0, 0.0], None),
        card("wire", "model", r##"{"style":"lines","yaw":-40}"##, [135.0, 188.0, 60.0, 64.0, 0.0], Some(&mesh_id)),
        card("solid", "model", r##"{"style":"shaded","yaw":-40}"##, [198.0, 188.0, 60.0, 64.0, 0.0], Some(&mesh_id)),
    ];
    doc.pages[0].layers[0].object_ids = doc.pages[0].frames.iter().map(|frame| frame.id().to_owned()).collect();
    doc
}

fn reference(doc: &LayoutSnapshot) -> CardDrawing {
    let page = &doc.pages[0];
    let nodes = page.frames.iter().map(|frame| {
        let Frame::Card { id, bounds, card_kind, content, link_id, .. } = frame else { panic!("card") };
        let card = DisplayCard::new(doc, id, bounds, card_kind, content, link_id.as_deref());
        let finished = (0..65_536).find_map(|_| advance_exact(&card)).expect("drawn");
        assert!(!finished.refused, "{:?}", finished.issues);
        CardNode::Group { transform: placement(finished.drawing.size, bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation), clip: None, alpha: 1.0, children: finished.drawing.nodes.clone() }
    }).collect();
    CardDrawing { size: [page.width, page.height], nodes }
}

fn keep(name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("SEMIO_CARD_EXPORT") {
        std::fs::write(format!("{folder}/{name}"), bytes).expect("write oracle input");
    }
}

#[test]
fn png_export_matches_the_reference_rasterizer() {
    let doc = document();
    let png = export_document_png_headless_batch(&doc, &doc.pages[0].id).expect("png export");
    let image = semio_framework_pixels::decode_png(&png).expect("png");
    let expected = contract::laws::rasterize(&reference(&doc), 260);
    let actual: Vec<f32> = image.pixels.chunks_exact(4).flat_map(|pixel| { let alpha = f32::from(pixel[3]) / 255.0; [0, 1, 2].map(|channel| f32::from(pixel[channel]) / 255.0 * alpha + 1.0 - alpha) }).collect();
    keep("export.png", &png);
    let cards: Vec<String> = doc.pages[0].frames.iter().map(|frame| {
        let (Frame::Card { id, card_kind, .. }, bounds) = (frame, frame.bounds()) else { panic!("card") };
        let [left, top, right, bottom] = [bounds.x, bounds.y, bounds.x + bounds.width, bounds.y + bounds.height].map(|value| value as usize);
        let (mut sum, mut count) = (0.0, 0.0);
        for (y, x) in (top..bottom.min(image.height as usize)).flat_map(|y| (left..right.min(image.width as usize)).map(move |x| (y, x))) {
            let at = (y * image.width as usize + x) * 3;
            sum += actual[at..at + 3].iter().zip(&expected[at..at + 3]).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>();
            count += 3.0;
        }
        eprintln!("png card {id} ({card_kind}): mean difference {:.5}", sum / count);
        format!(r#"{{"id":"{id}","kind":"{card_kind}","box":[{left},{top},{right},{bottom}]}}"#)
    }).collect();
    keep("cards.json", format!("[{}]", cards.join(",")).as_bytes());
    keep("reference.png", &semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: image.width, height: image.height, pixels: expected.chunks_exact(3).flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 1.0].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)).collect() }).expect("reference png"));
    assert_eq!(actual.len(), expected.len());
    let difference = actual.iter().zip(&expected).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / expected.len() as f64;
    eprintln!("png page: mean difference {difference:.5}");
    assert!(difference < 0.015, "mean difference {difference}");
}

#[test]
fn svg_and_pdf_export_carry_cards_with_dashes_alpha_and_clips() {
    let doc = document();
    let svg = export_document_svg_headless_batch(&doc, &doc.pages[0].id).expect("svg export");
    for part in ["stroke-dasharray=\"6 6\"", "<g opacity=\"0.5\">", "clip-rule=\"nonzero\"", "<image "] {
        assert!(svg.contains(part), "{part}: {svg}");
    }
    assert_eq!(svg.matches("<g ").count(), svg.matches("</g>").count());
    let pdf = export_document_pdf_headless_batch(&doc, &doc.pages[0].id).expect("pdf export");
    let parsed = lopdf::Document::load_mem(&pdf).expect("a third-party reader opens the pdf");
    let content: Vec<u8> = parsed.get_pages().values().flat_map(|&page| parsed.get_page_content(page)).collect();
    let content = String::from_utf8_lossy(&content);
    for operator in ["[6 6] 0 d", "W n", " Do"] {
        assert!(content.contains(operator), "{operator}");
    }
    assert!(pdf.windows(16).any(|window| window == b"/S /Transparency"), "the faded card is one transparency group");
    assert!(content.contains("/Fm0 Do"), "{content}");
    keep("host.svg", svg.as_bytes());
    keep("host-outlined.svg", svg.as_bytes());
    keep("host.pdf", &pdf);
    keep("host-reference.svg", contract::laws::svg(&reference(&doc)).as_bytes());
}

fn exported(kind: LayoutExportKind, doc: &LayoutSnapshot) -> Vec<u8> {
    let data = headless_batch_export(kind, doc, None, None).expect("export").data;
    semio_s_artifact_layout_layout_engine_export_primitives::decode_base64(&data).unwrap_or_else(|_| data.into_bytes())
}

#[test]
fn dxf_export_carries_card_colours_widths_dashes_and_fills() {
    let dxf = String::from_utf8(exported(LayoutExportKind::Dxf, &document())).expect("ascii dxf");
    keep("export.dxf", dxf.as_bytes());
    let lines: Vec<&str> = dxf.lines().map(str::trim).collect();
    let codes: Vec<(&str, &str)> = lines.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect();
    let count = |code: &str, value: &str| codes.iter().filter(|pair| **pair == (code, value)).count();
    assert!(count("0", "POLYLINE") > 20, "every card and every dash is an entity");
    assert!(count("0", "SOLID") > 0, "filled quadrilaterals become solids");
    assert!(codes.iter().any(|(code, value)| *code == "62" && *value != "7"), "colours are carried");
    assert!(codes.iter().any(|(code, value)| *code == "40" && value.parse::<f64>().is_ok_and(|width| width > 0.0)), "widths are carried");
}

#[test]
fn dwg_and_idml_export_carry_cards() {
    let doc = document();
    let dwg = exported(LayoutExportKind::Dwg, &doc);
    assert!(dwg.starts_with(b"AC1024"));
    keep("export.dwg", &dwg);
    let decoded = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(&dwg).expect("own reader decodes the dwg");
    let (mut lines, mut faces, mut colours, mut widths) = (0, 0, std::collections::BTreeSet::new(), 0);
    for object in &decoded.drawing.objects {
        match object.body.as_ref() {
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::LwPolyline(line))) => {
                lines += 1;
                widths += usize::from(line.constant_width.is_some_and(|width| width > 0.0));
                colours.insert(line.common.color.index);
            }
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Face3d(face))) => {
                faces += 1;
                assert_eq!(face.invisible_edges, 15);
                colours.insert(face.common.color.index);
            }
            _ => {}
        }
    }
    let dxf = String::from_utf8(exported(LayoutExportKind::Dxf, &doc)).expect("ascii dxf");
    let entities = |name: &str| dxf.lines().map(str::trim).collect::<Vec<_>>().chunks_exact(2).filter(|pair| pair == &["0", name]).count();
    assert_eq!(faces, entities("SOLID"), "every dxf solid is a dwg face");
    assert!(lines > 20, "cards and dashes are polylines: {lines}");
    assert!(widths > 0 && colours.len() > 3, "widths {widths}, colours {colours:?}");
    let idml = exported(LayoutExportKind::Idml, &doc);
    let holds = |part: &[u8]| idml.windows(part.len()).filter(|window| *window == part).count();
    assert_eq!(holds(b"<Contents>iVBOR"), doc.pages[0].frames.len(), "every card is embedded as a png picture");
}

#[test]
fn dxf_fills_concave_outlines_and_holes_with_solids() {
    let mut doc = document();
    let path = "M0 0H60V40H40V10H20V40H0Z M5 15h10v10h-10z";
    let content = format!(r##"{{"source":"<svg xmlns='http://www.w3.org/2000/svg' width='60' height='40'><path fill-rule='evenodd' fill='#ff0000' d='{path}'/></svg>"}}"##);
    let Some(Frame::Card { card_kind, content: inner, bounds, .. }) = doc.pages[0].frames.iter_mut().find(|frame| frame.id() == "faded") else { panic!("vector card") };
    (*card_kind, *inner, bounds.width, bounds.height) = ("vector".into(), content, 60.0, 40.0);
    doc.pages[0].frames.retain(|frame| frame.id() == "faded");
    doc.pages[0].layers[0].object_ids = vec!["faded".into()];
    let dxf = String::from_utf8(exported(LayoutExportKind::Dxf, &doc)).expect("ascii dxf");
    let lines: Vec<&str> = dxf.lines().map(str::trim).collect();
    let (mut solids, mut inside): (Vec<std::collections::BTreeMap<u32, f64>>, bool) = (Vec::new(), false);
    for pair in lines.chunks_exact(2) {
        let code: u32 = pair[0].parse().expect("group code");
        if code == 0 {
            inside = pair[1] == "SOLID";
            if inside {
                solids.push(Default::default());
            }
        } else if inside && (10..24).contains(&code) {
            solids.last_mut().expect("solid").insert(code, pair[1].parse().expect("coordinate"));
        }
    }
    let area: f64 = solids.iter().map(|solid| {
        let corners = [0, 1, 3, 2].map(|corner| [solid[&(10 + corner)], solid[&(20 + corner)]]);
        corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs() * 0.5
    }).sum();
    let span = |code: u32| {
        let values = solids.iter().flat_map(|solid| (0..4).map(move |corner| solid[&(code + corner)]));
        values.clone().fold(f64::MIN, f64::max) - values.fold(f64::MAX, f64::min)
    };
    assert!((area / (span(10) * span(20)) - 1700.0 / 2400.0).abs() < 1e-3, "filled share {}", area / (span(10) * span(20)));
}
