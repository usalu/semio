//! 🔤️ Editing a text where it stands: a double click on a text note, a leader text, a tag, a room name or a locked dimension in a plan, section or sheet window answers a [`TextEdit`], which the window shows as its entry field at that
//! spot; Enter or a press elsewhere writes one mutation with the existing set commands, Escape or an unchanged line writes nothing. A dimension without a lock drives nothing and a tag that prints a derived value has no text of its own: both
//! refuse with a notice.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Step, Surface, ToolContext};
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::P;
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::TextEdit;
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Assigned;
use semio_s_artifact_bim_model_plan_linework::render::plan::TEXT_SIZE;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanKind, PlanText};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TagCategory;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::{leaves, ModelMutation};

/// 🚫️ The refusal of a dimension that only measures.
pub const DIMENSION_MEASURES: &str = "bim.tool.dimension-measures";
/// 🚫️ The refusal of a text the model derives.
pub const TEXT_DERIVED: &str = "bim.tool.text-derived";
/// 🤏️ How far off a text a double click still means it, in pointer tolerances.
const SLACK: f64 = 4.0;
/// 📏️ The width of a character in text heights.
const CHARACTER: f64 = 0.6;

fn covers(text: &PlanText, at: P, slack: f64) -> bool {
    let size = if text.kind.is_notation() && text.height > 0.0 { text.height } else { TEXT_SIZE };
    let lines: Vec<&str> = text.label.lines().chain(text.detail.lines()).collect();
    let rows = lines.len() + usize::from(text.measure.is_some());
    let widest = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
    let (sin, cos) = (-text.rotation).sin_cos();
    let (dx, dy) = (at[0] - text.x, at[1] - text.y);
    (dx * cos - dy * sin).abs() <= widest as f64 * size * CHARACTER / 2.0 + slack && (dx * sin + dy * cos).abs() <= (rows + 1) as f64 * size / 2.0 + slack
}

fn hit<'a>(ctx: &ToolContext<'_>, texts: &'a [PlanText], at: P, slack: f64) -> Option<&'a PlanText> {
    let shown = ctx.shown();
    texts.iter().rev().find(|text| matches!(text.kind, PlanKind::SpaceTag | PlanKind::TagText | PlanKind::NoteText | PlanKind::LeaderText | PlanKind::DimensionText) && shown.element(&text.element) && covers(text, at, slack))
}

/// 🎯️ The element whose text lies under `at` and the place of that text, both in the coordinates of the surface.
pub fn under(ctx: &ToolContext<'_>, at: P, tolerance: f64) -> Option<(String, P)> {
    let slack = tolerance * SLACK;
    let found = |texts: &[PlanText], at: P, slack: f64| hit(ctx, texts, at, slack).map(|text| (text.element.clone(), [text.x, text.y]));
    match &ctx.surface {
        Surface::World { .. } => None,
        Surface::Plan { .. } | Surface::Section { .. } => match &ctx.on_view {
            Some(view) => found(&ctx.inference.view_linework.get(view)?.lines.texts, at, slack),
            None => found(&ctx.inference.plan_linework.get(ctx.storey()?)?.texts, at, slack),
        },
        Surface::Sheet { sheet } => ctx.inference.sheet_layouts.get(sheet)?.viewports.iter().rev().find_map(|viewport| {
            let window = &viewport.window;
            if at[0] < window.x || at[0] > window.x + window.width || at[1] < window.y || at[1] > window.y + window.height || viewport.map.mm <= 0.0 {
                return None;
            }
            let drawing = ctx.inference.view_linework.get(&viewport.view)?;
            let lines = if drawing.scale == viewport.scale { &drawing.lines } else { drawing.rescaled.iter().find(|scaled| scaled.scale == viewport.scale).map_or(&drawing.lines, |scaled| &scaled.lines) };
            let inside = [viewport.map.min_x + (at[0] - window.x) / viewport.map.mm, viewport.map.max_y - (at[1] - window.y) / viewport.map.mm];
            found(&lines.texts, inside, slack / viewport.map.mm).map(|(element, [x, y])| {
                let (x, y) = viewport.map.point(window, x, y);
                (element, [x, y])
            })
        }),
    }
}

