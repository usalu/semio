//! 📋️ The element clipboard of the editor: what copy, cut, paste, duplicate and copy-to-storeys share. A clipping is the elements by id and the model they were taken from, so a
//! cut can still be pasted. Placing a clipping translates it in plan metres and stands it on a storey: the elements keep their level offsets from the lowest storey of the
//! clipping, their tops and references follow, openings, wall sweeps, panel overrides, properties and classifications come with their hosts, and the result is one history row: one
//! `copy-elements-to-storeys` naming the elements while the model still holds them as they were taken, else plain `create-*` mutations.
//!
//! The last clipping is the session clipboard (process memory, never persisted); the platform clipboard carries the same clipping as JSON text.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{flatten, translate, P};
use semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::copies::{rebased, sources, Part, Rebase};
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::{placement, storey_of};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2, Vertex};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, world};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{accepts_on, Pick, Step, Tool, ToolContext, ToolEvent};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_entities::editor::bim::entities::id_taken;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect, IdMint};
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PastePlacement};
use semio_plugin::{ArtifactView, Emit, Fault, MediaClass, MediaForm, MediaType};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_os_kernel::{ColdMutation as _, Mutation as _};
pub use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{admitted, Refused, OVERSIZE, TOO_LARGE};
use semio_s_artifact_bim_model_mut_any_179::standards::v1::subsets::any::schema::mutations::copy_elements_to_storeys::CopyElementsToStoreys;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// 🚫️ Nothing is selected that the clipboard can carry.
pub const EMPTY: &str = "bim.clipboard.empty";
/// 🚫️ Only openings are selected; an opening is copied with its wall.
pub const OPENING_ALONE: &str = "bim.clipboard.opening-alone";
/// 🚫️ There is no storey to place the clipping on.
pub const STOREY_MISSING: &str = "bim.clipboard.storey-missing";
/// 🚫️ The model refuses a copy (a type is missing, an element would not fit on the storey).
pub const REJECTED: &str = "bim.clipboard.rejected";
/// 🚫️ A railing that only follows its host would move to another storey without it.
pub const HOST_LEFT: &str = "bim.clipboard.host-left";
/// 🪪️ The schema of a clipping fragment.
const SCHEMA: &str = "bim.model.clipping.v1";
/// 📏️ The flattening tolerance of a preview arc, in metres.
const FLATTEN_TOLERANCE: f64 = 0.01;
/// 📏️ Half the side of the preview square of a point element, in metres.
const MARK_HALF: f64 = 0.15;
/// 🗂️ The collections of the model a clipping is written out with, keyed by element id.
const CARRIED: &[&str] = &["walls", "curtain_walls", "columns", "beams", "slabs", "ceilings", "roofs", "stairs", "railings", "ramps", "components", "mep_elements", "spaces", "grids", "openings", "curtain_panel_overrides", "wall_sweeps", "component_overrides", "properties", "classifications"];

/// 📎️ Elements on the clipboard: their ids and the model that holds their records.
#[derive(Clone, Debug)]
pub struct Clipping {
    pub records: Arc<ModelSnapshot>,
    pub ids: Vec<String>,
}

/// 👯️ What placing a clipping writes: the mutations of one history row and the `(kind, id)` of the elements to select afterwards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub mutations: Vec<ModelMutation>,
    pub targets: Vec<(String, String)>,
}

//#region 🔖️Clipping
/// 👁️ Whether the addressed window shows an element, by the one rule of its kind of window: what a command, a copy, select all and a box selection there may reach. Ids that are no placed element pass, and a list, the outliner or a schedule hides nothing.
pub fn sight<'a>(snapshot: &'a ModelSnapshot, ctx: &'a BimDispatchCtx) -> Box<dyn Fn(&str) -> bool + 'a> {
    let rule: Box<dyn Fn(&str) -> bool + 'a> = match ctx.window_kind.as_str() {
        plan::WINDOW_KIND_ID => Box::new(plan::shows(snapshot, &ctx.plan)),
        section::WINDOW_KIND_ID => Box::new(section::shows(snapshot, &ctx.section)),
        world::WINDOW_KIND_ID => Box::new(world::shows(snapshot, &ctx.world)),
        _ => return Box::new(|_| true),
    };
    Box::new(move |id: &str| placement(snapshot, id).is_none() && !snapshot.openings.contains_key(id) || rule(id))
}

