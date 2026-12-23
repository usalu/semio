//! 🫧️ The overlay of the authoring tools: a window transient's preview turned into canvas records painted over the plan or section. Marks arrive in model metres (`x`, `y` or
//! section `u`, `v`) and leave in the window's mirrored logical space; sizes that must stay legible at any zoom (markers, handles, labels) are scaled by the metres one pixel spans.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::P;
use crate::editor::bim::gestures::select;
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Preview, Shape, Style};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_entities::editor::bim::entities::components::placeable;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{gesture_record, path, path_record, text_record, Colour, Ink, Medium, Paint};
use semio_plugin::DslValue;
use std::f64::consts::TAU;

/// 🎨️ The colours of the marks on one medium.
struct Palette {
    accent: Colour,
    warning: Colour,
    snap: Colour,
    guide: Colour,
    handle: Colour,
    text: Colour,
}

const SCREEN: Palette = Palette { accent: Colour::Ink(Ink::Accent, 1.0), warning: Colour::Ink(Ink::Warning, 1.0), snap: Colour::Ink(Ink::Success, 1.0), guide: Colour::Ink(Ink::Muted, 1.0), handle: Colour::Ink(Ink::Surface, 1.0), text: Colour::Ink(Ink::Foreground, 1.0) };
const PAPER: Palette = Palette {
    accent: Colour::Literal([0.1, 0.45, 0.95, 1.0]),
    warning: Colour::Literal([0.9, 0.2, 0.2, 1.0]),
    snap: Colour::Literal([0.95, 0.5, 0.1, 1.0]),
    guide: Colour::Literal([0.3, 0.32, 0.38, 0.75]),
    handle: Colour::Literal([1.0, 1.0, 1.0, 1.0]),
    text: Colour::Literal([0.12, 0.14, 0.2, 1.0]),
};

fn palette(medium: Medium) -> &'static Palette {
    match medium {
        Medium::Screen => &SCREEN,
        Medium::Paper => &PAPER,
    }
}

/// 🔘️ The radius of a handle dot and the half-size of a snap marker, in pixels.
const MARKER_PIXELS: f64 = 5.0;
/// 🔤️ The height of a label, in pixels.
const LABEL_PIXELS: f64 = 12.0;
/// 🖊️ The stroke of a mark, in pixels.
const STROKE_PIXELS: f64 = 1.5;

fn flip(p: P) -> [f64; 2] {
    [p[0], -p[1]]
}

fn paint(style: Style, closed: bool, per_pixel: f64, palette: &Palette) -> Paint {
    let width = STROKE_PIXELS * per_pixel;
    let Palette { accent, warning, snap, guide, handle, .. } = *palette;
    match style {
        Style::Ghost => Paint { fill: closed.then(|| accent.alpha(0.14)), stroke: Some((accent, width)), dash: None },
        Style::Guide => Paint { fill: None, stroke: Some((guide, width * 0.7)), dash: Some([6.0 * per_pixel, 4.0 * per_pixel]) },
        Style::Snap => Paint { fill: None, stroke: Some((snap, width)), dash: None },
        Style::Handle => Paint { fill: Some(handle), stroke: Some((accent, width)), dash: None },
        Style::Warning => Paint { fill: closed.then(|| warning.alpha(0.2)), stroke: Some((warning, width)), dash: None },
        Style::Selection => Paint { fill: closed.then(|| accent.alpha(0.08)), stroke: Some((accent, width * 0.8)), dash: Some([5.0 * per_pixel, 3.0 * per_pixel]) },
    }
}

fn disc(centre: P, radius: f64) -> Vec<P> {
    (0..12).map(|step| [centre[0] + radius * (TAU * f64::from(step) / 12.0).cos(), centre[1] + radius * (TAU * f64::from(step) / 12.0).sin()]).collect()
}

pub fn marker(kind: &str, at: P, size: f64) -> Vec<DslValue> {
    let [x, y] = at;
    match kind {
        "endpoint" => path(&[[x - size, y - size], [x + size, y - size], [x + size, y + size], [x - size, y + size]], true),
        "midpoint" => path(&[[x - size, y + size], [x + size, y + size], [x, y - size]], true),
        "intersection" => [path(&[[x - size, y - size], [x + size, y + size]], false), path(&[[x - size, y + size], [x + size, y - size]], false)].concat(),
        "grid" | "edge" | "face" => path(&[[x, y - size], [x + size, y], [x, y + size], [x - size, y]], true),
        "opening" => [path(&[[x - size, y - size], [x - size, y + size]], false), path(&[[x + size, y - size], [x + size, y + size]], false), path(&[[x - size, y], [x + size, y]], false)].concat(),
        "perpendicular" => [path(&[[x - size, y - size], [x - size, y + size], [x + size, y + size]], false), path(&[[x - size, y], [x, y], [x, y + size]], false)].concat(),
        "extension" => [path(&[[x - size, y], [x - size * 0.4, y]], false), path(&[[x - size * 0.2, y], [x + size * 0.4, y]], false), path(&[[x + size * 0.6, y], [x + size, y]], false)].concat(),
        "underlay" => path(&[[x - size * 0.6, y - size], [x + size * 0.6, y - size], [x + size, y + size * 0.4], [x, y + size], [x - size, y + size * 0.4]], true),
        "orthogonal" => [path(&[[x - size, y], [x + size, y]], false), path(&[[x, y - size], [x, y + size]], false)].concat(),
        _ => Vec::new(),
    }
}

