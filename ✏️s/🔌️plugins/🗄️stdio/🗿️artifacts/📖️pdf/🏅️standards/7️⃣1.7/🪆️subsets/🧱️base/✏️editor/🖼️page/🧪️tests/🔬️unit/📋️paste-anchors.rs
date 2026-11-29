//! 📍 PDF rectangle placement for every clipboard anchor.

use crate::editor::page::{clipboard, object_topology, objects, ObjectKind, OBJECT_DOMAIN};
use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf, mutation_bridge::apply_pdf_mutation};
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfOp, PdfPage, PdfSnapshot};
use semio_plugin::kernel::{ClipboardError, PasteAnchor, PastePlacement};

#[test]
fn clipboard_places_multiple_rectangles_at_each_anchor() {
    let mut page = PdfPage::new(200.0, 300.0);
    page.content = vec![
        PdfOp::SetFillRgb { r: 0.2, g: 0.3, b: 0.4 },
        PdfOp::Rectangle { x: 10.0, y: 20.0, width: 30.0, height: 40.0 },
        PdfOp::Fill,
        PdfOp::Rectangle { x: 5.0, y: 100.0, width: 20.0, height: 10.0 },
        PdfOp::Fill,
    ].into();
    let mut source = PdfSnapshot::default();
    source.pages.push(page);
    let topology = object_topology(&source);
    let ids: Vec<_> = topology.domains[OBJECT_DOMAIN].ordered.iter().map(|node| node.id.clone()).collect();
    assert_eq!(ids, ["p0:paper", "p0:v0", "p0:v1"]);
    let fragment = clipboard::copy(&source, &ids, "pdf").unwrap();
    assert!(matches!(clipboard::copy(&source, &ids[..1], "pdf"), Err(ClipboardError::EmptySelection)));
    assert!(matches!(clipboard::cut(&source, &ids[..1]), Err(ClipboardError::EmptySelection)));
    let mut invalid_ids = ids.clone();
    invalid_ids.push("p1:paper".into());
    assert!(clipboard::copy(&source, &invalid_ids, "pdf").is_err());
    assert!(clipboard::cut(&source, &invalid_ids).is_err());
    let mut cut = source.clone();
    for mutation in clipboard::cut(&source, &ids).unwrap() {
        apply_pdf_mutation(&mut cut, &mutation);
    }
    assert!(objects(&cut).is_empty());
    let cases = [
        ("original", PasteAnchor::Original, [120.0, 160.0]),
        ("centroid", PasteAnchor::Centroid, [110.0, 107.5]),
        ("middle", PasteAnchor::Middle, [107.5, 115.0]),
        ("bottom-left", PasteAnchor::BottomLeft, [125.0, 160.0]),
        ("bottom-right", PasteAnchor::BottomRight, [90.0, 160.0]),
        ("top-left", PasteAnchor::TopLeft, [125.0, 70.0]),
        ("top-right", PasteAnchor::TopRight, [90.0, 70.0]),
    ];
    for (name, anchor, [x, y]) in cases {
        let mut target = source.clone();
        let placement = PastePlacement { anchor, position: Some([120.0, 160.0, 0.0]) };
        for mutation in clipboard::paste(&target, &fragment, &placement).unwrap() {
            apply_pdf_mutation(&mut target, &mutation);
        }
        let bytes = encode_pdf(&target).unwrap();
        let reopened = decode_pdf(&bytes).unwrap();
        let painted: Vec<_> = objects(&reopened).into_iter()
            .filter(|object| object.kind == ObjectKind::Vector)
            .map(|object| [object.x, object.y, object.width, object.height]).collect();
        assert_eq!(painted, [
            [10.0, 20.0, 30.0, 40.0], [5.0, 100.0, 20.0, 10.0],
            [x, y, 30.0, 40.0], [x - 5.0, y + 80.0, 20.0, 10.0],
        ], "{name}");
        if let Some(directory) = std::env::var_os("SEMIO_PDF_CLIPBOARD_ANCHOR_DIR") {
            std::fs::write(std::path::PathBuf::from(directory).join(format!("{name}.pdf")), bytes).unwrap();
        }
    }
}
