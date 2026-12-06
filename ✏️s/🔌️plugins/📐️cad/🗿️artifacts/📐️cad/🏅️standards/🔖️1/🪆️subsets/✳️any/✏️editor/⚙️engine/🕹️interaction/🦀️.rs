//! 🎮️ CAD interaction statechart — a generic interpreter over every `spatial.interaction` JSON asset
//! under `📚️examples/🖼️assets/🏗️modelDefinitions/*/🕹️interactions/` (61 assets across eight model
//! definitions, all embedded at build time), plus the commit-action runner mapping each spec's
//! `commit.operation.action` onto the document (`CommitOutcome`). There is no hand-written
//! statechart any more: the four `aec.building` placements that used to be bespoke are the
//! `placeWall`/`placeBeam`/`placeColumn`/`placeSlab` assets like every other interaction.


use semio_s_artifact_cad_cad_model::{geometry::CadObject, geometry::CadObjectName, geometry::CadPrimitiveSlot};
use semio_s_artifact_cad_cad_interaction_spec::{evaluate_expr, DisplayItemSpec, Effect, ExprEnv, ExprPathRoot, ExprPathSegment, ExprPathTarget, InteractionSpec};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;

use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use std::collections::HashMap;
use std::sync::OnceLock;

#[path = "🧲️scene/🦀️.rs"]
pub mod scene;
#[path = "🧱️results/🦀️.rs"]
pub mod results;
#[path = "〰️curves/🦀️.rs"]
mod curves;
#[path = "🔀️solids/🦀️.rs"]
mod solids;
#[path = "🌀️surfaces/🦀️.rs"]
mod surfaces;
#[path = "📏️measures/🦀️.rs"]
pub mod measures;

pub use measures::{Measurement, Quantity};
pub use results::{CreatedObject, Replacement};
pub use scene::CommitScene;

//#region 🔖️Types
/// 🧮️ Arbitrary interaction-statechart scratch data — genuinely opaque JSON with no `dsl`/`value`
/// shape (per `CadConfig`'s own doc comment on `engagement_session_json`), so `ToValue`/`FromValue`
/// are hand-written here rather than derived: `#[value(transparent)]` would need
/// `HashMap<String, DslValue>: ToValue + FromValue`, which the blanket derive path does not cover
/// for a bare `HashMap` wrapper. Builds/reads the `DslValue::Object` tree directly — no
/// `serde_json` bridging (this used to route through `serde_json::Value` before this crate's own
/// `DslValue` object variant existed).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CadEngagementContext(pub HashMap<String, DslValue>);

impl semio_framework_value::ToValue for CadEngagementContext {
    /// 🔤️ Keys are emitted SORTED: `engagement_session_json` is compared byte-for-byte against its
    /// persisted twin by `snapshot_of` (the checkpoint-transition guard), and a `HashMap`'s
    /// iteration order differs between two encodes of the same context — which rejected every
    /// `engagementInput` keystroke once a session held two or more context fields.
    fn to_value(&self) -> DslValue {
        let mut entries: Vec<(&String, &DslValue)> = self.0.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        DslValue::object(entries.into_iter().map(|(k, v)| (k.clone(), v.clone())))
    }
}

impl semio_framework_value::FromValue for CadEngagementContext {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            DslValue::Object(entries) => Ok(Self(entries.into_iter().collect())),
            DslValue::Null => Ok(Self::default()),
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected an object for CadEngagementContext, got {other:?}"))),
        }
    }
}

impl std::ops::Deref for CadEngagementContext {
    type Target = HashMap<String, DslValue>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for CadEngagementContext {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct CadEngagementScratch {
    pub interaction_id: String,
    pub state: String,
    pub context: CadEngagementContext,
    pub pane: CadPaneId,
    #[value(default)]
    pub last_response: Option<String>,
    #[value(default)]
    pub frames: Vec<CadCallFrame>,
}

/// 📞️ A suspended caller: the interaction that fired an `interaction.call`, the state it resumes in once the callee
/// commits, its context at the call, and the state the call fired from (where the output mapping is read).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct CadCallFrame {
    pub interaction_id: String,
    pub resume_state: String,
    pub call_state: String,
    pub context: CadEngagementContext,
}

#[derive(Clone, Debug)]
pub struct KeyedTransition {
    pub key: String,
    pub label: LocalizedLabel,
    pub event_kind: String,
}

#[derive(Clone, Debug)]
pub struct InteractionCatalogEntry {
    pub id: String,
    pub label: LocalizedLabel,
    pub key: String,
    pub model_definition_id: String,
    pub produces_typology: String,
}
//#endregion 🔖️Types

//#region 🔖️Registry
/// 💾️ `(modelDefinitionId, raw JSON)` for every `🕹️interactions/*.json` asset, one slice per catalog (`✏️editor/🗂️catalog`) —
/// pinned against the on-disk tree by `every_interaction_asset_on_disk_parses_as_interaction_spec`. `spatial.shape`'s
/// slices are re-merged into the asset names' order once parsed.
const RAW_INTERACTION_ASSETS: &[&[(&str, &str)]] = &[semio_s_artifact_cad_cad_catalog_shape_curves::INTERACTIONS, semio_s_artifact_cad_cad_catalog_shape_surfaces::INTERACTIONS, semio_s_artifact_cad_cad_catalog_shape_solids::INTERACTIONS, semio_s_artifact_cad_cad_catalog_shape_edits::INTERACTIONS, semio_s_artifact_cad_cad_catalog_building::INTERACTIONS, semio_s_artifact_cad_cad_catalog_energy::INTERACTIONS, semio_s_artifact_cad_cad_catalog_structure::INTERACTIONS, semio_s_artifact_cad_cad_catalog_fem::INTERACTIONS];

fn parse_interaction_spec(raw: &str) -> Option<InteractionSpec> {
    semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

/// 📚️ Every asset parsed ONCE per process — the specs are large (the box alone is 63 KiB of
/// JSON) and every pointer move used to re-parse all of them.
fn parsed_specs() -> &'static [(&'static str, InteractionSpec)] {
    static SPECS: OnceLock<Vec<(&'static str, InteractionSpec)>> = OnceLock::new();
    SPECS.get_or_init(|| {
        let mut specs: Vec<(&'static str, InteractionSpec)> = RAW_INTERACTION_ASSETS.iter().flat_map(|assets| assets.iter()).filter_map(|(model_def, raw)| parse_interaction_spec(raw).map(|spec| (*model_def, spec))).collect();
        specs.sort_by_cached_key(|(model_def, spec)| (*model_def != "spatial.shape", if *model_def == "spatial.shape" { spec.id.rsplit('.').next().unwrap_or_default().to_lowercase() } else { String::new() }));
        specs
    })
}

fn spec_by_id(id: &str) -> Option<&'static InteractionSpec> {
    parsed_specs().iter().find(|(_, spec)| spec.id == id).map(|(_, spec)| spec)
}

fn catalog() -> &'static [InteractionCatalogEntry] {
    static CATALOG: OnceLock<Vec<InteractionCatalogEntry>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        parsed_specs()
            .iter()
            .map(|(model_def, spec)| InteractionCatalogEntry {
                id: spec.id.clone(),
                label: spec.label.clone().unwrap_or_else(|| LocalizedLabel::data(spec.id.clone())),
                key: spec.key.clone().unwrap_or_default(),
                model_definition_id: (*model_def).to_string(),
                produces_typology: spec.produces.typology.clone().unwrap_or_default(),
            })
            .collect()
    })
}
//#endregion 🔖️Registry

//#region 🔖️Catalog
pub fn list_interactions_for_model_definition(model_definition_id: &str) -> Vec<&'static InteractionCatalogEntry> {
    catalog().iter().filter(|entry| entry.model_definition_id == model_definition_id).collect()
}

pub fn resolve_interaction_key(input: &str, model_definition_id: &str) -> Option<&'static InteractionCatalogEntry> {
    let trimmed = input.trim().to_lowercase();
    catalog().iter().find(|entry| entry.model_definition_id == model_definition_id && (entry.key == trimmed || entry.id.eq_ignore_ascii_case(&trimmed) || entry.id.to_lowercase().ends_with(&format!(".{trimmed}"))))
}

pub fn interaction_by_id(id: &str) -> Option<&'static InteractionCatalogEntry> {
    catalog().iter().find(|entry| entry.id == id)
}
//#endregion 🔖️Catalog

//#region 🔖️Statechart
fn vec3_json(point: [f64; 3]) -> DslValue {
    DslValue::Array(vec![DslValue::float(point[0]), DslValue::float(point[1]), DslValue::float(point[2])])
}

fn parse_vec3(value: &DslValue) -> Option<[f64; 3]> {
    let array = value.as_array()?;
    if array.len() < 3 {
        return None;
    }
    Some([array[0].as_f64()?, array[1].as_f64()?, array[2].as_f64()?])
}

