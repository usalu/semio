//! 📋️ The element clipboard of the editor: what copy, cut, paste, duplicate and copy-to-storeys share. A clipping is the elements by id and the model they were taken from, so a
//! cut can still be pasted. Placing a clipping translates it in plan metres and stands it on a storey: the elements keep their level offsets from the lowest storey of the
//! clipping, their tops and references follow, openings, wall sweeps, panel overrides, properties and classifications come with their hosts, and the result is plain `create-*`
//! mutations of one gesture, so one history row.
//!
//! The last clipping is the session clipboard (process memory, never persisted); the platform clipboard carries the same clipping as JSON text.

use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{flatten, translate, P};
use semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::{duplicate, sources, Map};
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::{placement, restorey, storey_of};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2, TopConstraint, Vertex};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_kit::editor::bim::kit::Shown;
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
/// 🚫️ The copies do not fit one history row.
pub const TOO_LARGE: &str = "bim.clipboard.too-large";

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
/// 👁️ `ids` without the elements the addressed window hides, so an action on the selection never reaches what cannot be seen. Ids that are no placed element stay.
pub fn visible(snapshot: &ModelSnapshot, ctx: &BimDispatchCtx, ids: &[String]) -> Vec<String> {
    let (hidden, isolated) = match ctx.window_kind.as_str() {
        plan::WINDOW_KIND_ID => (&ctx.plan.hidden_elements, &ctx.plan.isolated_elements),
        section::WINDOW_KIND_ID => (&ctx.section.hidden_elements, &ctx.section.isolated_elements),
        world::WINDOW_KIND_ID => (&ctx.world.hidden_elements, &ctx.world.isolated_elements),
        _ => return ids.to_vec(),
    };
    let shown = Shown::of(snapshot, hidden, isolated);
    ids.iter().filter(|id| placement(snapshot, id).is_none() && !snapshot.openings.contains_key(id.as_str()) || shown.element(id)).cloned().collect()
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
    let placed = place(doc.snapshot, &clipping, vector, &[target], &prefix).map_err(|code| ClipboardError::Refused(refusal(code)))?;
    keep(clipping);
    Ok(placed.emit())
}

/// 🚫️ The fault of a clipboard refusal code.
pub fn refusal(code: &'static str) -> Fault {
    fault(code, "the clipboard could not place the elements")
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
/// 🪜️ The level order index of `storey` in its building, read from the first model that knows it.
fn level_of(models: &[&ModelSnapshot], storey: &str) -> Option<(String, i64)> {
    models.iter().find_map(|model| {
        let building = &model.storeys.get(storey)?.building;
        let at = ordered_storeys(model, building).iter().position(|candidate| candidate == storey)?;
        Some((building.clone(), i64::try_from(at).ok()?))
    })
}

/// 🪜️ Where an element of `from` stands when the storey `base` of the clipping goes to `target`: the same number of levels away, on the target itself across buildings.
fn shifted(doc: &ModelSnapshot, records: &ModelSnapshot, from: &str, base: &str, target: &str) -> Option<String> {
    let models = [doc, records];
    let (Some((building, at)), Some((anchor, origin)), Some((goal, to))) = (level_of(&models, from), level_of(&models, base), level_of(&[doc], target)) else {
        return doc.storeys.contains_key(target).then(|| target.to_string());
    };
    if building != anchor {
        return Some(target.to_string());
    }
    usize::try_from(to + at - origin).ok().and_then(|index| ordered_storeys(doc, &goal).get(index).cloned())
}

fn free_name<'a>(name: &str, used: impl Iterator<Item = &'a str>) -> String {
    let used: BTreeSet<&str> = used.collect();
    if !used.contains(name) {
        return name.to_string();
    }
    let number = name.parse::<u64>().ok();
    (1u64..).map(|step| number.map_or_else(|| format!("{name}-{step}"), |number| number.saturating_add(step).to_string())).find(|candidate| !used.contains(candidate.as_str())).unwrap_or_default()
}

macro_rules! edit {
    ($model:ident, $field:ident, $id:expr, $row:ident => $body:block) => {
        if let Some(mut $row) = $model.$field.get($id).cloned() {
            $body
            $model.$field.insert($id.to_string(), $row);
        }
    };
}

