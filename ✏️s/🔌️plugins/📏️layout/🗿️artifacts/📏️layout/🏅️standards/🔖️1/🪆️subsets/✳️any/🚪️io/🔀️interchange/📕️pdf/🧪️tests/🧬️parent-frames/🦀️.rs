//! 🧬️ A PDF page shows its parent page's frames under its own, with the page's overrides.
use super::*;
use semio_s_artifact_layout_layout_model::{PageOverride, ParentPage};

fn bounds(x: f64) -> LayoutBounds { LayoutBounds { x, y: 20.0, width: 30.0, height: 40.0, rotation: 0.0 } }
fn rect(id: &str, layer: &str, x: f64) -> Frame { Frame::Rect { id: id.into(), layer_id: layer.into(), bounds: bounds(x), fill: Some([1.0, 0.0, 0.0, 1.0]), stroke: None, locked: None, visible: None } }
fn layer(id: &str, visible: bool, ids: &[&str]) -> Layer { Layer { id: id.into(), name: id.into(), visible, locked: false, object_ids: ids.iter().map(|id| id.to_string()).collect() } }

#[test]
fn parent_frames_export_under_page_frames_with_overrides() {
    let mut doc = document("Parent");
    let mut shown = page("page".into(), 200.0, 300.0);
    let own = shown.layer_ids[0].clone();
    shown.parent_page_id = Some("parent".into());
    shown.layers[0].object_ids.push("own".into());
    shown.frames.push(rect("own", &own, 100.0));
    shown.overrides = vec![
        PageOverride { object_id: "moved".into(), bounds: Some(bounds(50.0)), visible: None, locked: None },
        PageOverride { object_id: "hidden".into(), bounds: None, visible: Some(false), locked: None },
    ];
    doc.parent_pages.push(ParentPage {
        id: "parent".into(), name: "Parent".into(), width: 200.0, height: 300.0,
        layer_ids: vec!["on".into(), "off".into()],
        layers: vec![layer("on", true, &["moved", "hidden"]), layer("off", false, &["veiled"])],
        frames: vec![rect("moved", "on", 10.0), rect("hidden", "on", 60.0), rect("veiled", "off", 140.0)],
    });
    doc.pages.push(shown);
    finish_document(&mut doc);
    let output = export(&doc, &mut |_| true).unwrap();
    let plan = import(&output.value, "Parent", &mut |_| true, &mut Vec::new()).unwrap();
    let lefts: Vec<f64> = plan.value.pages[0].frames.iter().map(|frame| frame.bounds().x.round()).collect();
    assert_eq!(lefts, [50.0, 100.0]);
}