pub fn start_session(interaction_id: &str, pane: CadPaneId) -> Option<CadEngagementScratch> {
    let spec = spec_by_id(interaction_id)?;
    Some(CadEngagementScratch { interaction_id: spec.id.clone(), state: spec.machine.initial.clone(), context: CadEngagementContext(HashMap::new()), pane, last_response: None, frames: Vec::new() })
}

pub fn keyed_transitions(session: &CadEngagementScratch) -> Vec<KeyedTransition> {
    let Some(spec) = spec_by_id(&session.interaction_id) else {
        return Vec::new();
    };
    let Some(state) = spec.state(&session.state) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for handler in &state.on {
        for transition in &handler.transitions {
            if let Some(key) = &transition.key {
                out.push(KeyedTransition { key: key.clone(), label: transition.label.clone().unwrap_or_else(|| LocalizedLabel::data(handler.event.clone())), event_kind: handler.event.clone() });
            }
        }
    }
    out
}

pub fn can_commit(session: &CadEngagementScratch) -> bool {
    let Some(spec) = spec_by_id(&session.interaction_id) else {
        return false;
    };
    let named_from_state = spec.commit.from_states.iter().any(|state| state == &session.state);
    let dangling_from_states = spec.commit.from_states.iter().all(|state| spec.state(state).is_none());
    let at_final = spec.state(&session.state).is_some_and(|state| state.r#final || state.on.is_empty());
    if !named_from_state && !(dangling_from_states && at_final) {
        return false;
    }
    match &spec.commit.when {
        None => true,
        Some(guard_name) => {
            let env = ExprEnv { context: &session.context.0, event: None };
            spec.guard(guard_name, &env)
        }
    }
}

/// ➕️ `-1` for a negative step, `+1` otherwise — the direction a square footprint grows along an axis.
fn sign(value: f64) -> f64 {
    if value < 0.0 { -1.0 } else { 1.0 }
}

fn context_target_field(target: &ExprPathTarget) -> Option<&str> {
    if target.root != ExprPathRoot::Context {
        return None;
    }
    match target.segments.as_slice() {
        [ExprPathSegment::Field { name }] => Some(name.as_str()),
        _ => None,
    }
}

/// 🏷️ The object id a selection target names: an `{ id, kind }` record or a bare id string.
fn target_id(target: &DslValue) -> Option<String> {
    target.as_str().map(str::to_string).or_else(|| target.get("id").and_then(|id| id.as_str()).map(str::to_string))
}

/// 🧼️ Wraps a raw event payload into the shape the JSON specs' `event.*` path expressions expect:
/// `pointer.down`/`pointer.move` read `event.point`, `set.*` events read `event.value`. Callers
/// (both `lib.rs`'s command handlers and this module's own tests) pass raw values (a `[x,y,z]`
/// array, a bare number) for brevity — already-wrapped objects pass through unchanged.
fn normalize_event_payload(event_kind: &str, payload: Option<&DslValue>) -> Option<DslValue> {
    let payload = payload?;
    if payload.as_object().is_some() {
        return Some(payload.clone());
    }
    if event_kind == "pointer.down" || event_kind == "pointer.move" {
        return Some(DslValue::object([("point".to_string(), payload.clone())]));
    }
    if event_kind.starts_with("set.") {
        return Some(DslValue::object([("value".to_string(), payload.clone())]));
    }
    Some(payload.clone())
}

/// 🏃️ Executes an `action` effect by name.
///
/// `command.addPoint` (used by sphere/circle/etc.) records a named point into a
/// `context[field][key]` map. `box.aabbFromDiagonalCorners` (box's default diagonal-mode second
/// click) derives `context.origin`/`context.corner` — the axis-aligned min/max of `context.diagA`
/// and `event.point` — which `hasValidBox` and the commit params then read.
///
/// `box.snapSquareFootprint`, `box.rubberSquareFromCenter`, `box.rubberCornerFromCenter` and
/// `box.setCubeHeightFromFootprint` derive box's cube and center sub-mode footprints
/// (`context.origin`/`context.corner`/`context.height`). `box.tripletRubber`/`box.tripletCommit` derive the
/// three-point footprint in the frame of the first edge (`context.yaw`, `corner` in that local frame), the vertical helpers the peak and base of a vertical-first box, `box.cornerFromLengthWidth` the
/// footprint of a typed `{ length, width }`.
fn run_named_action_effect(context: &mut HashMap<String, DslValue>, payload: Option<&DslValue>, action: &str, params: &HashMap<String, DslValue>) {
    match action {
        "command.addPoint" => {
            let field = params.get("field").and_then(|value| value.as_str()).unwrap_or("points").to_string();
            let key = params.get("key").and_then(|value| value.as_str()).map(str::to_string);
            let point = params.get("point").cloned().unwrap_or(DslValue::Null);
            match key {
                Some(key) => {
                    let entry = context.entry(field).or_insert_with(|| DslValue::object(Vec::new()));
                    if entry.as_object().is_none() {
                        *entry = DslValue::object(Vec::new());
                    }
                    if let DslValue::Object(object) = entry {
                        if let Some(existing) = object.iter_mut().find(|(k, _)| *k == key) {
                            existing.1 = point;
                        } else {
                            object.push((key, point));
                        }
                    }
                }
                None => {
                    let entry = context.entry(field).or_insert_with(|| DslValue::Array(Vec::new()));
                    if !matches!(entry, DslValue::Array(_)) {
                        *entry = DslValue::Array(Vec::new());
                    }
                    if let DslValue::Array(points) = entry {
                        points.push(point);
                    }
                }
            }
        }
        "command.addSelection" | "command.setSelection" => {
            let field = params.get("field").and_then(|value| value.as_str()).unwrap_or("targets").to_string();
            let targets = params.get("targets").cloned().unwrap_or_else(|| DslValue::Array(Vec::new()));
            match params.get("key").and_then(|value| value.as_str()) {
                Some(key) => {
                    let known: Vec<DslValue> = context.get(&field).and_then(|value| value.as_array()).map(<[DslValue]>::to_vec).unwrap_or_default();
                    let added: Vec<DslValue> = targets.as_array().map(<[DslValue]>::to_vec).unwrap_or_default().into_iter().filter(|target| !known.iter().any(|known| target_id(known) == target_id(target))).collect();
                    context.insert(key.to_string(), targets);
                    context.insert(field, DslValue::Array(known.into_iter().chain(added).collect()));
                }
                None => {
                    context.insert(field, targets);
                }
            }
        }
        "command.assignExtrusionDistance" => {
            let origin = context.get("origin").and_then(parse_vec3).unwrap_or([0.0; 3]);
            let direction = context.get("direction").and_then(parse_vec3).unwrap_or([0.0, 0.0, 1.0]);
            if let Some(point) = context.get("points").and_then(|points| points.get("distancePoint")).and_then(parse_vec3) {
                let along = (0..3).map(|axis| (point[axis] - origin[axis]) * direction[axis]).sum::<f64>().abs();
                context.insert("distance".into(), DslValue::float(if along > 1e-9 { along } else { distance(point, origin) }));
            }
        }
        "command.assignDirectionFromPoint" => {
            let origin = context.get("origin").and_then(parse_vec3).unwrap_or([0.0; 3]);
            if let Some(point) = params.get("point").and_then(parse_vec3).or_else(|| payload.and_then(|value| value.get("point")).and_then(parse_vec3)) {
                if let Some(direction) = scene::unit(scene::sub(point, origin)) {
                    context.insert("direction".into(), vec3_json(direction));
                }
            }
        }
        "command.constrainMoveCursor" => {
            let Some(point) = params.get("point").and_then(parse_vec3).or_else(|| payload.and_then(|value| value.get("point")).and_then(parse_vec3)) else { return };
            let mode = context.get("moveMode").and_then(|value| value.as_str()).unwrap_or("free").to_string();
            let from = context.get("points").and_then(|points| points.get("from")).and_then(parse_vec3);
            let cursor = match (mode.as_str(), from) {
                ("vertical", Some(from)) => [from[0], from[1], point[2]],
                _ => point,
            };
            context.insert("cursor".into(), vec3_json(cursor));
        }
        "command.selectionBboxCenter" => {
            let field = params.get("field").and_then(|value| value.as_str()).unwrap_or("from").to_string();
            let selected = params.get("targets").or_else(|| context.get("targets")).and_then(|value| value.as_array()).map(<[DslValue]>::to_vec).unwrap_or_default();
            let bounds: Vec<([f64; 3], [f64; 3])> = selected.iter().filter_map(|target| Some((parse_vec3(target.get("min")?)?, parse_vec3(target.get("max")?)?))).collect();
            let point = match bounds.split_first() {
                Some((first, rest)) => {
                    let (low, high) = rest.iter().fold(*first, |(low, high), (min, max)| (std::array::from_fn(|axis| low[axis].min(min[axis])), std::array::from_fn(|axis| high[axis].max(max[axis]))));
                    scene::scale(scene::add(low, high), 0.5)
                }
                None => context.get("cursor").and_then(parse_vec3).unwrap_or([0.0, 0.0, 0.0]),
            };
            let entry = context.entry("points".into()).or_insert_with(|| DslValue::object(Vec::new()));
            if let DslValue::Object(object) = entry {
                object.retain(|(k, _)| *k != field);
                object.push((field.clone(), vec3_json(point)));
            }
            context.insert(field, vec3_json(point));
        }
        "command.undoPick" => {
            let field = params.get("field").and_then(|value| value.as_str()).unwrap_or("points").to_string();
            let clear: Vec<String> = params.get("clearKeys").and_then(|value| value.as_array()).map(|keys| keys.iter().filter_map(|key| key.as_str().map(str::to_string)).collect()).unwrap_or_default();
            if let Some(DslValue::Object(object)) = context.get_mut(&field) {
                object.retain(|(k, _)| !clear.iter().any(|key| key == k));
            }
        }
        "box.snapSquareFootprint" | "box.rubberSquareFromCenter" | "box.rubberCornerFromCenter" => {
            let anchor = context.get(if action == "box.snapSquareFootprint" { "origin" } else { "rectCenter" }).and_then(parse_vec3);
            let point = payload.and_then(|value| value.get("point")).and_then(parse_vec3);
            if let (Some(anchor), Some(point)) = (anchor, point) {
                let (dx, dy) = (point[0] - anchor[0], point[1] - anchor[1]);
                let square = dx.abs().max(dy.abs());
                let (origin, corner) = match action {
                    "box.snapSquareFootprint" => (anchor, [anchor[0] + square * sign(dx), anchor[1] + square * sign(dy), anchor[2]]),
                    "box.rubberSquareFromCenter" => ([anchor[0] - square, anchor[1] - square, anchor[2]], [anchor[0] + square, anchor[1] + square, anchor[2]]),
                    _ => ([anchor[0] - dx.abs(), anchor[1] - dy.abs(), anchor[2]], [anchor[0] + dx.abs(), anchor[1] + dy.abs(), anchor[2]]),
                };
                context.insert("origin".into(), vec3_json(origin));
                context.insert("corner".into(), vec3_json(corner));
            }
        }
        "box.tripletRubber" | "box.tripletCommit" => {
            let point = payload.and_then(|value| value.get("point")).and_then(parse_vec3);
            if let (Some(p0), Some(p1), Some(point)) = (context.get("p0").and_then(parse_vec3), context.get("p1").and_then(parse_vec3), point) {
                let (ex, ey) = (p1[0] - p0[0], p1[1] - p0[1]);
                let length = ex.hypot(ey);
                if length > 1e-9 {
                    let y_axis = [-ey / length, ex / length];
                    let width = (point[0] - p0[0]) * y_axis[0] + (point[1] - p0[1]) * y_axis[1];
                    let origin = [p0[0] + width.min(0.0) * y_axis[0], p0[1] + width.min(0.0) * y_axis[1], p0[2]];
                    let span = width.abs();
                    context.insert("origin".into(), vec3_json(origin));
                    context.insert("corner".into(), vec3_json([origin[0] + length, origin[1] + span, origin[2]]));
                    context.insert("yaw".into(), DslValue::float(ey.atan2(ex)));
                }
            }
        }
        "box.initPeakAboveOrigin" | "box.peakFromOriginZ" => {
            if let Some(origin) = context.get("origin").and_then(parse_vec3) {
                let z = if action == "box.peakFromOriginZ" { payload.and_then(|value| value.get("point")).and_then(parse_vec3).map(|point| point[2]) } else { Some(origin[2] + 0.25) };
                if let Some(z) = z {
                    context.insert("peak".into(), vec3_json([origin[0], origin[1], z]));
                }
            }
        }
        "box.verticalRubberCorner" | "box.verticalFinalizeFootprint" => {
            if let (Some(origin), Some(point)) = (context.get("origin").and_then(parse_vec3), payload.and_then(|value| value.get("point")).and_then(parse_vec3)) {
                context.insert("corner".into(), vec3_json([point[0], point[1], origin[2]]));
                if action == "box.verticalFinalizeFootprint" {
                    let peak = context.get("peak").and_then(parse_vec3).map_or(origin[2], |peak| peak[2]);
                    context.insert("origin".into(), vec3_json([origin[0], origin[1], origin[2].min(peak)]));
                    context.insert("height".into(), DslValue::float((peak - origin[2]).abs().max(0.01)));
                }
            }
        }
        "box.cornerFromLengthWidth" => {
            let sides = payload.and_then(|value| value.get("length").and_then(|length| Some((length.as_f64()?, value.get("width")?.as_f64()?))).or_else(|| value.get("value").and_then(|sides| sides.as_array()).and_then(|sides| Some((sides.first()?.as_f64()?, sides.get(1)?.as_f64()?)))));
            if let (Some(origin), Some((length, width))) = (context.get("origin").and_then(parse_vec3), sides) {
                context.insert("corner".into(), vec3_json([origin[0] + length, origin[1] + width, origin[2]]));
            }
        }
        "box.setCubeHeightFromFootprint" => {
            if let (Some(origin), Some(corner)) = (context.get("origin").and_then(parse_vec3), context.get("corner").and_then(parse_vec3)) {
                let (dx, dy) = (corner[0] - origin[0], corner[1] - origin[1]);
                let side = dx.abs().max(dy.abs());
                context.insert("corner".into(), vec3_json([origin[0] + side * sign(dx), origin[1] + side * sign(dy), corner[2]]));
                context.insert("height".into(), DslValue::float(side));
            }
        }
        "box.aabbFromDiagonalCorners" => {
            let diag_a = context.get("diagA").and_then(parse_vec3);
            let second = payload.and_then(|value| value.get("point")).and_then(parse_vec3);
            if let (Some(a), Some(b)) = (diag_a, second) {
                let origin = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
                let corner = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
                context.insert("origin".into(), vec3_json(origin));
                context.insert("corner".into(), vec3_json(corner));
            }
        }
        _ => {}
    }
}

fn apply_effect(session: &mut CadEngagementScratch, payload: Option<&DslValue>, effect: &Effect, raised: &mut Vec<String>) {
    let empty_vars = HashMap::new();
    match effect {
        Effect::Assign { target, value } => {
            if let Some(field) = context_target_field(target) {
                let env = ExprEnv { context: &session.context.0, event: payload };
                let evaluated = evaluate_expr(value, &env, &empty_vars);
                session.context.0.insert(field.to_string(), evaluated);
            }
        }
        Effect::Clear { target } => {
            if let Some(field) = context_target_field(target) {
                session.context.0.remove(field);
            }
        }
        Effect::Append { target, value } => {
            if let Some(field) = context_target_field(target) {
                let env = ExprEnv { context: &session.context.0, event: payload };
                let evaluated = evaluate_expr(value, &env, &empty_vars);
                let entry = session.context.0.entry(field.to_string()).or_insert_with(|| DslValue::Array(Vec::new()));
                if let DslValue::Array(array) = entry {
                    array.push(evaluated);
                } else {
                    *entry = DslValue::Array(vec![evaluated]);
                }
            }
        }
        Effect::Raise { event } => raised.push(event.clone()),
        Effect::KernelQuery { query, assign_to, params } => {
            let env = ExprEnv { context: &session.context.0, event: payload };
            let evaluated: HashMap<String, DslValue> = params.iter().map(|(key, value)| (key.clone(), <semio_s_artifact_cad_cad_interaction_spec::Expr as semio_framework_value::FromValue>::from_value(value.clone()).map_or_else(|_| value.clone(), |expr| evaluate_expr(&expr, &env, &empty_vars)))).collect();
            if let (Some("face.resolveIds"), Some(field)) = (query.as_deref(), assign_to.as_ref().and_then(context_target_field)) {
                let resolved: Vec<DslValue> = evaluated.get("faceId").filter(|id| !id.is_null()).map(|id| vec![DslValue::String(target_id(id).unwrap_or_default())]).unwrap_or_default();
                session.context.0.insert(field.to_string(), DslValue::Array(resolved));
            }
        }
        Effect::Action { action, params, .. } => {
            let env = ExprEnv { context: &session.context.0, event: payload };
            let evaluated: HashMap<String, DslValue> = params.iter().map(|(key, value)| (key.clone(), evaluate_expr(value, &env, &empty_vars))).collect();
            run_named_action_effect(&mut session.context, payload, action, &evaluated);
        }
        _ => {}
    }
}

fn apply_event_generic(session: &mut CadEngagementScratch, event_kind: &str, raw_payload: Option<&DslValue>, depth: u8) -> bool {
    if depth > 8 {
        return false;
    }
    let Some(spec) = spec_by_id(&session.interaction_id) else {
        return false;
    };
    let Some(state) = spec.state(&session.state) else {
        return false;
    };
    let Some(handler) = state.on.iter().find(|handler| handler.event == event_kind) else {
        return false;
    };
    let normalized = normalize_event_payload(event_kind, raw_payload);
    let payload = normalized.as_ref();
    let chosen = handler.transitions.iter().find(|transition| match &transition.guard {
        None => true,
        Some(name) => {
            let env = ExprEnv { context: &session.context.0, event: payload };
            spec.guard(name, &env)
        }
    });
    let Some(transition) = chosen else {
        return false;
    };
    let mut raised = Vec::new();
    let call_state = session.state.clone();
    for effect in &transition.effects {
        apply_effect(session, payload, effect, &mut raised);
    }
    if let Some(target) = &transition.target {
        session.state = target.clone();
    }
    for raised_event in raised {
        apply_event_generic(session, &raised_event, None, depth + 1);
    }
    let called = transition.effects.iter().find_map(|effect| match effect {
        Effect::InteractionCall { interaction, .. } => Some(interaction.as_str()),
        _ => None,
    });
    if let Some(callee) = called.and_then(|interaction| start_session(interaction, session.pane)) {
        let frame = CadCallFrame { interaction_id: session.interaction_id.clone(), resume_state: session.state.clone(), call_state, context: session.context.clone() };
        let mut frames = std::mem::take(&mut session.frames);
        frames.push(frame);
        *session = CadEngagementScratch { frames, ..callee };
        apply_event_generic(session, "start", None, depth + 1);
    }
    true
}

pub fn apply_event(session: &mut CadEngagementScratch, event_kind: &str, payload: Option<&DslValue>) -> bool {
    apply_event_generic(session, event_kind, payload, 0)
}

/// ➕️ States where a numeric-only line commits the pending height (premigration `tryCommitNumericEntry`).
const NUMERIC_ENTRY_STATES: &[&str] = &["first_corner_height", "two_points_height", "slab_height", "column_height", "radius", "curve_height"];

/// 🔢️ The `set.*` event a bare number means in `session`'s current state — the spec's own
/// `interaction.scalarEntry` row for the state first, then the state's declared `set.*` handler
/// (`set.radius` in a `radius` state, `set.angle`, `set.factor`, …), then the legacy height states.
pub fn numeric_entry_event(session: &CadEngagementScratch) -> Option<String> {
    if let Some(spec) = spec_by_id(&session.interaction_id) {
        if let Some(entry) = spec.interaction.scalar_entry.iter().find(|entry| entry.state == session.state) {
            return Some(entry.event.clone());
        }
        if let Some(state) = spec.state(&session.state) {
            if let Some(handler) = state.on.iter().find(|handler| handler.event.starts_with("set.")) {
                return Some(handler.event.clone());
            }
        }
    }
    NUMERIC_ENTRY_STATES.contains(&session.state.as_str()).then(|| "set.height".to_string())
}

/// 🎯️ True when the current state listens for `selection.changed` — the engagement commands then
/// feed it the live `"cad"` domain selection before their own event.
pub fn accepts_selection(session: &CadEngagementScratch) -> bool {
    spec_by_id(&session.interaction_id).and_then(|spec| spec.state(&session.state).map(|state| state.on.iter().any(|handler| handler.event == "selection.changed"))).unwrap_or(false)
}

/// 🏷️ One selection target as an interaction event carries it: the object's id, the kind of operand it is and its bounds.
fn selection_record(scene: &CommitScene, id: &str) -> DslValue {
    let mut fields = vec![("id".to_string(), DslValue::String(id.to_string())), ("kind".to_string(), DslValue::String(scene.object(id).map_or("object", |object| scene::operand_kind(object).selection_kind()).into()))];
    if let Some((low, high)) = scene.bounds(id) {
        fields.push(("min".to_string(), vec3_json(low)));
        fields.push(("max".to_string(), vec3_json(high)));
    }
    DslValue::object(fields)
}

/// 🎯️ Feeds the framework selection into the session as one `selection.changed` event (targets = the domain's
/// objects as `{ id, kind, min, max }` records), only where the current state declares that handler.
pub fn inject_selection(session: &mut CadEngagementScratch, scene: &CommitScene, ids: &[String]) -> bool {
    if ids.is_empty() || !accepts_selection(session) {
        return false;
    }
    let targets = DslValue::Array(ids.iter().map(|id| selection_record(scene, id)).collect());
    apply_event(session, "selection.changed", Some(&DslValue::object([("targets".to_string(), targets)])))
}

/// 📞️ The caller a committed callee returns to: its saved context with the call's `outputs` evaluated against the
/// callee's context, and the committed objects offered as the call's result (`faceId`, `wireId`, `wireIds`, `curves`).
pub fn return_from_call(callee: &CadEngagementScratch, committed: &[CadObject]) -> Option<CadEngagementScratch> {
    let mut frames = callee.frames.clone();
    let frame = frames.pop()?;
    let mut caller = CadEngagementScratch { interaction_id: frame.interaction_id.clone(), state: frame.resume_state.clone(), context: frame.context.clone(), pane: callee.pane, last_response: None, frames };
    let empty_vars = HashMap::new();
    if let Some(spec) = spec_by_id(&frame.interaction_id) {
        let outputs = spec.state(&frame.call_state).into_iter().flat_map(|state| state.on.iter()).flat_map(|handler| handler.transitions.iter()).flat_map(|transition| transition.effects.iter()).find_map(|effect| match effect {
            Effect::InteractionCall { interaction, outputs } if *interaction == callee.interaction_id => Some(outputs),
            _ => None,
        });
        let env = ExprEnv { context: &callee.context.0, event: None };
        for output in outputs.into_iter().flatten() {
            let value = evaluate_expr(&output.value, &env, &empty_vars);
            if let (false, Some(field)) = (value.is_null(), context_target_field(&output.target)) {
                caller.context.0.insert(field.to_string(), value);
            }
        }
    }
    let kind_ids = |kind: scene::OperandKind| committed.iter().filter(|object| scene::operand_kind(object) == kind).map(|object| object.id.clone()).collect::<Vec<_>>();
    let (surfaces, wires) = (kind_ids(scene::OperandKind::Surface), kind_ids(scene::OperandKind::Curve));
    let mut offer = |field: &str, value: Option<DslValue>| {
        if let Some(value) = value.filter(|_| caller.context.0.get(field).is_none_or(DslValue::is_null)) {
            caller.context.0.insert(field.to_string(), value);
        }
    };
    offer("faceId", surfaces.first().map(|id| DslValue::String(id.clone())));
    offer("wireId", wires.first().map(|id| DslValue::String(id.clone())));
    offer("wireIds", (!wires.is_empty()).then(|| DslValue::Array(wires.iter().map(|id| DslValue::String(id.clone())).collect())));
    offer("curves", (!wires.is_empty()).then(|| DslValue::Array(wires.iter().map(|id| DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("wire".into()))])).collect())));
    Some(caller)
}