/// 🔝️ The top of a copy that moved storeys: a storey above follows by the same levels, an attachment to an element that was not copied becomes the top of its storey.
fn retop(top: &mut TopConstraint, copies: &BTreeMap<String, String>, storey: &impl Fn(&str) -> Option<String>, moved: bool) {
    let next = match top {
        TopConstraint::Storey { storey: named, offset } if moved => Some(storey(named).map_or(TopConstraint::StoreyTop { offset: *offset }, |storey| TopConstraint::Storey { storey, offset: *offset })),
        TopConstraint::Roof { roof: named, offset } | TopConstraint::Slab { slab: named, offset } | TopConstraint::Ceiling { ceiling: named, offset } => match copies.get(named.as_str()) {
            Some(copy) => {
                *named = copy.clone();
                None
            }
            None => moved.then_some(TopConstraint::StoreyTop { offset: *offset }),
        },
        _ => None,
    };
    if let Some(next) = next {
        *top = next;
    }
}

/// ➡️ Places the clipping once per target storey (none keeps every element on its storey), translated by `vector`, with ids minted from `prefix`. The result is checked against
/// `doc` mutation by mutation, so it applies as a whole or is refused.
pub fn place(doc: &ModelSnapshot, clipping: &Clipping, vector: P, targets: &[Option<String>], prefix: &str) -> Result<Placed, &'static str> {
    let records = clipping.records.as_ref();
    let found = sources(records, &clipping.ids).map_err(|_| EMPTY)?;
    let base = clipping.storey();
    let mut placed = Placed::default();
    let mut after = doc.clone();
    for (ordinal, target) in targets.iter().enumerate() {
        let built = duplicate(records, &clipping.ids, &format!("{prefix}-{ordinal}"), &[Map::Translate(Point2 { x: vector[0], y: vector[1] })]).map_err(|_| REJECTED)?;
        let mut copy = records.clone();
        copy = semio_os_kernel::apply_diff_cold(&built.diff, &copy).map_err(|_| REJECTED)?;
        let copies: BTreeMap<String, String> = found.elements.iter().cloned().zip(built.roots.iter().cloned()).collect();
        for (source, id) in &copies {
            let Some(from) = storey_of(records, source) else { continue };
            let storey = |named: &str| match target {
                Some(target) => shifted(doc, records, named, base.as_deref().unwrap_or(named), target),
                None => Some(named.to_string()),
            };
            let to = storey(&from).filter(|to| doc.storeys.contains_key(to)).ok_or(STOREY_MISSING)?;
            let moved = to != from;
            if let Some(diff) = restorey(&copy, id, &to).filter(|_| moved) {
                copy = semio_os_kernel::apply_diff_cold(&diff, &copy).map_err(|_| REJECTED)?;
            }
            edit!(copy, walls, id, row => {
                retop(&mut row.top, &copies, &storey, moved);
                row.base_slab = row.base_slab.and_then(|slab| copies.get(&slab).cloned().or((!moved).then_some(slab)));
            });
            edit!(copy, curtain_walls, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, columns, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, stairs, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, ramps, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, components, id, row => {
                if moved && row.host.as_ref().is_some_and(|host| !copies.values().any(|copy| copy == host)) {
                    row.host = None;
                }
            });
            edit!(copy, railings, id, row => {
                if moved && row.host.as_ref().is_some_and(|host| !copies.values().any(|copy| *copy == host.element)) {
                    if row.path.len() < 2 {
                        return Err(HOST_LEFT);
                    }
                    row.host = None;
                }
            });
            edit!(copy, spaces, id, row => {
                let original = records.spaces.get(source).map_or_else(|| row.number.clone(), |space| space.number.clone());
                row.number = free_name(&original, after.spaces.values().filter(|space| space.storey == row.storey).map(|space| space.number.as_str()));
            });
        }
        for (source, id) in &copies {
            edit!(copy, grids, id, row => {
                let original = records.grids.get(source).map_or_else(|| row.label.clone(), |grid| grid.label.clone());
                row.label = free_name(&original, after.grids.values().filter(|grid| grid.building == row.building).map(|grid| grid.label.as_str()));
            });
        }
        let mut rows: Vec<ModelMutation> = cascade::closure(&copy, &built.roots).map_err(|_| REJECTED)?.inverse(&copy);
        rows.reverse();
        for row in &rows {
            if !accepts_on(&after, row) {
                return Err(REJECTED);
            }
            let (diff, _) = row.diff(&after).into_parts();
            after = semio_os_kernel::apply_diff_cold(&diff, &after).map_err(|_| REJECTED)?;
        }
        placed.mutations.extend(rows);
        placed.targets.extend(found.elements.iter().zip(built.roots).filter_map(|(source, root)| kind_holding(records, source).map(|row| (row.kind.to_string(), root))));
    }
    if semio_os_kernel::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture::<ModelSnapshot, ModelMutation>(&placed.mutations).is_err() {
        return Err(TOO_LARGE);
    }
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
            Err(code) => Step::refuse(code),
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