/// 🧾️ The text `element` holds now and whether it may break into lines, or why it has none to edit.
pub fn held(snapshot: &ModelSnapshot, element: &str) -> Result<(String, bool), &'static str> {
    if let Some(note) = snapshot.text_notes.get(element) {
        return Ok((note.text.clone(), true));
    }
    if let Some(leader) = snapshot.leaders.get(element) {
        return Ok((leader.text.clone(), true));
    }
    if let Some(space) = snapshot.spaces.get(element) {
        return Ok((space.name.clone(), false));
    }
    if let Some(dimension) = snapshot.dimensions.get(element) {
        return dimension.lock.map(|lock| (format!("{lock:.3}"), false)).ok_or(DIMENSION_MEASURES);
    }
    let tag = snapshot.tags.get(element).ok_or(TEXT_DERIVED)?;
    let space = snapshot.spaces.get(&tag.element);
    match tag.category {
        TagCategory::Name => Ok((space.map(|space| space.name.clone()).or_else(|| kind_holding(snapshot, &tag.element).and_then(|row| (row.name)(snapshot, &tag.element))).ok_or(TEXT_DERIVED)?, false)),
        TagCategory::Number => Ok((space.ok_or(TEXT_DERIVED)?.number.clone(), false)),
        TagCategory::Type | TagCategory::Size => Err(TEXT_DERIVED),
    }
}

fn set_space(id: &str, number: Option<String>, name: Option<String>) -> ModelMutation {
    ModelMutation::SetSpace(semio_s_artifact_bim_model_mut_any_4::standards::v1::subsets::any::schema::mutations::set_space::SetSpace { id: id.to_string(), number, name, boundary: None, usage: None, zone: None, floor_finish: None, wall_finish: None, ceiling_finish: None })
}

/// ✍️ The mutation that writes `line` as the text of `element`; none for an empty or unchanged line.
pub fn commit(snapshot: &ModelSnapshot, element: &str, line: &str) -> Result<Option<ModelMutation>, &'static str> {
    let (current, multiline) = held(snapshot, element)?;
    let line = if multiline { line.to_string() } else { line.replace('\n', " ").trim().to_string() };
    if line.trim().is_empty() || line == current {
        return Ok(None);
    }
    let id = element.to_string();
    if snapshot.text_notes.get(element).is_some() {
        return Ok(Some(ModelMutation::SetTextNote(leaves::set_text_note::SetTextNote { id, position: None, text: Some(line), rotation: None, style: None })));
    }
    if snapshot.leaders.get(element).is_some() {
        return Ok(Some(ModelMutation::SetLeader(leaves::set_leader::SetLeader { id, anchor: None, offset: None, text: Some(line), style: None })));
    }
    if snapshot.spaces.get(element).is_some() {
        return Ok(Some(set_space(element, None, Some(line))));
    }
    if snapshot.dimensions.get(element).is_some() {
        let lock = super::typed::number(&line).filter(|value| *value > 0.0).ok_or(super::typed::INVALID)?;
        return Ok(Some(ModelMutation::SetDimension(semio_s_artifact_bim_model_mut_any_30::standards::v1::subsets::any::schema::mutations::set_dimension::SetDimension { id, anchors: None, angle: None, offset: None, style: None, lock: Some(Assigned::new(Some(lock))), name: None })));
    }
    let tag = snapshot.tags.get(element).ok_or(TEXT_DERIVED)?;
    Ok(Some(match (tag.category, snapshot.spaces.get(&tag.element).is_some()) {
        (TagCategory::Number, _) => set_space(&tag.element, Some(line), None),
        (_, true) => set_space(&tag.element, None, Some(line)),
        _ => ModelMutation::RenameElement(semio_s_artifact_bim_model_mut_any_86::standards::v1::subsets::any::schema::mutations::rename_element::RenameElement { id: tag.element.clone(), name: line }),
    }))
}

/// 👆️ The step of a double click on the text of `element` at `at`: the element is selected and its text opens for editing, or the refusal says why it cannot.
pub fn open(ctx: &ToolContext<'_>, element: &str, at: P) -> Step {
    let (text, multiline) = match held(ctx.snapshot, element) {
        Ok(found) => found,
        Err(code) => return Step::refuse(code),
    };
    let labels = ctx.labels.unwrap_or(&semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels::NATIVE_EN);
    let name = if ctx.snapshot.text_notes.get(element).is_some() {
        &labels.edit_note_text
    } else if ctx.snapshot.leaders.get(element).is_some() {
        &labels.edit_leader_text
    } else if ctx.snapshot.spaces.get(element).is_some() {
        &labels.edit_room_name
    } else if ctx.snapshot.dimensions.get(element).is_some() {
        &labels.edit_dimension_value
    } else {
        &labels.edit_tag_text
    };
    let targets = kind_holding(ctx.snapshot, element).map(|row| (row.kind.to_string(), element.to_string())).into_iter().collect();
    Step { edit: Some(TextEdit { element: element.to_string(), at: at.to_vec(), text, multiline, name: name.as_str().to_string() }), ..Step::select(targets, "replace") }
}