/// 🪧️ The prompt the current state shows: its `selection.prompt`, else the display `label` item in
/// the `prompt` role, else the state name spelled out.
pub fn state_prompt(session: &CadEngagementScratch, terminology: Terminology, locale: Locale) -> String {
    if let Some(spec) = spec_by_id(&session.interaction_id) {
        if let Some(prompt) = spec.state(&session.state).and_then(|state| state.selection.as_ref()).and_then(|selection| selection.prompt.as_ref()) {
            return prompt.resolve(terminology, locale).to_string();
        }
        if let Some(text) = spec.display.states.iter().find(|state| state.state == session.state).and_then(|state| {
            state.items.iter().find_map(|item| match item {
                DisplayItemSpec::Label { role, text, .. } if role.as_deref() == Some("prompt") => Some(text.resolve(terminology, locale).to_string()),
                _ => None,
            })
        }) {
            return text;
        }
    }
    session.state.replace('_', " ")
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    if text.len() < prefix.len() {
        return None;
    }
    let (head, tail) = text.split_at(prefix.len());
    head.eq_ignore_ascii_case(prefix).then_some(tail)
}

/// 📥️ Parses a REPL command line into an `(event_kind, payload)` pair.
///
/// `current_state` is the active engagement session's state (if any) — required to disambiguate a
/// bare numeric line (e.g. `"3.5"`) as a height commit only while a numeric-entry state is active,
/// mirroring premigration's `trySubmitLine` numeric-entry step.
pub fn parse_repl_line(line: &str, current_state: Option<&str>) -> Option<(String, Option<DslValue>)> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix("set.height ") {
        return rest.trim().parse::<f64>().ok().map(|height| ("set.height".into(), Some(DslValue::float(height))));
    }
    if let Some(rest) = trimmed.strip_prefix("dist ") {
        return rest.trim().parse::<f64>().ok().map(|distance| ("set.distance".into(), Some(DslValue::float(distance))));
    }
    if let Some(rest) = strip_prefix_ignore_case(trimmed, "SetHeight") {
        if let Ok(height) = rest.parse::<f64>() {
            return Some(("set.height".into(), Some(DslValue::float(height))));
        }
    }
    if let Some(rest) = strip_prefix_ignore_case(trimmed, "Dist") {
        if let Ok(distance) = rest.parse::<f64>() {
            return Some(("set.distance".into(), Some(DslValue::float(distance))));
        }
    }
    if let Some(rest) = strip_prefix_ignore_case(trimmed, "Set") {
        let digits = rest.find(|character: char| character.is_ascii_digit() || character == '-' || character == '.').unwrap_or(rest.len());
        let (field, number) = rest.split_at(digits);
        if !field.is_empty() && field.chars().all(|character| character.is_ascii_alphabetic()) {
            if let Ok(value) = number.parse::<f64>() {
                return Some((format!("set.{}", field.to_ascii_lowercase()), Some(DslValue::float(value))));
            }
        }
    }
    if current_state.is_some_and(|state| NUMERIC_ENTRY_STATES.contains(&state)) {
        if let Ok(height) = trimmed.parse::<f64>() {
            return Some(("set.height".into(), Some(DslValue::float(height))));
        }
    }
    Some((trimmed.into(), None))
}

