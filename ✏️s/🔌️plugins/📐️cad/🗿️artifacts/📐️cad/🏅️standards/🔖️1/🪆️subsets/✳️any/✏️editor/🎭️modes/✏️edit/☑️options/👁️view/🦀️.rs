//! 👁️ Edit-mode window options — the display mode, section plane and pick filter of one world window.

use semio_s_artifact_cad_cad_config::{CadWindowView, CAD_DISPLAY_MODES, CAD_GRID_STEPS, CAD_PICK_FILTERS, CAD_SECTION_AXES, CAD_SNAP_KINDS};
use semio_s_artifact_cad_cad_kit::cad_window_action;
use semio_framework_value::DslValue;
use semio_plugin::WindowMeasure;

fn argument(key: &str, value: &str) -> Option<DslValue> {
    Some(DslValue::object([(key.to_string(), DslValue::String(value.to_string()))]))
}

fn word(value: &str, is_de: bool) -> &'static str {
    let (english, german) = match value {
        "shaded" => ("Shaded", "Schattiert"),
        "shadedEdges" => ("Shaded with edges", "Schattiert mit Kanten"),
        "wireframe" => ("Wireframe", "Drahtgitter"),
        "xray" => ("X-ray", "Röntgen"),
        "all" => ("All", "Alles"),
        "object" => ("Objects", "Objekte"),
        "face" => ("Faces", "Flächen"),
        "edge" => ("Edges", "Kanten"),
        "vertex" => ("Vertices", "Eckpunkte"),
        "endpoint" => ("Endpoint", "Endpunkt"),
        "intersection" => ("Intersection", "Schnittpunkt"),
        "midpoint" => ("Midpoint", "Mittelpunkt"),
        "center" => ("Centre", "Zentrum"),
        "quadrant" => ("Quadrant", "Quadrant"),
        "perpendicular" => ("Perpendicular", "Lotpunkt"),
        "tangent" => ("Tangent", "Tangentenpunkt"),
        "nearest" => ("Nearest on curve", "Nächster Kurvenpunkt"),
        "grid" => ("Grid", "Raster"),
        "x" => ("Cut along X", "Schnitt entlang X"),
        "y" => ("Cut along Y", "Schnitt entlang Y"),
        "z" => ("Cut along Z", "Schnitt entlang Z"),
        _ => ("No section", "Kein Schnitt"),
    };
    if is_de { german } else { english }
}

fn toggle(id: String, icon: &str, label: &str, pressed: bool, action: &str, key: &str, value: &str) -> WindowMeasure {
    WindowMeasure::Toggle { id, icon_id: icon.into(), label: Some(label.into()), pressed, text: None, on_change: cad_window_action(action, argument(key, value)) }
}

fn group(id: &str, label: &str, children: Vec<WindowMeasure>) -> WindowMeasure {
    WindowMeasure::Group { id: id.into(), label: label.into(), default_open: Some(true), active_utility_id: None, value: None, min: None, max: None, step: None, ready: None, loading: None, waiting: None, on_change: None, children }
}

/// 🎨️ The display-mode choice.
pub fn display(view: &CadWindowView, is_de: bool) -> WindowMeasure {
    let children = CAD_DISPLAY_MODES.iter().map(|mode| toggle(format!("cad-view-display-{mode}"), "box", word(mode, is_de), view.display_mode == *mode, "setDisplayMode", "mode", mode)).collect();
    group("cad-view-display", if is_de { "Darstellung" } else { "Display" }, children)
}

/// ✂️ The section plane: its axis, its side and, while it cuts, its position.
pub fn section(view: &CadWindowView, is_de: bool) -> WindowMeasure {
    let mut children: Vec<WindowMeasure> = CAD_SECTION_AXES.iter().map(|axis| toggle(format!("cad-view-section-{axis}"), "scissors", word(axis, is_de), view.section_axis == *axis, "setSectionPlane", "mode", axis)).collect();
    if view.section_axis != "off" {
        children.push(toggle("cad-view-section-flip".into(), "rotate-cw", if is_de { "Seite wechseln" } else { "Flip side" }, view.section_flipped, "setSectionPlane", "mode", "flip"));
        children.push(WindowMeasure::Slider {
            id: "cad-view-section-offset".into(),
            label: Some(if is_de { "Schnittposition" } else { "Section position" }.into()),
            value: view.section_offset,
            min: view.section_minimum,
            max: view.section_maximum,
            step: Some((view.section_maximum - view.section_minimum) / 200.0),
            ready: None,
            loading: None,
            waiting: None,
            disabled: None,
            on_change: cad_window_action("setSectionPlane", None),
        });
    }
    group("cad-view-section", if is_de { "Schnitt" } else { "Section" }, children)
}

/// 🫵️ The pick filter.
pub fn pick_filter(view: &CadWindowView, is_de: bool) -> WindowMeasure {
    let children = CAD_PICK_FILTERS.iter().map(|filter| toggle(format!("cad-view-pick-{filter}"), "mouse-pointer", word(filter, is_de), view.pick_filter == *filter, "setPickFilter", "filter", filter)).collect();
    group("cad-view-pick", if is_de { "Auswahlfilter" } else { "Pick filter" }, children)
}

/// 🧲️ Which object snaps the window's tools use. `edge` shares its word with the pick filter's.
pub fn snaps(view: &CadWindowView, is_de: bool) -> WindowMeasure {
    let children: Vec<_> = CAD_SNAP_KINDS.iter().map(|kind| toggle(format!("cad-view-snap-{kind}"), "magnet", word(kind, is_de), !view.snaps_off.iter().any(|off| off == kind), "setSnap", "kind", kind)).collect();
    group("cad-view-snap", if is_de { "Objektfang" } else { "Object snaps" }, children.into_iter().chain(grid_steps(view, is_de)).collect())
}

/// ▦ The grid spacing the window snaps to.
fn grid_steps(view: &CadWindowView, is_de: bool) -> impl Iterator<Item = WindowMeasure> + '_ {
    CAD_GRID_STEPS.iter().map(move |step| {
        let written = step.to_string();
        let label = format!("{} {} m", if is_de { "Raster" } else { "Grid" }, if is_de { written.replace('.', ",") } else { written.clone() });
        toggle(format!("cad-view-grid-{written}"), "magnet", &label, view.grid_step == *step, "setGridStep", "step", &written)
    })
}
