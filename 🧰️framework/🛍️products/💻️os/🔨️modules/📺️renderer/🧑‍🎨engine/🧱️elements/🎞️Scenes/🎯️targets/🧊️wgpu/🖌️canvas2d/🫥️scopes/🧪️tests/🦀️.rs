use super::*;

fn contract() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../../../📐️Canvas2dHost/🧪️tests/🧫️fixtures/🫥️scope-composition/🔣️.json")).unwrap()
}

fn canvas() -> Rect {
    Rect { x: 0.0, y: 0.0, w: 32.0, h: 32.0 }
}

fn layers(value: &serde_json::Value) -> Vec<CanvasLayer> {
    serde_json::from_value(value.clone()).unwrap()
}

fn outline(steps: &[CanvasScopeStep]) -> String {
    let mut out = String::new();
    for step in steps {
        let separate = !(out.is_empty() || out.ends_with('['));
        match step {
            CanvasScopeStep::Begin { opacity, blend, effect, .. } => {
                if separate {
                    out.push(' ');
                }
                out.push_str(&format!("{blend:?}:{opacity}{}[", if effect.is_some() { "+effect" } else { "" }));
            }
            CanvasScopeStep::Layer { index, .. } => {
                if separate {
                    out.push(' ');
                }
                out.push_str(&index.to_string());
            }
            CanvasScopeStep::End => out.push(']'),
        }
    }
    out
}

#[test]
fn only_the_groups_that_need_one_get_a_scope_in_paint_order() {
    for row in contract()["cases"].as_array().unwrap() {
        let plan = plan_canvas_scopes(&layers(&row["layers"]), &Affine::node(None), 1.0, canvas(), 0);
        assert_eq!(outline(&plan.steps), row["outline"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn an_opaque_clipping_mask_stays_an_outline_clip() {
    let fixture = contract();
    let clip = fixture["cases"].as_array().unwrap().iter().find(|row| row["name"] == "an opaque clipping mask is an outline clip").unwrap();
    let plan = plan_canvas_scopes(&layers(&clip["layers"]), &Affine::node(None), 1.0, canvas(), 0);
    assert_eq!(plan.hard_masks.iter().map(String::as_str).collect::<Vec<_>>(), ["g"]);
}

#[test]
fn a_filtered_scope_keeps_its_revision_while_only_the_view_or_another_record_changes() {
    let fixture = contract();
    let shadow = fixture["cases"].as_array().unwrap().iter().find(|row| row["name"] == "a drop shadow lies under its content").unwrap();
    let revision = |value: &serde_json::Value, pan: [f64; 2]| {
        let camera = Affine::node(Some(&[1.0, 0.0, 0.0, 1.0, pan[0], pan[1]]));
        plan_canvas_scopes(&layers(value), &camera, 1.0, canvas(), 0)
            .steps
            .iter()
            .find_map(|step| match step {
                CanvasScopeStep::Begin { effect: Some(_), revision, .. } => Some(*revision),
                _ => None,
            })
            .expect("the shadow keeps a scope")
    };
    let base = revision(&shadow["layers"], [0.0, 0.0]);
    assert_ne!(base, 0);
    assert_eq!(revision(&shadow["layers"], [3.25, 1.5]), base);
    let mut elsewhere = shadow["layers"].clone();
    elsewhere[0]["fill"]["color"] = serde_json::json!([0.0, 1.0, 0.0, 1.0]);
    assert_eq!(revision(&elsewhere, [0.0, 0.0]), base);
    let mut inside = shadow["layers"].clone();
    inside[1]["fill"]["color"] = serde_json::json!([0.0, 1.0, 0.0, 1.0]);
    assert_ne!(revision(&inside, [0.0, 0.0]), base);
}

#[test]
fn a_zoom_settles_after_a_rest() {
    assert!(!canvas_zoom_settling("settle", 1.0, 1.0));
    assert!(canvas_zoom_settling("settle", 2.0, 1.01));
    assert!(canvas_zoom_settling("settle", 2.0, 1.1));
    assert!(!canvas_zoom_settling("settle", 2.0, 1.2));
}