/// 🔢️ `parse_repl_line` with the session's own numeric-entry event: a bare number in a state whose
/// spec declares a `set.*` handler becomes that event (`radius` → `set.radius`).
pub fn parse_repl_line_for(line: &str, session: Option<&CadEngagementScratch>) -> Option<(String, Option<DslValue>)> {
    if let (Some(session), Ok(value)) = (session, line.trim().parse::<f64>()) {
        if let Some(event) = numeric_entry_event(session) {
            return Some((event, Some(DslValue::float(value))));
        }
    }
    parse_repl_line(line, session.map(|session| session.state.as_str()))
}
//#endregion 🔖️Statechart

//#region 🔖️CommitRunner
fn commit_primitive_box(kernel: &mut Brep, params: &HashMap<String, DslValue>, name: CadObjectName, next_id: impl Fn(&str) -> String) -> Option<CadObject> {
    let corner_a = params.get("cornerA").and_then(parse_vec3)?;
    let corner_b = params.get("cornerB").and_then(parse_vec3)?;
    let height = params.get("height").and_then(|value| value.as_f64()).unwrap_or(1.0);
    let yaw = params.get("yaw").and_then(|value| value.as_f64()).unwrap_or(0.0);
    let low = if yaw == 0.0 { [corner_a[0].min(corner_b[0]), corner_a[1].min(corner_b[1]), corner_a[2].min(corner_b[2])] } else { corner_a };
    let width = (corner_b[0] - corner_a[0]).abs().max(0.05);
    let depth = (corner_b[1] - corner_a[1]).abs().max(0.05);
    let solid = kernel.box_prim(width, depth, height.max(0.05)).ok()?;
    Some(CadObject {
        id: next_id("object"),
        label: name,
        typology: "spatial.shape.primitive.box".into(),
        visible: true,
        locked: false,
        origin: low,
        orientation: Some([0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()]),
        scale: None,
        mesh_url: None,
        extent: Some([width, depth, height.max(0.05)]),
        solid_handle: Some(solid.0.clone()),
        primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
    })
}

