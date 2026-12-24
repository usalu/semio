//! 📄️ BIM sheet window: one authored sheet on a `Canvas2d` surface in paper millimetres, y downward, at actual size: the paper, the frame, every viewport (the `view-linework` of its view mapped through the `sheet-layout` of the sheet), the captions,
//! the title block and the revision table, the selection outlined in the accent colour and the findings of the layout (a window beyond the frame, over the title block or on another window) outlined in red. Nothing here computes geometry: a sheet
//! without a layout paints nothing, and the position, the scale and the crop of a viewport are authored in the viewport, never in this window.

#[path = "🎚️config/🦀️.rs"]
pub mod config;

use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_interaction::editor::bim::modes::edit::windows::schedule::vocabulary;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::ScheduleCell;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ScheduleCategory, ScheduleColumn, ScheduleField, ScheduleKey};
use crate::editor::bim::kit::{canvas_surface_json, empty_record, meta_record, path, path_record, text_record, Paint, Colour, Medium};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_incremental_tests::standards::v1::subsets::any::io::export::sheets::ink::{sheet_marks, Mark, TitleLabels};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::{PaperRect, PlacedViewport, SheetLayout};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::DslValue;
use semio_plugin::InteractionRef;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = crate::editor::bim::utilities::window_kinds::SHEET;
pub const BODY_KEY: &str = "bim.edit.sheet";
const SURFACE_ID: &str = "bim.edit.sheet2d/sheet";
/// 🖼️ The air around the paper when the window frames a sheet, in pixels.
const FRAMING_PADDING: f64 = 32.0;
const PAPER: Colour = Colour::Literal([1.0, 1.0, 1.0, 1.0]);
const EDGE: Colour = Colour::Literal([0.55, 0.57, 0.62, 1.0]);
pub const INK: Colour = Colour::Literal([0.05, 0.05, 0.08, 1.0]);
const MUTED: Colour = Colour::Literal([0.27, 0.27, 0.3, 1.0]);
const ACCENT: Colour = Colour::Literal([0.1, 0.45, 0.95, 1.0]);
const WARNING: Colour = Colour::Literal([0.9, 0.2, 0.2, 1.0]);
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::bim::create_bim_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: crate::editor::bim::utilities::initial(),
        id: WINDOW_KIND_ID.into(),
        label: BimLabels::localized(|labels| labels.window_sheet),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "file-text".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: crate::editor::bim::utilities::for_window(WINDOW_KIND_ID),
        interactions: vec![InteractionRef::new(BIM_ELEMENT_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Sheet
/// 📄️ Every sheet of the model in print order: by number, then id.
pub fn sheets_in_order(snapshot: &ModelSnapshot) -> Vec<String> {
    semio_s_artifact_bim_model_sheets::standards::v1::subsets::any::io::export::sheets::ordered(snapshot)
}

/// 📄️ The sheet a sheet window shows: its configured one while it still exists, else the first one in print order; none when the model has no sheet.
pub fn active_sheet(snapshot: &ModelSnapshot, config: &config::BimSheetWindowConfig) -> Option<String> {
    if snapshot.sheets.contains_key(&config.sheet) {
        return Some(config.sheet.clone());
    }
    sheets_in_order(snapshot).into_iter().next()
}

/// 🗣️ The headings a sheet prints, in the language of `labels`.
pub fn title_labels(labels: &BimLabels) -> TitleLabels {
    let text = |value: semio_ui_locale::LabelText| value.as_str().to_string();
    let column = |field: ScheduleField| ScheduleColumn { key: ScheduleKey::Field { field }, heading: None, total: false };
    let headings = ScheduleField::ALL.iter().map(|field| (field.token().to_string(), vocabulary::heading(labels, &column(*field)))).collect();
    let kinds = ScheduleCategory::ALL.iter().map(|category| (ScheduleField::Kind, category.token()));
    let others = [(ScheduleField::Phase, "existing"), (ScheduleField::Phase, "new"), (ScheduleField::Phase, "demolished"), (ScheduleField::Phase, "temporary"), (ScheduleField::Swing, "left"), (ScheduleField::Swing, "right"), (ScheduleField::Leaves, "single"), (ScheduleField::Leaves, "double"), (ScheduleField::Surface, "floor"), (ScheduleField::Surface, "ceiling"), (ScheduleField::Surface, "wall")];
    let values = kinds.chain(others).map(|(field, token)| (format!("{}/{token}", field.token()), vocabulary::cell_text(labels, &ScheduleKey::Field { field }, &ScheduleCell::text(token)))).collect();
    TitleLabels {
        headings,
        values,
        total: text(labels.row_total),
        project: text(labels.sheet_project),
        number: text(labels.sheet_number),
        title: text(labels.sheet_title),
        scale: text(labels.sheet_scale),
        drawn_by: text(labels.sheet_drawn_by),
        checked_by: text(labels.sheet_checked_by),
        date: text(labels.sheet_date),
        revision: text(labels.sheet_revision),
        revision_mark: text(labels.sheet_rev_mark),
        revision_date: text(labels.sheet_rev_date),
        revision_description: text(labels.sheet_rev_description),
        revision_author: text(labels.sheet_rev_author),
    }
}

/// 🎯️ The corner of a window that scales its viewport: the bottom right.
pub fn handle_of(window: &PaperRect) -> [f64; 2] {
    [window.right(), window.bottom()]
}

/// 🖱️ The topmost viewport (schedules lie over the drawings, else the last one drawn) whose window holds the paper point `at`, grown by `tolerance` millimetres.
pub fn pick(layout: &SheetLayout, at: [f64; 2], tolerance: f64) -> Option<&PlacedViewport> {
    let (schedules, drawings): (Vec<_>, Vec<_>) = layout.viewports.iter().rev().partition(|placed| placed.table.is_some());
    schedules.into_iter().chain(drawings).find(|placed| at[0] >= placed.window.x - tolerance && at[0] <= placed.window.right() + tolerance && at[1] >= placed.window.y - tolerance && at[1] <= placed.window.bottom() + tolerance)
}
//#endregion 🔖️Sheet

//#region 🔖️Records
fn rect_points(rect: &PaperRect) -> [[f64; 2]; 4] {
    [[rect.x, rect.y], [rect.right(), rect.y], [rect.right(), rect.bottom()], [rect.x, rect.bottom()]]
}

fn outline(id: &str, rect: &PaperRect, colour: Colour, width: f64) -> DslValue {
    path_record(id, "overlay", path(&rect_points(rect), true), Paint { fill: None, stroke: Some((colour, width)), dash: None })
}

fn composed(inner: &DslValue, matrix: [f64; 6]) -> DslValue {
    let m = inner.get("transform").and_then(DslValue::as_array).map(|items| items.iter().filter_map(DslValue::as_f64).collect::<Vec<f64>>()).filter(|items| items.len() == 6).unwrap_or_else(|| vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    let [a, b, c, d, e, f] = matrix;
    DslValue::Array([a * m[0] + c * m[1], b * m[0] + d * m[1], a * m[2] + c * m[3], b * m[2] + d * m[3], a * m[4] + c * m[5] + e, b * m[4] + d * m[5] + f].iter().map(|value| DslValue::float(*value)).collect())
}

/// 🧭️ The records of a view's drawing moved into the window of its viewport: every record is renamed below the viewport and its transform composed with the map from view metres (canvas `(x, -y)`) to paper millimetres.
pub fn placed_records(records: Vec<DslValue>, placed: &PlacedViewport) -> Vec<DslValue> {
    let mm = placed.map.mm;
    let matrix = [mm, 0.0, 0.0, mm, placed.window.x - placed.map.min_x * mm, placed.window.y + placed.map.max_y * mm];
    records
        .into_iter()
        .map(|record| {
            let transform = composed(&record, matrix);
            let DslValue::Object(entries) = record else { return record };
            DslValue::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| {
                        if key == "transform" {
                            return (key, transform.clone());
                        }
                        let renamed = match (key == "id", &value) {
                            (true, DslValue::String(id)) => DslValue::String(format!("{}:{id}", placed.viewport)),
                            _ => value,
                        };
                        (key, renamed)
                    })
                    .collect(),
            )
        })
        .collect()
}

fn mark_record(index: usize, mark: &Mark) -> DslValue {
    match mark {
        Mark::Rect { class, rect, width } => path_record(&format!("ink:{class}:{index}"), "node", path(&rect_points(rect), true), Paint { fill: None, stroke: Some((INK, *width)), dash: None }),
        Mark::Line { class, from, to, width } => path_record(&format!("ink:{class}:{index}"), "node", path(&[[from.0, from.1], [to.0, to.1]], false), Paint { fill: None, stroke: Some((INK, *width)), dash: None }),
        Mark::Text { class, x, y, size, text, .. } => text_record(&format!("ink:{class}:{index}"), (*x, *y - *size), text, *size, if matches!(*class, "cell-label" | "revision-heading") { MUTED } else { INK }),
    }
}

/// 🎨️ The records of the sheet: the paper, the viewports (drawing, cut at the window of a cropped one), the marks, the outlines of the selected viewports and of the viewports with findings, then the utility meta record. A sheet that is not there is a text.
pub fn records(layout: Option<&SheetLayout>, inference: &ModelInference, selection: &[String], utility: &str, labels: &BimLabels) -> Vec<DslValue> {
    let mut records = vec![meta_record(utility)];
    let Some(layout) = layout else {
        records.push(empty_record(labels.empty_sheet.as_str(), Vec::new()));
        return records;
    };
    let paper = PaperRect { x: 0.0, y: 0.0, width: layout.width, height: layout.height };
    records.push(path_record("paper", "node", path(&rect_points(&paper), true), Paint { fill: Some(PAPER), stroke: Some((EDGE, 0.4)), dash: None }));
    for placed in &layout.viewports {
        let Some(drawing) = placed.drawn_view().and_then(|view| inference.view_linework.get(view)) else { continue };
        let (map, window) = (&placed.map, &placed.window);
        let cut = placed.cropped.then(|| semio_s_artifact_bim_model_plan_linework::render::plan::clipped(drawing.at(placed.scale), [map.min_x, map.max_y - window.height / map.mm, map.min_x + window.width / map.mm, map.max_y]));
        records.extend(placed_records(semio_s_artifact_bim_model_plan_linework::render::plan::layers(cut.as_ref().unwrap_or(drawing.at(placed.scale)), &[], Medium::Paper), placed));
    }
    let marks = sheet_marks(layout, &title_labels(labels));
    for (index, mark) in marks.frame.iter().chain(marks.schedules.iter().flat_map(|(_, marks)| marks)).chain(&marks.captions).chain(&marks.title_block).chain(&marks.revisions).enumerate() {
        records.push(mark_record(index, mark));
    }
    for finding in &layout.findings {
        for id in &finding.viewports {
            if let Some(placed) = layout.viewports.iter().find(|placed| &placed.viewport == id) {
                records.push(outline(&format!("finding:{id}"), &placed.window, WARNING, 0.5));
            }
        }
    }
    for placed in layout.viewports.iter().filter(|placed| selection.contains(&placed.viewport)) {
        records.push(outline(&format!("selected:{}", placed.viewport), &placed.window, ACCENT, 0.8));
    }
    records
}
//#endregion 🔖️Records

//#region 🔖️Render
/// 🎨️ Renders the sheet window.
#[allow(clippy::too_many_arguments)]
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSheetWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_over(snapshot, inference, config, selection, utility, revision, labels, locale, &[])
}