/// 🗝️ What of the addressed window [`sight`] depends on besides the model and its hide and isolate lists.
pub fn sight_key(ctx: &BimDispatchCtx) -> String {
    match ctx.window_kind.as_str() {
        plan::WINDOW_KIND_ID => format!("{}|{:?}|{:?}", ctx.plan.view, ctx.plan.selected_options, ctx.plan.workset_visibility),
        section::WINDOW_KIND_ID => format!("{}|{:?}|{:?}", ctx.section.view, ctx.section.selected_options, ctx.section.workset_visibility),
        world::WINDOW_KIND_ID => format!("{:?}|{:?}|{}|{:?}|{}|{:?}", ctx.world.selected_options, ctx.world.workset_visibility, ctx.world.isolated_storey, ctx.world.hidden_storeys, ctx.world.view_phase, ctx.world.section_box),
        _ => String::new(),
    }
}

/// 👁️ `ids` without the elements the addressed window does not show.
pub fn visible(snapshot: &ModelSnapshot, ctx: &BimDispatchCtx, ids: &[String]) -> Vec<String> {
    let sight = sight(snapshot, ctx);
    ids.iter().filter(|id| sight(id)).cloned().collect()
}

/// 🗃️ Every element and opening that stands on `storey`, or on any storey without one, in id order.
pub fn placed_elements(snapshot: &ModelSnapshot, storey: Option<&str>) -> Vec<String> {
    let DslValue::Object(model) = snapshot.to_value() else { return Vec::new() };
    let ids: BTreeSet<String> = model
        .into_iter()
        .filter(|(field, _)| CARRIED.contains(&field.as_str()))
        .filter_map(|(_, value)| match value {
            DslValue::Object(rows) => Some(rows),
            _ => None,
        })
        .flatten()
        .map(|(id, _)| id)
        .filter(|id| {
            let stands = match snapshot.openings.get(id) {
                Some(opening) => storey_of(snapshot, &opening.host),
                None => storey_of(snapshot, id),
            };
            stands.is_some_and(|stands| storey.is_none_or(|storey| stands == storey))
        })
        .collect();
    ids.into_iter().collect()
}

/// 🎯️ The placed elements among `ids`, without the openings, which follow their host.
pub fn placeable(snapshot: &ModelSnapshot, ids: &[String]) -> Result<Vec<String>, &'static str> {
    let found: BTreeSet<&String> = ids.iter().filter(|id| placement(snapshot, id).is_some() && !snapshot.openings.contains_key(id.as_str())).collect();
    if !found.is_empty() {
        return Ok(found.into_iter().cloned().collect());
    }
    Err(if ids.iter().any(|id| snapshot.openings.contains_key(id)) { OPENING_ALONE } else { EMPTY })
}

impl Clipping {
    pub fn of(snapshot: &ModelSnapshot, ids: &[String]) -> Result<Self, &'static str> {
        Ok(Self { ids: placeable(snapshot, ids)?, records: Arc::new(snapshot.clone()) })
    }

    /// 🪜️ The storey the clipping is measured from: the lowest one any of its elements stands on.
    pub fn storey(&self) -> Option<String> {
        self.ids.iter().filter_map(|id| storey_of(&self.records, id)).min_by_key(|id| self.records.storeys.get(id).map(|row| row.level))
    }

    /// ⚓️ The point of the clipping that follows the pointer: the first vertex of its first outline.
    pub fn anchor(&self) -> P {
        self.ids.iter().find_map(|id| outlines(&self.records, id).first().and_then(|(points, _)| points.first().copied())).unwrap_or([0.0, 0.0])
    }

    /// 📤️ The clipping as JSON text: its ids and the records it needs.
    pub fn text(&self) -> String {
        let covered = sources(&self.records, &self.ids).map_or_else(|_| self.ids.clone(), |found| [found.elements, found.openings, found.overrides, found.sweeps, found.component_overrides].concat());
        let keep: BTreeSet<&str> = covered.iter().map(String::as_str).collect();
        let DslValue::Object(model) = self.records.to_value() else { return String::new() };
        let model = model.into_iter().map(|(field, value)| match value {
            DslValue::Object(rows) if CARRIED.contains(&field.as_str()) => (field, DslValue::Object(rows.into_iter().filter(|(id, _)| keep.contains(id.as_str())).collect())),
            value => (field, value),
        });
        let ids = DslValue::Array(self.ids.iter().cloned().map(DslValue::String).collect());
        semio_framework_pack_json::to_json_string(&DslValue::Object(vec![("ids".into(), ids), ("model".into(), DslValue::Object(model.collect()))]))
    }

    /// 📥️ The clipping of a JSON text written by [`Self::text`].
    pub fn parse(text: &str) -> Result<Self, String> {
        let value: DslValue = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("{error:?}"))?;
        let DslValue::Object(fields) = value else { return Err("not an object".into()) };
        let field = |name: &str| fields.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).ok_or_else(|| format!("missing {name}"));
        let ids = Vec::<String>::from_value(field("ids")?).map_err(|error| format!("{error:?}"))?;
        let records = ModelSnapshot::from_value(field("model")?).map_err(|error| format!("{error:?}"))?;
        Ok(Self { ids, records: Arc::new(records) })
    }
}

