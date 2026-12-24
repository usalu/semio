//! 👥️ What layout presence publishes, accepts from a peer and paints.

use super::*;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;

fn presence(page_id: &str, ghosts: &[f64]) -> LayoutPresence {
    LayoutPresence { page_id: page_id.into(), ghosts: ghosts.to_vec() }
}

#[test]
fn a_running_drag_is_throttled_and_only_changes_are_published() {
    let at = |x: f64| presence("page-1", &[x, 0.0, 10.0, 10.0, 0.0]);
    assert!(share(7, presence("page-1", &[]), 1_000).is_some(), "the page is told once");
    assert!(share(7, presence("page-1", &[]), 2_000).is_none(), "nothing changed");
    assert!(share(7, at(1.0), 2_001).is_some(), "a drag starts at once");
    assert!(share(7, at(2.0), 2_050).is_none(), "too soon");
    assert!(share(7, at(3.0), 2_101).is_some());
    assert!(share(7, presence("page-1", &[]), 2_102).is_some(), "the end is never held back");
    assert!(share(7, presence("page-2", &[]), 2_103).is_some(), "a page turn is never held back");
}

#[test]
fn malformed_foreign_and_oversized_presence_is_no_presence() {
    assert_eq!(decode(br#"{"pageId":"page-1","ghosts":[1,2,3,4,0]}"#), Some(presence("page-1", &[1.0, 2.0, 3.0, 4.0, 0.0])));
    let oversized = format!(r#"{{"pageId":"{}"}}"#, "x".repeat(4_096));
    for pack in [&b""[..], b"{}", b"\xff", b"[1]", br#"{"pageId":"page-1","ghosts":[1,2]}"#, br#"{"pageId":7}"#, oversized.as_bytes()] {
        assert_eq!(decode(pack), None, "{}", String::from_utf8_lossy(pack));
    }
}

#[test]
fn peers_paint_on_the_page_they_are_on_with_a_name_in_the_local_language() {
    let document = default_document();
    let peer = LayoutPeer { color: 1, name: None, selected: vec!["frame-1".into(), "gone".into()], presence: Some(presence("page-1", &[5.0, 6.0, 40.0, 40.0, 0.0])) };
    let ids = |layers: &[Value]| layers.iter().map(|layer| layer["id"].as_str().unwrap_or_default().to_string()).collect::<Vec<_>>();
    let shown = peer_layers(&document.pages[0], 2.0, std::slice::from_ref(&peer), semio_plugin::Locale::De);
    assert_eq!(ids(&shown), ["layout.peer.0.selection.frame-1", "layout.peer.0.drag.0", "layout.peer.0.name"]);
    assert_eq!(shown[2]["text"]["content"], "Gast 1");
    assert_eq!(peer_layers(&document.pages[0], 2.0, std::slice::from_ref(&peer), semio_plugin::Locale::En)[2]["text"]["content"], "Guest 1");
    assert!(peer_layers(&document.pages[1], 2.0, &[peer], semio_plugin::Locale::En).is_empty(), "another page shows nothing of this peer");
}