/// 🌿️ Generic commit for the "2 points + height" family (a wall is a bar centered on its segment, as the TS `constructLinearPrism`) shared by every `aec.building.energy`,
/// `aec.building.structure.classic`, and `aec.building.structure.fem.*` construction interaction
/// (`commit.operation.action` ending in `From2PointsAndHeight`/`FromSurface`) — differentiated only
/// by the `typology` commit param.
fn commit_from_2_points_and_height(kernel: &mut Brep, params: &HashMap<String, DslValue>, name: &CadObjectName, next_id: impl Fn(&str) -> String) -> Option<CadObject> {
    let typology = params.get("typology").and_then(|value| value.as_str()).unwrap_or("").to_string();
    let lower = typology.to_lowercase();
    let point_a = params.get("pointA").and_then(parse_vec3)?;
    let height = params.get("height").and_then(|value| value.as_f64()).unwrap_or(3.0);

    if lower.contains("column") {
        let radius = 0.25;
        let solid = kernel.cylinder_prim(radius, height.max(0.05)).ok()?;
        return Some(CadObject {
            id: next_id("object"),
            label: name.clone(),
            typology,
            visible: true,
            locked: false,
            origin: point_a,
            orientation: Some([0.0, 0.0, 0.0, 1.0]),
            scale: None,
            mesh_url: None,
            extent: Some([radius * 2.0, radius * 2.0, height.max(0.05)]),
            solid_handle: Some(solid.0.clone()),
            primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
        });
    }

    let point_b = params.get("pointB").and_then(parse_vec3)?;
    let span = (point_b[0] - point_a[0]).hypot(point_b[1] - point_a[1]);
    let plan_side = |delta: f64| if delta == 0.0 { 0.2 } else { delta.abs() };
    let bar_depth = if lower.contains("window") {
        Some(0.05)
    } else if lower.contains("wall") {
        Some(0.2)
    } else {
        None
    };
    if bar_depth.is_some() && span == 0.0 {
        return None;
    }
    let (width, depth, solid_height) = match bar_depth {
        Some(depth) => (span, depth, height.max(0.05)),
        None => (plan_side(point_b[0] - point_a[0]), plan_side(point_b[1] - point_a[1]), height.max(0.05)),
    };
    let solid = kernel.box_prim(width, depth, solid_height).ok()?;
    let (origin, orientation) = match bar_depth {
        Some(depth) => {
            let (dx, dy) = (point_b[0] - point_a[0], point_b[1] - point_a[1]);
            let length = dx.hypot(dy).max(f64::EPSILON);
            ([point_a[0] + dy / length * 0.5 * depth, point_a[1] - dx / length * 0.5 * depth, point_a[2]], quaternion_from_x_to([dx, dy, 0.0]))
        }
        None => ([point_a[0].min(point_b[0]), point_a[1].min(point_b[1]), point_a[2]], [0.0, 0.0, 0.0, 1.0]),
    };
    Some(CadObject {
        id: next_id("object"),
        label: name.clone(),
        typology,
        visible: true,
        locked: false,
        origin,
        orientation: Some(orientation),
        scale: None,
        mesh_url: None,
        extent: Some([width, depth, solid_height]),
        solid_handle: Some(solid.0.clone()),
        primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
    })
}

/// 🧱️ One solid object sized by `extent` at `origin` — the persisted shape every committed solid takes
/// (`CadObjectSpec` carries typology + placement + extent; `typology_brep_mesh` rebuilds the kernel
/// primitive from those at render time, so the ephemeral handle minted here only seeds the first
/// tessellation).
fn solid_object(kernel: &mut Brep, typology: &str, label: CadObjectName, origin: [f64; 3], extent: [f64; 3], orientation: [f64; 4], next_id: impl Fn(&str) -> String) -> Option<CadObject> {
    let extent = [extent[0].max(0.02), extent[1].max(0.02), extent[2].max(0.02)];
    let solid = match semio_s_artifact_cad_cad_inferences::typology_mesh_kind(typology) {
        "cylinder" => kernel.cylinder_prim(extent[0].max(extent[1]) * 0.5, extent[2]).ok()?,
        "sphere" => kernel.sphere_prim(extent[0].max(extent[1]).max(extent[2]) * 0.5).ok()?,
        _ => kernel.box_prim(extent[0], extent[1], extent[2]).ok()?,
    };
    Some(CadObject {
        id: next_id("object"),
        label,
        typology: typology.into(),
        visible: true,
        locked: false,
        origin,
        orientation: Some(orientation),
        scale: None,
        mesh_url: None,
        extent: Some(extent),
        solid_handle: Some(solid.0.clone()),
        primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
    })
}