/// 🗃️ The session clipboard: one for every editor instance of the process.
static HELD: Mutex<Option<Arc<Clipping>>> = Mutex::new(None);

pub fn keep(clipping: Clipping) {
    *HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::new(clipping));
}

pub fn held() -> Option<Arc<Clipping>> {
    HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}
//#endregion 🔖️Clipping

//#region 🔖️Platform
/// 🎨️ The media type of an element clipping on the platform clipboard.
pub fn media_type() -> MediaType {
    MediaType { class: MediaClass::ThreeD, form: MediaForm::Design }
}

/// 📤️ Copies the elements among `selected`: they become the session clipboard and the fragment the platform clipboard carries.
pub fn fragment(snapshot: &ModelSnapshot, selected: &[String]) -> Result<ClipboardFragment, ClipboardError> {
    let clipping = Clipping::of(snapshot, selected).map_err(|code| if code == EMPTY { ClipboardError::EmptySelection } else { ClipboardError::Refused(refusal(code)) })?;
    let fragment = ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: clipping.text(), pack_bytes: None, source_app: SCHEMA.into(), label: format!("{} × BIM", clipping.ids.len()) };
    keep(clipping);
    Ok(fragment)
}

/// 📥️ A paste from the platform clipboard: the elements where they were copied from (on the lowest storey when the model lacks theirs), moved to the placement's position when it names one.
pub fn paste(doc: &ArtifactView<'_, ModelSnapshot>, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Emit<ModelMutation, BimConfigMutation>, ClipboardError> {
    if fragment.schema != SCHEMA {
        return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));
    }
    let clipping = Clipping::parse(&fragment.dsl_text).map_err(ClipboardError::ParseFailed)?;
    let anchor = clipping.anchor();
    let vector = placement.position.map_or([0.0, 0.0], |at| [at[0] - anchor[0], at[1] - anchor[1]]);
    let target = clipping.storey().filter(|storey| !doc.snapshot.storeys.contains_key(storey)).and_then(|_| doc.snapshot.storeys.iter().min_by_key(|(_, row)| row.level).map(|(id, _)| id.clone()));
    let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
    let prefix = IdMint::seeded(seed).mint("paste", |id| id_taken(doc.snapshot, id));
    let placed = place(doc.snapshot, &clipping, vector, &[target], &prefix).map_err(|refused| ClipboardError::Refused(self::refused(refused)))?;
    keep(clipping);
    Ok(placed.emit())
}

/// 🚫️ The fault of a clipboard refusal code.
pub fn refusal(code: &'static str) -> Fault {
    fault(code, "the clipboard could not place the elements")
}

/// 🚫️ The refusal as the fault of a command.
pub fn refused(refused: Refused) -> Fault {
    refused.params.into_iter().fold(refusal(refused.code), |fault, (name, value)| fault.with_param(name, value))
}

impl Placed {
    /// 🧱️ The emission of a placement: its mutations as one history row and the placed elements selected.
    pub fn emit(self) -> Emit<ModelMutation, BimConfigMutation> {
        let mut emit = Emit::mutations(self.mutations);
        emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &self.targets, "replace"));
        emit
    }
}
//#endregion 🔖️Platform

