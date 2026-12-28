//! 📏️ The canvas records of the measure lines, one line and one upright label each, and their boxes, held until the
//! hovered layer, the selection or the revision changes.

use super::{overlay_record, DRAWING_OVERLAY_GUIDE_STROKE};
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::pair_distances::measured;
use semio_s_artifact_draw_drawing_editor_interaction::terminology::layer_display_name;
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;
use semio_s_artifact_draw_drawing_geometry::measure_labels::MeasureLine;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;
use std::cell::RefCell;

/// 🔤️ Screen size of a length label.
const LABEL_PIXELS: f64 = 12.0;

/// 📦️ The layer a measure names and its two boxes `[left, top, right, bottom]`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Measured {
    pub name: String,
    pub boxes: [[f64; 4]; 2],
}

/// 🔑️ Document, revision, selection, hovered layer and the localized name of the kind of name shown.
type Key = (String, u32, Vec<String>, Option<String>, String);

thread_local! {
    static HELD: RefCell<Option<(Key, Option<Measured>)>> = const { RefCell::new(None) };
}

/// 🗃️ [`measured`] with the exact glyph rectangles of `scene`, walking the document once per key.
pub(super) fn measured_once(document: &DrawingSnapshot, revision: u32, scene: &PreparedScene, selection: &[String], hovered: Option<&str>, labels: &DrawingPlayLabels) -> Option<Measured> {
    let key: Key = (document.id.to_string_owner(), revision, selection.to_vec(), hovered.map(str::to_string), labels.measure_distance.as_str().to_string());
    if let Some(found) = HELD.with(|held| held.borrow().as_ref().filter(|(held, _)| *held == key).map(|(_, found)| found.clone())) {
        return found;
    }
    let texts = semio_s_artifact_draw_drawing_scene::view::text_rectangles(&scene.plan);
    let found = measured(document, selection, hovered, &texts).map(|(layer, boxes)| Measured { name: layer_display_name(layer, labels).chars().take(64).collect(), boxes });
    HELD.with(|held| *held.borrow_mut() = Some((key, found.clone())));
    found
}

/// 📏️ Records of the measure `lines` at `zoom` screen pixels per document unit.
pub(super) fn measure_records(lines: &[MeasureLine], zoom: f64) -> Vec<DslValue> {
    let zoom = zoom.max(1e-6);
    lines
        .iter()
        .enumerate()
        .flat_map(|(index, line)| {
            let segments = vec![PathSegment::Move { to: line.from }, PathSegment::Line { to: line.to }];
            let color = semio_framework_value::ToValue::to_value(&DRAWING_OVERLAY_GUIDE_STROKE.to_vec());
            let label = DslValue::object([
                ("id".to_string(), DslValue::String(format!("overlay:measure:{index}:label"))),
                ("role".to_string(), DslValue::String("overlay".to_string())),
                ("transform".to_string(), semio_framework_value::ToValue::to_value(&line.transform.to_vec())),
                ("segments".to_string(), DslValue::Array(Vec::new())),
                ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), color)])),
                ("opacity".to_string(), DslValue::float(1.0)),
                ("blendMode".to_string(), DslValue::String("normal".to_string())),
                ("visible".to_string(), DslValue::Bool(true)),
                ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(line.label.clone())), ("size".to_string(), DslValue::float(LABEL_PIXELS / zoom)), ("fontFamily".to_string(), DslValue::String(semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta.catalog_family().to_string()))])),
            ]);
            [overlay_record(&format!("overlay:measure:{index}"), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, None, DRAWING_OVERLAY_GUIDE_STROKE, 1.0 / zoom), label]
        })
        .collect()
}