/// 🎨️ [`render`] with the records of the authoring overlay (the handles of the selected viewports, the gesture preview) painted last, over everything.
#[allow(clippy::too_many_arguments)]
pub fn render_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSheetWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale, overlay: &[DslValue]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    surface(snapshot, inference, config, revision, locale, layers_json(snapshot, inference, config, selection, utility, labels, overlay))
}

/// 🔍️ What the shown sheet is drawn from: its layout and the drawings of the views it places. An edit that changes neither draws the same sheet.
pub fn drawn(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSheetWindowConfig) -> (Option<SheetLayout>, Vec<Option<semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework>>) {
    let layout = active_sheet(snapshot, config).and_then(|id| inference.sheet_layouts.get(&id)).cloned();
    let drawings = layout.iter().flat_map(|layout| &layout.viewports).map(|placed| placed.drawn_view().and_then(|view| inference.view_linework.get(view)).cloned()).collect();
    (layout, drawings)
}

/// 🧾️ The layers lane of the shown sheet with the `overlay` records over it.
#[allow(clippy::too_many_arguments)]
pub fn layers_json(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSheetWindowConfig, selection: &[String], utility: &str, labels: &BimLabels, overlay: &[DslValue]) -> String {
    let layout = active_sheet(snapshot, config).and_then(|id| inference.sheet_layouts.get(&id));
    let mut records = records(layout, inference, selection, utility, labels);
    records.extend(overlay.iter().cloned());
    semio_framework_pack_json::to_json_string(&records)
}

/// 🪟️ Publishes the sheet window over its encoded layers, framed on the paper until the author has navigated.
pub fn surface(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSheetWindowConfig, revision: u32, locale: semio_plugin::Locale, layers_json: String) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let layout = active_sheet(snapshot, config).and_then(|id| inference.sheet_layouts.get(&id));
    let framing = layout.filter(|_| !config.framed).map(|layout| semio_plugin::Canvas2dFraming { revision, bounds: [0.0, 0.0, layout.width, layout.height], padding: FRAMING_PADDING });
    canvas_surface_json(SURFACE_ID, config.viewport, framing, layers_json, semio_plugin::surface_name(locale, "Sheet", "Blatt"))
}
//#endregion 🔖️Render