//#region 🔖️Outlines
fn path(vertices: &[Vertex], closed: bool) -> (Vec<P>, bool) {
    let edges = if closed { vertices.len() } else { vertices.len().saturating_sub(1) };
    let mut points: Vec<P> = vertices.first().map(|v| vec![[v.point.x, v.point.y]]).unwrap_or_default();
    for index in 0..edges {
        let (a, b) = (&vertices[index], &vertices[(index + 1) % vertices.len()]);
        points.extend(flatten([a.point.x, a.point.y], [b.point.x, b.point.y], a.bulge, FLATTEN_TOLERANCE).into_iter().skip(1));
    }
    (points, closed)
}

fn axis(axis: &Axis) -> (Vec<P>, bool) {
    match axis {
        Axis::Line { start, end } => (vec![[start.x, start.y], [end.x, end.y]], false),
        Axis::Arc { start, end, bulge } => (flatten([start.x, start.y], [end.x, end.y], *bulge, FLATTEN_TOLERANCE), false),
    }
}

fn square(at: Point2) -> (Vec<P>, bool) {
    (vec![[at.x - MARK_HALF, at.y - MARK_HALF], [at.x + MARK_HALF, at.y - MARK_HALF], [at.x + MARK_HALF, at.y + MARK_HALF], [at.x - MARK_HALF, at.y + MARK_HALF]], true)
}

/// 👻️ The plan paths a preview draws of one element, with whether each closes.
pub fn outlines(records: &ModelSnapshot, id: &str) -> Vec<(Vec<P>, bool)> {
    let one = if let Some(row) = records.walls.get(id) {
        axis(&row.axis)
    } else if let Some(row) = records.curtain_walls.get(id) {
        axis(&row.axis)
    } else if let Some(row) = records.beams.get(id) {
        axis(&row.axis)
    } else if let Some(row) = records.slabs.get(id) {
        path(&row.boundary, true)
    } else if let Some(row) = records.ceilings.get(id) {
        path(&row.boundary, true)
    } else if let Some(row) = records.roofs.get(id) {
        path(&row.footprint, true)
    } else if let Some(row) = records.ramps.get(id) {
        path(&row.path, false)
    } else if let Some(row) = records.railings.get(id) {
        (row.path.iter().map(|p| [p.x, p.y]).collect(), false)
    } else if let Some(row) = records.mep_elements.get(id) {
        (row.path.iter().map(|p| [p.x, p.y]).collect(), false)
    } else if let Some(row) = records.grids.get(id) {
        (vec![[row.start.x, row.start.y], [row.end.x, row.end.y]], false)
    } else if let Some(row) = records.columns.get(id) {
        square(row.position)
    } else if let Some(row) = records.components.get(id) {
        square(row.position)
    } else if let Some(row) = records.stairs.get(id) {
        square(row.start)
    } else {
        return Vec::new();
    };
    vec![one]
}
//#endregion 🔖️Outlines

//#region 🔖️Placing
/// 🧾️ The placement as `create-*` rows, each checked against `doc` as it stands after the rows before it, with the parts they came from.
pub fn recorded(doc: &ModelSnapshot, clipping: &Clipping, vector: P, targets: &[Option<String>], prefix: &str) -> Result<(Placed, Vec<Part>), Refused> {
    let records = clipping.records.as_ref();
    let found = sources(records, &clipping.ids).map_err(|_| EMPTY)?;
    let built = rebased(doc, records, &clipping.ids, Point2 { x: vector[0], y: vector[1] }, targets, prefix).map_err(|refused| match refused {
        Rebase::Selection(_) => REJECTED,
        Rebase::StoreyMissing(_) => STOREY_MISSING,
        Rebase::HostLeft(_) => HOST_LEFT,
    })?;
    let mut placed = Placed::default();
    let mut after = doc.clone();
    for part in &built.parts {
        let added = semio_os_kernel::apply_diff_cold(&part.diff, &after).map_err(|_| REJECTED)?;
        let mut rows: Vec<ModelMutation> = cascade::closure(&added, &part.roots).map_err(|_| REJECTED)?.inverse(&added);
        rows.reverse();
        for row in &rows {
            if !accepts_on(&after, row) {
                return Err(REJECTED.into());
            }
            let (diff, _) = row.diff(&after).into_parts();
            after = semio_os_kernel::apply_diff_cold(&diff, &after).map_err(|_| REJECTED)?;
        }
        placed.mutations.extend(rows);
        placed.targets.extend(found.elements.iter().zip(&part.roots).filter_map(|(source, root)| kind_holding(records, source).map(|row| (row.kind.to_string(), root.clone()))));
    }
    Ok((placed, built.parts))
}