/// 🧭️ Unit quaternion (x, y, z, w) rotating +X onto `direction` — yaw about Z then pitch about the
/// rotated Y, which is how a bar-shaped solid (beam, railing, line thickness) follows a segment.
pub fn quaternion_from_x_to(direction: [f64; 3]) -> [f64; 4] {
    let length = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
    if length <= f64::EPSILON {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let yaw = direction[1].atan2(direction[0]);
    let pitch = -(direction[2] / length).asin();
    let (sy, cy) = (yaw * 0.5).sin_cos();
    let (sp, cp) = (pitch * 0.5).sin_cos();
    [-sy * sp, cy * sp, sy * cp, cy * cp]
}

/// 📏️ A bar of `thickness × thickness` cross-section from `p0` to `p1` — the persisted shape of a
/// line-like result (a `curve.line`, a placed beam/railing, one polyline segment).
fn bar_object(kernel: &mut Brep, typology: &str, label: CadObjectName, p0: [f64; 3], p1: [f64; 3], thickness: [f64; 2], next_id: impl Fn(&str) -> String) -> Option<CadObject> {
    let direction = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let length = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
    if length <= 1e-6 {
        return None;
    }
    solid_object(kernel, typology, label, p0, [length, thickness[0], thickness[1]], quaternion_from_x_to(direction), next_id)
}

fn context_points_list(context: &HashMap<String, DslValue>) -> Vec<[f64; 3]> {
    context.get("points").and_then(|value| value.as_array()).map(|points| points.iter().filter_map(parse_vec3).collect()).unwrap_or_default()
}

fn context_named_point(context: &HashMap<String, DslValue>, key: &str) -> Option<[f64; 3]> {
    context.get("points").and_then(|points| points.get(key)).and_then(parse_vec3)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// 📈️ One bar per consecutive point pair (closed polylines add the closing segment) — a polyline is
/// persisted as N segment solids sharing one label prefix, the shape `CadObjectSpec` can carry today.
fn polyline_objects(kernel: &mut Brep, typology: &str, name: &CadObjectName, points: &[[f64; 3]], closed: bool, next_id: &impl Fn(&str) -> String) -> Vec<CadObject> {
    let mut objects = Vec::new();
    let mut pairs: Vec<([f64; 3], [f64; 3])> = points.windows(2).map(|pair| (pair[0], pair[1])).collect();
    if closed && points.len() > 2 {
        pairs.push((points[points.len() - 1], points[0]));
    }
    for (index, (p0, p1)) in pairs.into_iter().enumerate() {
        if let Some(object) = bar_object(kernel, typology, name.with_part(u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1)), p0, p1, [0.02, 0.02], next_id) {
            objects.push(object);
        }
    }
    objects
}

/// 🎯️ What a committed session asks the document to do.
#[derive(Clone, Debug, PartialEq)]
pub enum CommitOutcome {
    /// 🧱️ New parametric objects for the session's pane.
    Objects(Vec<CadObject>),
    /// 🚚️ Move the selected `targets` by `delta`.
    Move { targets: Vec<String>, delta: [f64; 3] },
    /// 📋️ Duplicate the selected `targets`, the copies offset by `delta`.
    Copy { targets: Vec<String>, delta: [f64; 3] },
    /// 🌀️ Rotate the selected `targets` about `axis` by `angle` (radians).
    Rotate { targets: Vec<String>, axis: [f64; 3], angle: f64 },
    /// ⚖️ Scale the selected `targets` by `factors`.
    Scale { targets: Vec<String>, factors: [f64; 3] },
    /// 🔁️ A topology edit: objects created (parametric or carrying exact owned topology) and objects consumed.
    Replace(Replacement),
    /// 📏️ A measure: nothing changes in the document, the HUD shows the value.
    Measured(Measurement),
    /// 📞️ A caller whose result is the one its callee already committed.
    Delegated,
    /// 🚫️ The operands cannot take this commit (a cutter that misses, a kernel refusal); the session closes and the HUD says why.
    Rejected(String),
}

/// 🎯️ The selected object ids under context field `field`: `{ id, kind }` records or bare id strings.
fn context_ids(context: &HashMap<String, DslValue>, field: &str) -> Vec<String> {
    context.get(field).and_then(|value| value.as_array()).map(|targets| targets.iter().filter_map(target_id).collect()).unwrap_or_default()
}

fn context_targets(context: &HashMap<String, DslValue>) -> Vec<String> {
    context_ids(context, "targets")
}

/// 📨️ Everything a commit family reads: the scene, the session context, the evaluated commit params, the typology
/// and name a result takes, and the id source.
pub(crate) struct Request<'a, F: Fn(&str) -> String> {
    pub scene: &'a CommitScene,
    pub context: &'a HashMap<String, DslValue>,
    pub params: &'a HashMap<String, DslValue>,
    pub typology: &'a str,
    pub name: &'a CadObjectName,
    pub next_id: &'a F,
}

fn rejected(result: Result<CommitOutcome, String>) -> CommitOutcome {
    result.unwrap_or_else(CommitOutcome::Rejected)
}

/// 🔁️ The union of two optional edits (a curve part and a solid part of one selection).
fn merge_edits(curves: Option<(Vec<scene::Wire>, Vec<CreatedObject>)>, solids: Option<(Vec<String>, Vec<CreatedObject>)>) -> Result<CommitOutcome, String> {
    let (mut consumed, mut created) = (Vec::new(), Vec::new());
    if let Some((wires, objects)) = curves {
        consumed.extend(wires.into_iter().flat_map(|wire| wire.ids));
        created.extend(objects);
    }
    if let Some((ids, objects)) = solids {
        consumed.extend(ids);
        created.extend(objects);
    }
    if created.is_empty() && consumed.is_empty() {
        return Err("select curves or solids".into());
    }
    Ok(CommitOutcome::Replace(Replacement::new(created, consumed)))
}