/// 🫧️ The canvas records of a preview on `medium`, `per_pixel` being the metres one pixel spans at the window's zoom.
pub fn records(preview: &Preview, per_pixel: f64, medium: Medium) -> Vec<DslValue> {
    let palette = palette(medium);
    let mut records = Vec::new();
    for (index, mark) in preview.marks.iter().enumerate() {
        let id = format!("preview:{index}");
        let corners: Vec<P> = mark.corners().into_iter().map(flip).collect();
        let size = MARKER_PIXELS * per_pixel;
        match (mark.shape, corners.first()) {
            (Shape::Path, Some(_)) if corners.len() >= 2 => records.push(path_record(&id, "overlay", path(&corners, mark.closed), paint(mark.style, mark.closed, per_pixel, palette))),
            (Shape::Dot, Some(centre)) => records.push(path_record(&id, "overlay", path(&disc(*centre, size), true), paint(mark.style, true, per_pixel, palette))),
            (Shape::Label, Some(at)) => records.push(text_record(&id, (at[0], at[1]), &mark.text, LABEL_PIXELS * per_pixel, palette.text)),
            (Shape::Snap, Some(at)) => {
                let segments = marker(&mark.text, *at, size);
                if !segments.is_empty() {
                    records.push(path_record(&id, "overlay", segments, paint(Style::Snap, false, per_pixel, palette)));
                }
            }
            _ => {}
        }
    }
    records
}

/// 🔤️ The canvas record that asks the window to show its entry field at the edited text, with that text selected.
fn text_edit_record(preview: &Preview, mirrored: bool) -> Option<DslValue> {
    let edit = preview.edit.as_ref()?;
    let (x, y) = (*edit.at.first()?, *edit.at.get(1)?);
    let entry = |key: &str, value: DslValue| (key.to_string(), value);
    let field = DslValue::object([entry("x", DslValue::float(x)), entry("y", DslValue::float(if mirrored { -y } else { y })), entry("text", DslValue::String(edit.text.clone())), entry("multiline", DslValue::Bool(edit.multiline)), entry("name", DslValue::String(edit.name.clone()))]);
    Some(DslValue::object([entry("id", DslValue::String("meta:text-edit".to_string())), entry("role", DslValue::String("meta".to_string())), entry("textEntry", field)]))
}

/// 📄️ The overlay of a sheet window: the scale handles of the selected viewports while the select utility is armed, then the preview of the gesture in progress. Marks arrive in paper millimetres, y downward, which is the canvas of the sheet.
pub fn sheet_records(layout: Option<&semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::SheetLayout>, selected: &[String], utility: &str, preview: &Preview, per_pixel: f64) -> Vec<DslValue> {
    let handles = match layout {
        Some(layout) if utility == semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY => semio_s_artifact_bim_model_coordination::editor::bim::gestures::viewports::handles(layout, selected),
        _ => Vec::new(),
    };
    let mirrored = handles.into_iter().chain(preview.marks.iter().cloned()).map(|mark| semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Mark { points: mark.points.chunks_exact(2).flat_map(|pair| [pair[0], -pair[1]]).collect(), ..mark }).collect();
    let mut records = records(&Preview::of(mirrored), per_pixel, Medium::Paper);
    records.extend(text_edit_record(preview, false));
    records.extend(gesture_record(preview.running, preview.running));
    records
}

/// 🗺️ The overlay of a plan window: the live handles of the one selected wall while the select utility is armed, then the preview of the gesture in progress.
pub fn plan_records(snapshot: &ModelSnapshot, selected: &[String], utility: &str, preview: &Preview, per_pixel: f64) -> Vec<DslValue> {
    let handles = if utility == semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY { select::plan_marks(snapshot, selected) } else { Vec::new() };
    let mut records = records(&Preview::of(handles.into_iter().chain(preview.marks.iter().cloned()).collect()), per_pixel, Medium::Screen);
    records.extend(text_edit_record(preview, true));
    records.extend(gesture_record(preview.running, tab_cycles(snapshot, selected, utility, preview)));
    records
}

/// ⇥️ Whether Tab has a target now: a gesture runs, the select utility holds one opening (its two end distances), or an armed tool has something to cycle before its first click (the end distances of a new opening, several component
/// families, the sections of a route). Reads the snapshot, the selection and the window's preview, never the inference.
pub fn tab_cycles(snapshot: &ModelSnapshot, selected: &[String], utility: &str, preview: &Preview) -> bool {
    preview.running
        || match utility {
            semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY => select::selected_opening(snapshot, selected).is_some(),
            "window" | "door" | "opening" => !snapshot.walls.is_empty(),
            "component" => placeable(snapshot).len() > 1,
            "route" => true,
            _ => false,
        }
}

/// 🏛️ The base and top handles of the one selected column in a section window, drawn after [`section_records`].
pub fn section_column_records(snapshot: &ModelSnapshot, inference: &ModelInference, selected: &[String], start: P, end: P, utility: &str, per_pixel: f64) -> Vec<DslValue> {
    let handles = if utility == semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY { select::column_marks(snapshot, inference, selected, start, end) } else { Vec::new() };
    records(&Preview::of(handles), per_pixel, Medium::Screen)
}

/// 📐️ The overlay of a section window: the storey top handles while the select utility is armed, then the preview of the gesture in progress.
pub fn section_records(inference: &ModelInference, start: P, end: P, utility: &str, preview: &Preview, per_pixel: f64) -> Vec<DslValue> {
    let handles = if utility == semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY { select::section_marks(inference, start, end) } else { Vec::new() };
    let mut records = records(&Preview::of(handles.into_iter().chain(preview.marks.iter().cloned()).collect()), per_pixel, Medium::Screen);
    records.extend(text_edit_record(preview, true));
    records.extend(gesture_record(preview.running, preview.running));
    records
}