/// 🗜️ The one operation that names the elements instead of carrying their records, when `doc` makes of it exactly the `parts` of the clipping.
fn named(doc: &ModelSnapshot, clipping: &Clipping, vector: P, targets: &[Option<String>], prefix: &str, parts: &[Part]) -> Option<ModelMutation> {
    let storeys: Vec<String> = targets.iter().flatten().cloned().collect();
    if storeys.len() != targets.len() && targets != [None] {
        return None;
    }
    let vector = Point2 { x: vector[0], y: vector[1] };
    let same = rebased(doc, doc, &clipping.ids, vector, targets, prefix).ok()?;
    (same.parts == parts).then(|| ModelMutation::CopyElementsToStoreys(CopyElementsToStoreys { ids: clipping.ids.clone(), storeys, vector, prefix: prefix.to_string() }))
}

/// ➡️ Places the clipping once per target storey (none keeps every element on its storey), translated by `vector`, with ids minted from `prefix`, as a whole or not at all.
pub fn place(doc: &ModelSnapshot, clipping: &Clipping, vector: P, targets: &[Option<String>], prefix: &str) -> Result<Placed, Refused> {
    let (mut placed, parts) = recorded(doc, clipping, vector, targets, prefix)?;
    if let Some(one) = named(doc, clipping, vector, targets, prefix, &parts) {
        placed.mutations = vec![one];
    }
    admitted(&placed.mutations)?;
    Ok(placed)
}
//#endregion 🔖️Placing

//#region 🔖️Paste
/// 📥️ The paste tool: the session clipboard follows the snapped pointer by its anchor and every press places it on the storey of the window.
#[derive(Default)]
pub struct Paste {
    at: Option<P>,
}

impl Paste {
    fn put(&self, ctx: &mut ToolContext<'_>, at: P) -> Step {
        let Some(clipping) = held() else { return Step::refuse(EMPTY) };
        let Some(storey) = ctx.storey().map(str::to_string) else { return Step::refuse(STOREY_MISSING) };
        let anchor = clipping.anchor();
        let prefix = ctx.mint("paste");
        match place(ctx.snapshot, &clipping, [at[0] - anchor[0], at[1] - anchor[1]], &[Some(storey)], &prefix) {
            Ok(placed) => Step { pick: Some(Pick { targets: placed.targets, merge: "replace" }), ..Step::mutate(placed.mutations) },
            Err(refused) => Step { params: refused.params, ..Step::refuse(refused.code) },
        }
    }
}

impl Tool for Paste {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Down(pointer) => {
                let at = ctx.snapped(pointer, None, &[], &[]).point;
                self.at = Some(at);
                self.put(ctx, at)
            }
            ToolEvent::Move(pointer) => {
                self.at = Some(ctx.snapped(pointer, None, &[], &[]).point);
                Step::default()
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.at = None;
                Step { arm: Some("select".into()), ..Step::default() }
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, _ctx: &ToolContext<'_>) -> Preview {
        let (Some(at), Some(clipping)) = (self.at, held()) else { return Preview::default() };
        let anchor = clipping.anchor();
        let vector = [at[0] - anchor[0], at[1] - anchor[1]];
        let mut marks: Vec<Mark> = clipping.ids.iter().flat_map(|id| outlines(&clipping.records, id)).map(|(points, closed)| Mark::path(&points.iter().map(|p| translate(*p, vector)).collect::<Vec<_>>(), closed, Style::Ghost)).collect();
        marks.push(Mark::dot(at, Style::Handle));
        Preview::of(marks)
    }
}
//#endregion 🔖️Paste