/// 🍴️ `command.finish` dispatches by the commit's `resultKind` param, reading whatever context fields
/// that interaction's machine populated (`points.<key>`, `radius`, `height`, `angle`, …).
fn commit_command_finish(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Option<CommitOutcome> {
    let (params, context, name, next_id) = (request.params, request.context, request.name, request.next_id);
    let Some(result_kind) = params.get("resultKind").and_then(|value| value.as_str()) else {
        return Some(CommitOutcome::Delegated);
    };
    let radius_of = |center: [f64; 3]| context.get("radius").and_then(|value| value.as_f64()).or_else(|| context_named_point(context, "radiusPoint").map(|point| distance(point, center))).unwrap_or(1.0).max(0.02);
    match result_kind {
        "sphere" => {
            let center = context_named_point(context, "center")?;
            let radius = radius_of(center);
            let object = solid_object(kernel, "spatial.shape.solid.sphere", name.clone(), center, [radius * 2.0; 3], [0.0, 0.0, 0.0, 1.0], next_id)?;
            Some(CommitOutcome::Objects(vec![object]))
        }
        "cylinder" => {
            let base = context_named_point(context, "base")?;
            let radius = radius_of(base);
            let height = context.get("height").and_then(|value| value.as_f64()).or_else(|| context_named_point(context, "end").map(|end| (end[2] - base[2]).abs().max(distance(end, base)))).unwrap_or(1.0).max(0.02);
            let object = solid_object(kernel, "spatial.shape.solid.cylinder", name.clone(), base, [radius * 2.0, radius * 2.0, height], [0.0, 0.0, 0.0, 1.0], next_id)?;
            Some(CommitOutcome::Objects(vec![object]))
        }
        "plane" => {
            let a = context_named_point(context, "cornerA")?;
            let b = context_named_point(context, "cornerB")?;
            let origin = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
            let object = solid_object(kernel, "spatial.shape.surface.plane", name.clone(), origin, [(b[0] - a[0]).abs(), (b[1] - a[1]).abs(), 0.02], [0.0, 0.0, 0.0, 1.0], next_id)?;
            Some(CommitOutcome::Objects(vec![object]))
        }
        "circle" | "arc" => {
            let center = context_named_point(context, "center")?;
            let radius = if result_kind == "arc" { context_named_point(context, "start").map(|start| distance(start, center)).unwrap_or(1.0).max(0.02) } else { radius_of(center) };
            let sweep = if result_kind == "arc" {
                let start = context_named_point(context, "start")?;
                let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
                let end_angle = context.get("angle").and_then(|value| value.as_f64()).map(|degrees| start_angle + degrees.to_radians()).or_else(|| context_named_point(context, "end").map(|end| (end[1] - center[1]).atan2(end[0] - center[0])))?;
                let mut sweep = end_angle - start_angle;
                if sweep <= 0.0 {
                    sweep += std::f64::consts::TAU;
                }
                (start_angle, sweep)
            } else {
                (0.0, std::f64::consts::TAU)
            };
            let segments = ((sweep.1 / std::f64::consts::TAU) * 32.0).ceil().max(2.0) as usize;
            let points: Vec<[f64; 3]> = (0..=segments).map(|index| {
                let angle = sweep.0 + sweep.1 * (index as f64 / segments as f64);
                [center[0] + radius * angle.cos(), center[1] + radius * angle.sin(), center[2]]
            }).collect();
            let typology = if result_kind == "arc" { "spatial.shape.curve.arc" } else { "spatial.shape.curve.circle" };
            let objects = polyline_objects(kernel, typology, name, &points, false, &next_id);
            (!objects.is_empty()).then_some(CommitOutcome::Objects(objects))
        }
        "curve" | "interpolateCurve" => {
            let points = context_points_list(context);
            let typology = if result_kind == "curve" { "spatial.shape.curve.control-point-curve" } else { "spatial.shape.curve.interpolate-curve" };
            let objects = polyline_objects(kernel, typology, name, &points, false, &next_id);
            (!objects.is_empty()).then_some(CommitOutcome::Objects(objects))
        }
        "mirror" => {
            let targets = context_targets(context);
            let a = context_named_point(context, "mirrorStart")?;
            let b = context_named_point(context, "mirrorEnd")?;
            let normal = [-(b[1] - a[1]), b[0] - a[0], 0.0];
            let length = (normal[0] * normal[0] + normal[1] * normal[1]).sqrt();
            if length <= 1e-9 || targets.is_empty() {
                return Some(CommitOutcome::Rejected("mirror needs a mirror line and a selection".into()));
            }
            let unit = [normal[0] / length, normal[1] / length, 0.0];
            let anchor = context.get("cursor").and_then(parse_vec3).unwrap_or(a);
            let signed = (anchor[0] - a[0]) * unit[0] + (anchor[1] - a[1]) * unit[1];
            Some(CommitOutcome::Copy { targets, delta: [-2.0 * signed * unit[0], -2.0 * signed * unit[1], 0.0] })
        }
        "booleanUnion" => Some(rejected(solids::boolean(kernel, request, solids::Boolean::Union))),
        "booleanIntersection" => Some(rejected(solids::boolean(kernel, request, solids::Boolean::Intersection))),
        "booleanDifference" => Some(rejected(solids::boolean(kernel, request, solids::Boolean::Difference))),
        "split" | "trim" => {
            let trim = result_kind == "trim";
            let (cutters, targets) = (context_ids(context, "cutters"), context_ids(context, if trim { "trimmedObjects" } else { "splitObjects" }));
            Some(rejected(solids::cutting_planes(request.scene, &cutters).and_then(|planes| {
                let typology = request.typology;
                let on_curves = if trim { curves::trim_wires(kernel, request.scene, &targets, &planes, typology, name, next_id)?.map(|outcome| match outcome {
                    CommitOutcome::Replace(replacement) => (replacement.consumed, replacement.created),
                    _ => (Vec::new(), Vec::new()),
                }) } else { curves::split_wires(kernel, request.scene, &targets, &planes, typology, name, next_id)?.map(|(wires, created)| (wires.into_iter().flat_map(|wire| wire.ids).collect(), created)) };
                let on_solids = solids::cut_targets(kernel, request, &targets, &planes, trim)?;
                let (consumed, created): (Vec<String>, Vec<CreatedObject>) = on_curves.into_iter().chain(on_solids).fold((Vec::new(), Vec::new()), |(mut consumed, mut created), (ids, objects)| {
                    consumed.extend(ids);
                    created.extend(objects);
                    (consumed, created)
                });
                if consumed.is_empty() {
                    return Err("select curves or solids to cut".into());
                }
                Ok(CommitOutcome::Replace(Replacement::new(created, consumed)))
            })))
        }
        "fillet" | "chamfer" => {
            let (first, second) = (context_ids(context, "firstCurve"), context_ids(context, "secondCurve"));
            let size = |key: &str| context.get(key).and_then(|value| value.as_f64());
            Some(rejected(curves::corner_wire(kernel, request.scene, (first.as_slice(), second.as_slice()), size("radius"), size("distance"), request.typology, name, next_id, result_kind == "fillet")))
        }
        "explode" => {
            let targets = context_ids(context, "targets");
            let curve_part = match curves::explode_wires(kernel, request.scene, &targets, request.typology, name, next_id) {
                Ok(outcome) => outcome,
                Err(reason) => return Some(CommitOutcome::Rejected(reason)),
            };
            let solid_part = match solids::explode_solids(request, &targets) {
                Ok(outcome) => outcome,
                Err(reason) => return Some(CommitOutcome::Rejected(reason)),
            };
            let (mut consumed, mut created) = (Vec::new(), Vec::new());
            for outcome in curve_part.into_iter().chain(solid_part) {
                if let CommitOutcome::Replace(replacement) = outcome {
                    consumed.extend(replacement.consumed);
                    created.extend(replacement.created);
                }
            }
            Some(if created.is_empty() { CommitOutcome::Rejected("select curves or solids to explode".into()) } else { CommitOutcome::Replace(Replacement::new(created, consumed)) })
        }
        "join" => Some(rejected(curves::join_wires(kernel, request.scene, &context_ids(context, "targets"), request.typology, name, next_id))),
        "loftedSurface" => Some(rejected(surfaces::loft(kernel, request))),
        "sweptSurface" => Some(rejected(if params.get("commandId").and_then(|value| value.as_str()) == Some("surface.sweep2") { surfaces::sweep2(kernel, request) } else { surfaces::sweep1(kernel, request) })),
        "networkSurface" => Some(rejected(surfaces::network(kernel, request))),
        "extrusion" => Some(rejected(surfaces::extrude_curves(kernel, request))),
        other => Some(CommitOutcome::Rejected(format!("unknown command.finish result {other}"))),
    }
}

/// 🟫️ The base plate of a surface: a slab over the surface's rectangle, `height` thick (default 25 cm).
fn base_plate_from_surface(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Option<CommitOutcome> {
    let context = request.context;
    let corners = context.get("faceId").and_then(|value| value.as_str()).and_then(|id| request.scene.plane_corners(id)).map(|[a, _, c, _]| (a, c)).or_else(|| Some((context_named_point(context, "cornerA")?, context_named_point(context, "cornerB")?)))?;
    let (a, b) = corners;
    let height = context.get("height").and_then(|value| value.as_f64()).unwrap_or(0.25);
    let origin = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let extent = [(b[0] - a[0]).abs(), (b[1] - a[1]).abs(), height];
    let object = solid_object(kernel, request.params.get("typology").and_then(|value| value.as_str()).unwrap_or("energy.energy.baseplate"), request.name.clone(), origin, extent, [0.0, 0.0, 0.0, 1.0], request.next_id)?;
    Some(CommitOutcome::Objects(vec![object]))
}

/// 🎯️ Runs the spec's `commit.operation` against the session context — every commit family the
/// model-definition assets declare: `primitive.createBoxFromCorners`, the `*From2PointsAndHeight`/
/// `*FromSurface` constructions, `curve.line`/`curve.polyline`, `command.finish` result kinds, the `transform.*`
/// verbs on the injected selection, and the topology edits, constructions and measures over the scene's operands.
pub fn commit_session(kernel: &mut Brep, session: &CadEngagementScratch, scene: &CommitScene, label_count: usize, next_id: impl Fn(&str) -> String) -> Option<CommitOutcome> {
    let spec = spec_by_id(&session.interaction_id)?;
    let env = ExprEnv { context: &session.context.0, event: None };
    let empty_vars = HashMap::new();
    let params: HashMap<String, DslValue> = spec.commit.operation.params.iter().map(|(key, value)| (key.clone(), evaluate_expr(value, &env, &empty_vars))).collect();
    let action = spec.commit.operation.action.as_str();
    let name = CadObjectName::Interaction { interaction_id: spec.id.clone(), ordinal: u32::try_from(label_count).unwrap_or(u32::MAX).saturating_add(1), part: None };
    let typology = spec.produces.typology.clone().unwrap_or_else(|| format!("spatial.shape.{}", spec.id));
    let context = &session.context.0;
    let request = Request { scene, context, params: &params, typology: &typology, name: &name, next_id: &next_id };
    if action == "primitive.createBoxFromCorners" {
        return commit_primitive_box(kernel, &params, name.clone(), &next_id).map(|object| CommitOutcome::Objects(vec![object]));
    }
    if action == "energy.energy.constructBasePlateFromSurface" {
        return base_plate_from_surface(kernel, &request);
    }
    if action == "curve.line" || action == "building.building.placeBeamFrom2PointsAndHeight" || action == "building.building.placeRailingFrom2PointsAndHeight" {
        let p0 = params.get("p0").and_then(parse_vec3).or_else(|| context_named_point(context, "start"))?;
        let p1 = params.get("p1").and_then(parse_vec3).or_else(|| context_named_point(context, "end"))?;
        let lower = typology.to_lowercase();
        let thickness = if lower.contains("beam") { [0.3, 0.3] } else if lower.contains("railing") { [0.05, 1.0] } else { [0.02, 0.02] };
        return bar_object(kernel, &typology, name.clone(), p0, p1, thickness, &next_id).map(|object| CommitOutcome::Objects(vec![object]));
    }
    if action.ends_with("From2PointsAndHeight") || action.ends_with("FromSurface") {
        return commit_from_2_points_and_height(kernel, &params, &name, &next_id).map(|object| CommitOutcome::Objects(vec![object]));
    }
    if action == "command.finish" {
        return commit_command_finish(kernel, &request);
    }
    if action == "curve.polyline" {
        let points = context_points_list(context);
        let closed = context.get("closed").and_then(|value| value.as_bool()).unwrap_or(false);
        let objects = polyline_objects(kernel, &typology, &name, &points, closed, &next_id);
        return (!objects.is_empty()).then_some(CommitOutcome::Objects(objects));
    }
    if action == "transform.move" || action == "transform.copy" {
        let targets = context_targets(context);
        let from = context_named_point(context, "from")?;
        let to = context_named_point(context, "to")?;
        let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        return Some(if action == "transform.copy" { CommitOutcome::Copy { targets, delta } } else { CommitOutcome::Move { targets, delta } });
    }
    if action == "transform.rotate" {
        let targets = context_targets(context);
        let center = context_named_point(context, "center")?;
        let angle = context.get("angle").and_then(|value| value.as_f64()).map(f64::to_radians).or_else(|| {
            let a = context_named_point(context, "referenceA")?;
            let b = context_named_point(context, "referenceB")?;
            Some((b[1] - center[1]).atan2(b[0] - center[0]) - (a[1] - center[1]).atan2(a[0] - center[0]))
        })?;
        return Some(CommitOutcome::Rotate { targets, axis: [0.0, 0.0, 1.0], angle });
    }
    if action == "transform.scale3d" || action == "transform.scale1d" {
        let targets = context_targets(context);
        let factor = context.get("factor").and_then(|value| value.as_f64()).or_else(|| {
            let origin = context_named_point(context, "origin")?;
            let a = context_named_point(context, "axisPoint").or_else(|| context_named_point(context, "referenceA"))?;
            let b = context_named_point(context, "referenceB")?;
            let base = distance(a, origin);
            (base > 1e-9).then(|| distance(b, origin) / base)
        })?;
        let factors = if action == "transform.scale1d" { [factor, 1.0, 1.0] } else { [factor; 3] };
        return Some(CommitOutcome::Scale { targets, factors });
    }
    Some(match action {
        "feature.offsetFaces" => rejected(surfaces::offset_surfaces(&request)),
        "feature.extrudeWireToSolid" => rejected(surfaces::extrude_wire_to_solid(kernel, &request)),
        "entity.createAnchor" => rejected(measures::create_anchor(&request)),
        "measure.vertexDistance" => rejected(measures::vertex_distance(&request)),
        "measure.faceArea" => rejected(measures::face_area(kernel, &request)),
        "measure.solidVolume" => rejected(measures::solid_volume(kernel, &request)),
        other => CommitOutcome::Rejected(format!("unknown commit action {other}")),
    })
}

/// 🏁️ What committing a session produced: every outcome in order (a delegating caller commits after its callee), and
/// the caller left waiting in a state of its own when the callee returned to one that is not yet committable.
#[derive(Clone, Debug, PartialEq)]
pub struct CommitRun {
    pub outcomes: Vec<CommitOutcome>,
    pub resumed: Option<CadEngagementScratch>,
}

fn outcome_objects(outcome: &CommitOutcome) -> Vec<CadObject> {
    match outcome {
        CommitOutcome::Objects(objects) => objects.clone(),
        CommitOutcome::Replace(replacement) => replacement.created.iter().map(|created| created.object.clone()).collect(),
        _ => Vec::new(),
    }
}

/// 🏁️ Commits `session`, then every caller it returns to while the caller is itself committable. A rejected step ends the run.
pub fn commit_run(kernel: &mut Brep, session: &CadEngagementScratch, scene: &CommitScene, label_count: usize, next_id: impl Fn(&str) -> String) -> CommitRun {
    let (mut current, mut scene, mut produced) = (session.clone(), scene.clone(), 0usize);
    let mut run = CommitRun { outcomes: Vec::new(), resumed: None };
    loop {
        let outcome = commit_session(kernel, &current, &scene, label_count + produced, &next_id).unwrap_or_else(|| CommitOutcome::Rejected("nothing to commit".into()));
        let created = outcome_objects(&outcome);
        let rejected = matches!(outcome, CommitOutcome::Rejected(_));
        run.outcomes.push(outcome);
        scene = scene.with_created(&created);
        produced += created.len();
        let Some(caller) = (!rejected).then(|| return_from_call(&current, &created)).flatten() else { break };
        if !can_commit(&caller) {
            run.resumed = Some(caller);
            break;
        }
        current = caller;
    }
    run
}

/// 🧱️ The first object a committed session produces — the shape the single-object tests read.
#[cfg(test)]
pub(crate) fn commit_object(kernel: &mut Brep, session: &CadEngagementScratch, label_count: usize, next_id: impl Fn(&str) -> String) -> Option<CadObject> {
    match commit_session(kernel, session, &CommitScene::default(), label_count, next_id)? {
        CommitOutcome::Objects(objects) => objects.into_iter().next(),
        _ => None,
    }
}
//#endregion 🔖️CommitRunner

//#region 🔖️Preview
fn opt_string_value(value: &Option<String>) -> DslValue {
    value.clone().map_or(DslValue::Null, DslValue::String)
}

fn display_item_to_json(item: &DisplayItemSpec, env: &ExprEnv<'_>, vars: &HashMap<String, DslValue>, terminology: Terminology, locale: Locale) -> Option<DslValue> {
    match item {
        DisplayItemSpec::Point { id, role, position, .. } => {
            let position = evaluate_expr(position, env, vars);
            if position.is_null() {
                return None;
            }
            Some(DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("point".into())), ("role".to_string(), opt_string_value(role)), ("position".to_string(), position)]))
        }
        DisplayItemSpec::Label { id, role, text, position, .. } => {
            let position = evaluate_expr(position, env, vars);
            Some(DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("label".into())), ("role".to_string(), opt_string_value(role)), ("text".to_string(), DslValue::String(text.resolve(terminology, locale).to_string())), ("position".to_string(), position)]))
        }
        DisplayItemSpec::Segment { id, role, from, to, .. } => {
            let from = evaluate_expr(from, env, vars);
            let to = evaluate_expr(to, env, vars);
            if from.is_null() || to.is_null() {
                return None;
            }
            Some(DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("segment".into())), ("role".to_string(), opt_string_value(role)), ("from".to_string(), from), ("to".to_string(), to)]))
        }
        DisplayItemSpec::LinearHandle { id, role, axis, origin, .. } => {
            let origin = evaluate_expr(origin, env, vars);
            if origin.is_null() {
                return None;
            }
            Some(DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("linear-handle".into())), ("role".to_string(), opt_string_value(role)), ("axis".to_string(), vec3_json(*axis)), ("origin".to_string(), origin)]))
        }
        DisplayItemSpec::BoxPreview { id, role, corner_a, corner_b, height, yaw } => {
            let corner_a = evaluate_expr(corner_a, env, vars);
            let corner_b = evaluate_expr(corner_b, env, vars);
            if corner_a.is_null() || corner_b.is_null() {
                return None;
            }
            let height = evaluate_expr(height, env, vars);
            let mut fields = vec![("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("box-preview".into())), ("role".to_string(), opt_string_value(role)), ("cornerA".to_string(), corner_a), ("cornerB".to_string(), corner_b), ("height".to_string(), height)];
            if let Some(yaw) = yaw.as_ref().map(|yaw| evaluate_expr(yaw, env, vars)).filter(|yaw| !yaw.is_null()) {
                fields.push(("yaw".to_string(), yaw));
            }
            Some(DslValue::object(fields))
        }
        DisplayItemSpec::EntityHighlight { id, role, geometry_entity_kind, entity_id, .. } => {
            let entity_id = evaluate_expr(entity_id, env, vars);
            if entity_id.is_null() {
                return None;
            }
            Some(DslValue::object([
                ("id".to_string(), DslValue::String(id.clone())),
                ("kind".to_string(), DslValue::String("entity-highlight".into())),
                ("role".to_string(), opt_string_value(role)),
                ("geometryEntityKind".to_string(), DslValue::String(geometry_entity_kind.clone())),
                ("entityId".to_string(), entity_id),
            ]))
        }
        DisplayItemSpec::Curve { id, role, .. } => Some(DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("curve".into())), ("role".to_string(), opt_string_value(role))])),
        DisplayItemSpec::Mesh { id, role, .. } => Some(DslValue::object([("id".to_string(), DslValue::String(id.clone())), ("kind".to_string(), DslValue::String("mesh".into())), ("role".to_string(), opt_string_value(role))])),
        DisplayItemSpec::Preview { id, role, preview_kind, params, .. } => {
            let evaluated_params: Vec<(String, DslValue)> = params.iter().map(|(key, value)| (key.clone(), evaluate_expr(value, env, vars))).collect();
            Some(DslValue::object([
                ("id".to_string(), DslValue::String(id.clone())),
                ("kind".to_string(), DslValue::String("preview".into())),
                ("role".to_string(), opt_string_value(role)),
                ("previewKind".to_string(), opt_string_value(preview_kind)),
                ("params".to_string(), DslValue::Object(evaluated_params)),
            ]))
        }
    }
}

pub fn preview_display_items(session: &CadEngagementScratch, terminology: Terminology, locale: Locale) -> Vec<DslValue> {
    let Some(spec) = spec_by_id(&session.interaction_id) else {
        return Vec::new();
    };
    let Some(display_state) = spec.display.states.iter().find(|state| state.state == session.state) else {
        return Vec::new();
    };
    let env = ExprEnv { context: &session.context.0, event: None };
    let empty_vars = HashMap::new();
    display_state.items.iter().filter_map(|item| display_item_to_json(item, &env, &empty_vars, terminology, locale)).collect()
}
//#endregion 🔖️Preview

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
