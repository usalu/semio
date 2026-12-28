//! 🎮️ CAD interaction statechart — a generic interpreter over every `spatial.interaction` JSON asset
//! under `📚️examples/🖼️assets/🏗️modelDefinitions/*/🕹️interactions/` (61 assets across eight model
//! definitions, all embedded at build time), plus the commit-action runner mapping each spec's
//! `commit.operation.action` onto the document (`CommitOutcome`). There is no hand-written
//! statechart any more: the four `aec.building` placements that used to be bespoke are the
//! `placeWall`/`placeBeam`/`placeColumn`/`placeSlab` assets like every other interaction.


use semio_s_artifact_cad_cad_model::{geometry::CadObject, geometry::CadObjectName};
use semio_s_artifact_cad_cad_interaction_spec::{as_point, evaluate_expr, truthy, DefinitionPass, DefinitionSpec, DisplayItemSpec, EdgeBlendShape, Effect, Expr, ExprEnv, ExprPathRoot, ExprPathSegment, ExprPathTarget, InteractionSpec, ReleaseSpec, StateDefSpec, TransitionSpec};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;

use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_3d_brep_engine::Brep;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

#[path = "⌨️line/🦀️.rs"]
pub mod line;
#[path = "🔎️index/🦀️.rs"]
pub mod index;
#[path = "🖼️display/🦀️.rs"]
pub mod display;
#[path = "🔮️result/🦀️.rs"]
pub mod result;
#[path = "👻️ghost/🦀️.rs"]
pub mod ghost;
#[path = "⌨️typed/🦀️.rs"]
mod typed;
#[path = "🧭️preview-frame/🦀️.rs"]
mod preview_frame;
pub use preview_frame::preview_to_world;

pub use semio_s_artifact_cad_cad_interaction_commits::solid_tools::{parameters, reshape_parameter, SHAPE_ATTRIBUTE};
pub use semio_s_artifact_cad_cad_interaction_commits::{annotations, measures, operands, results, scene, wires, work_plane};
use semio_s_artifact_cad_cad_interaction_commits::{edge_blends, edits, hosts, parts, perform, quantities, Request, distance, parse_vec3, target_id, vec3_json};
#[cfg(test)]
use semio_s_artifact_cad_cad_interaction_commits::{commit_command_finish, commit_primitive_box, construct, curves, solid_object, surfaces, transforms};
#[cfg(test)]
use semio_framework_3d_brep_engine::{BrepKernel, CurvePiece};

pub use semio_s_artifact_cad_cad_interaction_commits::{quantities::exact_measures, quantities::surface_area, CommitOutcome, CommitRefusal, CommitScene, Copied, CreatedObject, Measurement, Quantity, RefusalReason, Replacement};
pub use typed::{fold_name, mark_value, named_value, offered_values, remember_value, step_value, typed_value, value_names, value_title, NamedValue, OfferedValue, TypedValue};
#[cfg(test)]
use typed::offered_scalar_entries;
use typed::{typed_entry, TypedEntry};
pub use display::{Mark, PreviewAnnotation, ReadoutRow, Tone, ViewportPreview};
pub use index::{scene_index, AttachedScene, SceneIndex, SnapKind, SnapOff};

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
    /// ↩️ The state the tool was confirmed in, while it is in its final one.
    #[value(default)]
    pub confirmed_in: Option<String>,
    #[value(skip)]
    pub scene: AttachedScene,
    /// 🔮️ The result of the tool's commit as far as it is computed, held beside the persisted state like the scene.
    #[value(skip)]
    pub result: result::AttachedResult,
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

/// 🗂️ One spec with its states, display blocks and guards keyed by name.
pub(crate) struct Compiled<'s> {
    spec: &'s InteractionSpec,
    states: HashMap<&'s str, &'s StateDefSpec>,
    displays: HashMap<&'s str, &'s [DisplayItemSpec]>,
    guards: HashMap<&'s str, &'s Expr>,
    uses_scene: bool,
    /// 🎨️ The shape of the interaction's `scene.edgeBlend` effect, where it has one.
    edge_blend: Option<EdgeBlendShape>,
}

impl<'s> Compiled<'s> {
    pub(crate) fn new(spec: &'s InteractionSpec) -> Self {
        let handlers = || spec.machine.states.iter().flat_map(|state| state.on.iter());
        let uses_scene = handlers().any(|handler| handler.event == "selection.changed") || handlers().flat_map(|handler| handler.transitions.iter()).flat_map(|transition| transition.effects.iter()).any(|effect| matches!(effect, Effect::SceneSnap { .. } | Effect::SceneHost { .. } | Effect::SceneWires { .. }))
            || spec.display.states.iter().flat_map(|state| state.items.iter()).any(|item| matches!(item, DisplayItemSpec::EntityHighlight { .. } | DisplayItemSpec::Result { .. }));
        Self {
            spec,
            states: spec.machine.states.iter().map(|state| (state.name.as_str(), state)).collect(),
            displays: spec.display.states.iter().map(|state| (state.state.as_str(), state.items.as_slice())).collect(),
            guards: spec.guards.iter().map(|guard| (guard.name.as_str(), &guard.expr)).collect(),
            uses_scene,
            edge_blend: handlers().flat_map(|handler| handler.transitions.iter()).flat_map(|transition| transition.effects.iter()).find_map(|effect| match effect {
                Effect::SceneEdgeBlend { shape, .. } => Some(*shape),
                _ => None,
            }),
        }
    }

    fn state(&self, name: &str) -> Option<&'s StateDefSpec> {
        self.states.get(name).copied()
    }

    pub(crate) fn definitions(&self) -> &'s [DefinitionSpec] {
        &self.spec.definitions
    }

    pub(crate) fn display(&self, state: &str) -> &'s [DisplayItemSpec] {
        self.displays.get(state).copied().unwrap_or_default()
    }

    /// 🛂️ Evaluates the guard `name`, within the caller's definition pass when `env` carries one.
    fn guard(&self, name: &str, env: &ExprEnv<'_>) -> bool {
        let Some(expr) = self.guards.get(name) else { return false };
        let own = env.definitions.is_none().then(|| DefinitionPass::new(&self.spec.definitions));
        let env = ExprEnv { context: env.context, event: env.event, definitions: env.definitions.or(own.as_ref()), result: env.result };
        truthy(&evaluate_expr(expr, &env, &HashMap::new()))
    }
}

fn compiled_by_id(id: &str) -> Option<&'static Compiled<'static>> {
    static COMPILED: OnceLock<HashMap<&'static str, Compiled<'static>>> = OnceLock::new();
    COMPILED.get_or_init(|| parsed_specs().iter().map(|(_, spec)| (spec.id.as_str(), Compiled::new(spec))).collect()).get(id)
}

fn spec_by_id(id: &str) -> Option<&'static InteractionSpec> {
    compiled_by_id(id).map(|compiled| compiled.spec)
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

/// 🧰️ The tool a typed token starts among the definitions a pane offers.
pub fn resolve_interaction_key(input: &str, model_definition_ids: &[&str]) -> Option<&'static InteractionCatalogEntry> {
    let entries: Vec<&'static InteractionCatalogEntry> = model_definition_ids.iter().flat_map(|id| list_interactions_for_model_definition(id)).collect();
    line::tool(&entries, input)
}

pub fn interaction_by_id(id: &str) -> Option<&'static InteractionCatalogEntry> {
    catalog().iter().find(|entry| entry.id == id)
}
//#endregion 🔖️Catalog

//#region 🔖️Statechart
pub fn start_session(interaction_id: &str, pane: CadPaneId) -> Option<CadEngagementScratch> {
    let spec = spec_by_id(interaction_id)?;
    Some(CadEngagementScratch { interaction_id: spec.id.clone(), state: spec.machine.initial.clone(), context: CadEngagementContext(HashMap::new()), pane, last_response: None, frames: Vec::new(), confirmed_in: None, scene: AttachedScene::default(), result: result::AttachedResult::default() })
}

pub fn keyed_transitions(session: &CadEngagementScratch) -> Vec<KeyedTransition> {
    let Some(compiled) = compiled_by_id(&session.interaction_id) else {
        return Vec::new();
    };
    let Some(state) = compiled.state(&session.state) else {
        return Vec::new();
    };
    let env = ExprEnv { context: &session.context.0, event: None, definitions: None, result: session.result.record() };
    let mut out: Vec<KeyedTransition> = Vec::new();
    for handler in &state.on {
        let needs_payload = handler.event.starts_with("set.") || handler.event.starts_with("pointer.");
        let passes = |transition: &&TransitionSpec| needs_payload || transition.guard.as_deref().is_none_or(|guard| compiled.guard(guard, &env));
        if !handler.transitions.iter().any(|transition| passes(&transition)) {
            continue;
        }
        let Some(transition) = handler.transitions.iter().filter(passes).find(|transition| transition.key.is_some()).or_else(|| handler.transitions.iter().find(|transition| transition.key.is_some())) else {
            continue;
        };
        let Some(key) = transition.key.clone() else {
            continue;
        };
        if out.iter().all(|known| !known.key.eq_ignore_ascii_case(&key)) {
            out.push(KeyedTransition { key, label: transition.label.clone().unwrap_or_else(|| LocalizedLabel::data(handler.event.clone())), event_kind: handler.event.clone() });
        }
    }
    out
}

pub fn can_commit(session: &CadEngagementScratch) -> bool {
    compiled_by_id(&session.interaction_id).is_some_and(|compiled| can_commit_compiled(compiled, session))
}

/// 🏁️ Whether the tool has reached a final state and only its commit is left.
pub fn at_end(session: &CadEngagementScratch) -> bool {
    compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.state(&session.state)).is_some_and(|state| state.r#final)
}

fn can_commit_compiled(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> bool {
    let spec = compiled.spec;
    let named_from_state = spec.commit.from_states.iter().any(|state| state == &session.state);
    let dangling_from_states = spec.commit.from_states.iter().all(|state| compiled.state(state).is_none());
    let at_final = compiled.state(&session.state).is_some_and(|state| state.r#final || state.on.is_empty());
    if !named_from_state && !(dangling_from_states && at_final) {
        return false;
    }
    match &spec.commit.when {
        None => true,
        Some(guard_name) => {
            let env = ExprEnv { context: &session.context.0, event: None, definitions: None, result: session.result.record() };
            compiled.guard(guard_name, &env)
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

/// 🧼️ Wraps a raw event payload into the shape the JSON specs' `event.*` path expressions expect:
/// `pointer.down`/`pointer.move` read `event.point`, `set.*` events read `event.value`. Callers
/// (both `lib.rs`'s command handlers and this module's own tests) pass raw values (a `[x,y,z]`
/// array, a bare number) for brevity — already-wrapped objects pass through unchanged.
fn normalize_event_payload<'p>(event_kind: &str, payload: Option<&'p DslValue>) -> Option<Cow<'p, DslValue>> {
    let payload = payload?;
    if payload.as_object().is_some() {
        return Some(Cow::Borrowed(payload));
    }
    if event_kind == "pointer.down" || event_kind == "pointer.move" {
        return Some(Cow::Owned(DslValue::object([("point".to_string(), payload.clone())])));
    }
    if event_kind.starts_with("set.") {
        return Some(Cow::Owned(DslValue::object([("value".to_string(), payload.clone())])));
    }
    Some(Cow::Borrowed(payload))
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
    let picked = params.get("point").map_or_else(|| payload.and_then(|value| value.get("point")).and_then(parse_vec3), parse_vec3);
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
            context.insert(field, params.get("targets").cloned().unwrap_or_else(|| DslValue::Array(Vec::new())));
        }
        "command.assignExtrusionDistance" => {
            let origin = context.get("origin").and_then(parse_vec3).unwrap_or([0.0; 3]);
            let direction = context.get("direction").and_then(parse_vec3).unwrap_or([0.0, 0.0, 1.0]);
            if let Some(point) = context.get("points").and_then(|points| points.get("distancePoint")).and_then(parse_vec3) {
                context.insert("distance".into(), DslValue::float(scene::dot(scene::sub(point, origin), direction)));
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
            let point = picked;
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
            let point = picked;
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
                let z = if action == "box.peakFromOriginZ" { picked.map(|point| point[2]) } else { Some(origin[2] + 0.25) };
                if let Some(z) = z {
                    context.insert("peak".into(), vec3_json([origin[0], origin[1], z]));
                }
            }
        }
        "box.verticalRubberCorner" | "box.verticalFinalizeFootprint" => {
            if let (Some(origin), Some(point)) = (context.get("origin").and_then(parse_vec3), picked) {
                context.insert("corner".into(), vec3_json([point[0], point[1], origin[2]]));
                if action == "box.verticalFinalizeFootprint" {
                    let peak = context.get("peak").and_then(parse_vec3).map_or(origin[2], |peak| peak[2]);
                    context.insert("origin".into(), vec3_json([origin[0], origin[1], origin[2].min(peak)]));
                    context.insert("height".into(), DslValue::float((peak - origin[2]).abs()));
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
            let second = picked;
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

/// 📏️ The default without a `tolerance`; an authored one that is no distance yields none, so the effect assigns `null`.
fn scene_tolerance(tolerance: Option<&Expr>, env: &ExprEnv<'_>) -> Option<f64> {
    tolerance.map_or(Some(index::DEFAULT_TOLERANCE), |tolerance| evaluate_expr(tolerance, env, &HashMap::new()).as_f64().filter(|value| value.is_finite() && *value >= 0.0))
}

fn attached_index(session: &CadEngagementScratch) -> &SceneIndex {
    static EMPTY: OnceLock<SceneIndex> = OnceLock::new();
    session.scene.0.as_deref().unwrap_or_else(|| EMPTY.get_or_init(SceneIndex::default))
}

/// 🔎️ Whether the session's interaction reads the scene during events (snaps, hosts, wires or selection measures), so its caller has to attach an index.
pub fn uses_scene(session: &CadEngagementScratch) -> bool {
    compiled_by_id(&session.interaction_id).is_some_and(|compiled| compiled.uses_scene)
}

/// 👆️ A click: the pointer first moves there, so a tap without a preceding move still finds its snap and host.
pub fn click(session: &mut CadEngagementScratch, point: Option<&DslValue>) -> bool {
    let moved = apply_event(session, "pointer.move", point);
    apply_event(session, "pointer.down", point) || moved
}

/// 🖱️ One pointer event as a viewport sends it: the world point (none along a drag axis), how many metres one screen pixel
/// covers there, and the held modifier keys. `alt` turns snapping off; what `shift` constrains is each tool's own choice.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    pub point: Option<[f64; 3]>,
    pub units_per_pixel: Option<f64>,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl Pointer {
    /// 📨️ The event payload; none without a point.
    pub fn payload(&self) -> Option<DslValue> {
        let mut fields = vec![("point".to_string(), vec3_json(self.point?))];
        fields.extend(self.units_per_pixel.filter(|unit| unit.is_finite() && *unit > 0.0).map(|unit| ("unitsPerPixel".to_string(), DslValue::float(unit))));
        fields.extend([("shift", self.shift), ("ctrl", self.ctrl), ("alt", self.alt), ("meta", self.meta)].into_iter().filter(|(_, held)| *held).map(|(key, held)| (key.to_string(), DslValue::Bool(held))));
        Some(DslValue::object(fields))
    }
}

/// 🤏️ The context field that holds where the pointer was pressed.
const POINTER_PRESS: &str = "pointerPress";
/// 📏️ How many screen pixels a pointer travels before letting go counts as a drag and no longer as a click.
const DRAG_PIXELS: f64 = 5.0;
/// 📏️ The metres one screen pixel is taken for when a viewport cannot tell.
const PLAIN_PIXEL: f64 = 0.01;
/// 🧲️ How many screen pixels a snap reaches, whatever the zoom.
const SNAP_PIXELS: f64 = 12.0;
/// 📏️ The farthest a snap reaches in metres, so that a distant view still examines few cells of the scene.
const SNAP_LIMIT: f64 = 8.0;

/// 🤏️ Whether the tool can be drawn with by press, drag and release, so that the viewport reports the release too.
pub fn takes_release(session: &CadEngagementScratch) -> bool {
    compiled_by_id(&session.interaction_id).is_some_and(|compiled| compiled.spec.machine.states.iter().any(|state| state.release.is_some()))
}

/// 🏁️ Whether a click finishes the current step: it takes no point and no operand of its own, and its confirm leads to
/// the tool's commit. A step that only moves or types a value is finished by clicking as well as by Enter.
pub fn click_confirms(session: &CadEngagementScratch) -> bool {
    let Some(compiled) = compiled_by_id(&session.interaction_id) else { return false };
    compiled.state(&session.state).is_some_and(|state| {
        let commits = |target: &str| compiled.spec.commit.from_states.iter().any(|from| from == target) || compiled.state(target).is_some_and(|state| state.r#final);
        state.selection.is_none()
            && !state.on.iter().any(|handler| matches!(handler.event.as_str(), "pointer.down" | "selection.changed"))
            && state.on.iter().filter(|handler| handler.event == "confirm").flat_map(|handler| handler.transitions.iter()).any(|transition| transition.target.as_deref().is_some_and(|target| commits(target)))
    })
}

/// 👇️ The pointer goes down: a click as always, which also confirms a step only Enter would otherwise finish (see
/// [`click_confirms`]), remembering the place for a drag that may follow.
pub fn press(session: &mut CadEngagementScratch, pointer: &Pointer) -> bool {
    session.context.0.remove(POINTER_PRESS);
    let confirms = click_confirms(session);
    let moved = click(session, pointer.payload().as_ref());
    let reacted = (confirms && apply_event(session, "confirm", None)) || moved;
    if let Some(point) = pointer.point.filter(|_| takes_release(session)) {
        session.context.0.insert(POINTER_PRESS.into(), vec3_json(point));
        return true;
    }
    reacted
}

/// 👆️ The pointer goes up: after a drag it is the next click where the state says so, otherwise nothing happens.
pub fn release(session: &mut CadEngagementScratch, pointer: &Pointer) -> bool {
    let (Some(pressed), Some(point)) = (session.context.0.remove(POINTER_PRESS).as_ref().and_then(parse_vec3), pointer.point) else { return false };
    let unit = pointer.units_per_pixel.filter(|unit| unit.is_finite() && *unit > 0.0).unwrap_or(PLAIN_PIXEL);
    let clicks = compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.state(&session.state)).is_some_and(|state| state.release == Some(ReleaseSpec::Click));
    clicks && distance(pressed, point) > DRAG_PIXELS * unit && click(session, pointer.payload().as_ref())
}

/// 🧷️ Gives `session` the index its `scene.snap` and `scene.host` effects read.
pub fn attach_scene(session: &mut CadEngagementScratch, index: Arc<SceneIndex>) {
    session.scene.0 = Some(index);
}

fn apply_effect(session: &mut CadEngagementScratch, definitions: &[DefinitionSpec], axis: Option<([f64; 3], [f64; 3])>, payload: Option<&DslValue>, effect: &Effect, raised: &mut Vec<String>) {
    let empty_vars = HashMap::new();
    let pass = DefinitionPass::new(definitions);
    match effect {
        Effect::Assign { target, value } => {
            if let Some(field) = context_target_field(target) {
                let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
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
                let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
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
            let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
            let evaluated: HashMap<String, DslValue> = params.iter().map(|(key, value)| (key.clone(), <semio_s_artifact_cad_cad_interaction_spec::Expr as semio_framework_value::FromValue>::from_value(value.clone()).map_or_else(|_| value.clone(), |expr| evaluate_expr(&expr, &env, &empty_vars)))).collect();
            if let (Some("face.resolveIds"), Some(field)) = (query.as_deref(), assign_to.as_ref().and_then(context_target_field)) {
                let resolved: Vec<DslValue> = evaluated.get("faceId").filter(|id| !id.is_null()).map(|id| vec![DslValue::String(target_id(id).unwrap_or_default())]).unwrap_or_default();
                session.context.0.insert(field.to_string(), DslValue::Array(resolved));
            }
        }
        Effect::SceneSnap { point, tolerance, assign_to } => {
            if let Some(field) = context_target_field(assign_to) {
                let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
                let request = as_point(&evaluate_expr(point, &env, &empty_vars)).zip(scene_tolerance(tolerance.as_ref(), &env));
                let from = compiled_by_id(&session.interaction_id).and_then(|compiled| typed::anchor_point(compiled, session));
                let held = |key: &str| payload.and_then(|payload| payload.get(key));
                let free = held("alt").and_then(DslValue::as_bool) == Some(true);
                let reach = held("unitsPerPixel").and_then(DslValue::as_f64).map(|unit| (unit * SNAP_PIXELS).min(SNAP_LIMIT));
                let value = request.map_or(DslValue::Null, |(point, tolerance)| if free { index::unsnapped(point) } else { along_axis(attached_index(session).snap_from(point, reach.unwrap_or(tolerance), from, session.scene.1), axis) });
                session.context.0.insert(field.to_string(), value);
            }
        }
        Effect::SceneHost { point, typologies, tolerance, by, below, above, assign_to } => {
            if let Some(field) = context_target_field(assign_to) {
                let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
                let request = as_point(&evaluate_expr(point, &env, &empty_vars)).zip(scene_tolerance(tolerance.as_ref(), &env));
                let value = request.map_or(DslValue::Null, |(point, tolerance)| {
                    let height = |expr: &Option<Expr>| expr.as_ref().and_then(|expr| evaluate_expr(expr, &env, &empty_vars).as_f64());
                    let level = height(above).map(index::HostLevel::Above).or_else(|| height(below).map(index::HostLevel::Below));
                    attached_index(session).host_ranked(point, typologies, tolerance, by.as_deref() == Some("footprint"), level)
                });
                session.context.0.insert(field.to_string(), value);
            }
        }
        Effect::SceneWires { selection, assign_to } => {
            if let Some(field) = context_target_field(assign_to) {
                let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
                let value = attached_index(session).wires(&evaluate_expr(selection, &env, &empty_vars));
                session.context.0.insert(field.to_string(), value);
            }
        }
        Effect::SceneEdgeBlend { selection, shape, assign_to } => {
            if let Some(field) = context_target_field(assign_to) {
                let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
                let ids: Vec<String> = evaluate_expr(selection, &env, &empty_vars).as_array().into_iter().flatten().filter_map(target_id).collect();
                let known = if ids.is_empty() { None } else { attached_index(session).blend(&edge_blends::blend_key(&ids, *shape)) };
                session.context.0.insert(field.to_string(), known.map_or(DslValue::Null, |known| edge_blends::record(&ids, &known)));
            }
        }
        Effect::Action { action, params, .. } => {
            let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
            let evaluated: HashMap<String, DslValue> = params.iter().map(|(key, value)| (key.clone(), evaluate_expr(value, &env, &empty_vars))).collect();
            run_named_action_effect(&mut session.context, payload, action, &evaluated);
        }
        _ => {}
    }
}

fn apply_event_generic(session: &mut CadEngagementScratch, event_kind: &str, raw_payload: Option<&DslValue>, depth: u8) -> bool {
    compiled_by_id(&session.interaction_id).is_some_and(|compiled| apply_event_compiled(compiled, session, event_kind, raw_payload, depth))
}

/// 🪜️ How many suspended callers a session holds at most; a call beyond them is refused before it changes anything.
pub const MAXIMUM_CALL_FRAMES: usize = 32;

fn apply_event_compiled(compiled: &Compiled<'_>, session: &mut CadEngagementScratch, event_kind: &str, raw_payload: Option<&DslValue>, depth: u8) -> bool {
    apply_event_on_axis(compiled, session, event_kind, raw_payload, depth, None)
}

/// 📍️ [`apply_event_compiled`] with the drag axis the caller already evaluated for this state, if it did.
fn apply_event_on_axis(compiled: &Compiled<'_>, session: &mut CadEngagementScratch, event_kind: &str, raw_payload: Option<&DslValue>, depth: u8, known_axis: Option<Option<([f64; 3], [f64; 3])>>) -> bool {
    if depth > 8 {
        return false;
    }
    let Some(state) = compiled.state(&session.state) else {
        return false;
    };
    let Some(handler) = state.on.iter().find(|handler| handler.event == event_kind) else {
        return event_kind == "set.length" && typed::enter_length(compiled, session, raw_payload);
    };
    let normalized = normalize_event_payload(event_kind, raw_payload);
    let payload = normalized.as_deref();
    let pass = DefinitionPass::new(&compiled.spec.definitions);
    let chosen = handler.transitions.iter().find(|transition| match &transition.guard {
        None => true,
        Some(name) => {
            let env = ExprEnv { context: &session.context.0, event: payload, definitions: Some(&pass), result: session.result.record() };
            compiled.guard(name, &env)
        }
    });
    let Some(transition) = chosen else {
        return false;
    };
    let called = transition.effects.iter().find_map(|effect| match effect {
        Effect::InteractionCall { interaction, .. } => Some(interaction.as_str()),
        _ => None,
    });
    let callee = match called {
        Some(interaction) if session.frames.len() >= MAXIMUM_CALL_FRAMES || compiled_by_id(interaction).is_none() => return false,
        Some(interaction) => start_session(interaction, session.pane),
        None => None,
    };
    let call_state = called.map(|_| session.state.clone());
    let mut raised = Vec::new();
    let axis = known_axis.unwrap_or_else(|| pointer_axis_of(compiled, session));
    for effect in &transition.effects {
        apply_effect(session, &compiled.spec.definitions, axis, payload, effect, &mut raised);
    }
    if let Some(target) = &transition.target {
        let left = std::mem::replace(&mut session.state, target.clone());
        if left != *target {
            session.confirmed_in = compiled.state(target).is_some_and(|state| state.r#final).then_some(left);
        }
    }
    for raised_event in raised {
        apply_event_generic(session, &raised_event, None, depth + 1);
    }
    if let (Some(callee), Some(call_state)) = (callee, call_state) {
        let frame = CadCallFrame { interaction_id: session.interaction_id.clone(), resume_state: session.state.clone(), call_state, context: session.context.clone() };
        let mut frames = std::mem::take(&mut session.frames);
        frames.push(frame);
        let (scene, result) = (std::mem::take(&mut session.scene), std::mem::take(&mut session.result));
        *session = CadEngagementScratch { frames, scene, result, ..callee };
        apply_event_generic(session, "start", None, depth + 1);
    }
    true
}

/// 🚧️ The context field holding why the last step was not taken.
const STEP_REFUSAL: &str = "stepRefusal";

/// 🖱️ The context field holding the point under the pointer at the last click a step took.
const LAST_CLICK: &str = "lastClick";

/// 🔁️ Whether this click repeats the last point: it lies within the snap radius of the point already set, or of where the
/// pointer stood when it set it. A small shape stays possible by typing it or by zooming in.
fn repeats_point(session: &CadEngagementScratch, payload: &DslValue) -> bool {
    let Some(clicked) = payload.get("point").and_then(as_point) else { return false };
    let reach = payload.get("unitsPerPixel").and_then(DslValue::as_f64).map_or(index::DEFAULT_TOLERANCE, |unit| (unit * SNAP_PIXELS).min(SNAP_LIMIT));
    let near = |point: [f64; 3]| (0..3).map(|axis| (point[axis] - clicked[axis]).powi(2)).sum::<f64>().sqrt() <= reach;
    session.context.0.get(LAST_CLICK).and_then(as_point).is_some_and(near) || compiled_by_id(&session.interaction_id).and_then(|compiled| typed::anchor_point(compiled, session)).is_some_and(near)
}

/// 👣️ Whether the next click of this session places a point of a drawn outline, where a repeated click builds a sliver: the
/// outline tools, outside the steps that read a height.
fn takes_footprint_point(session: &CadEngagementScratch) -> bool {
    const OUTLINE: [&str; 8] = ["primitive.box", "curve.rectangle", "curve.circle", "solid.cylinder", "curve.line", "curve.polyline", "building.building.placeWall", "building.building.placeSlab"];
    const HEIGHT: [&str; 2] = ["first_corner_height", "end_of_cylinder"];
    OUTLINE.contains(&session.interaction_id.as_str()) && !HEIGHT.contains(&session.state.as_str())
}

/// 🚫️ Why this step could not admit the last input or build the current preview.
pub fn step_refusal(session: &CadEngagementScratch) -> Option<CommitRefusal> {
    session.context.0.get(STEP_REFUSAL).and_then(DslValue::as_str).and_then(CommitRefusal::parse)
        .or_else(|| session.result.refusal().cloned())
}

/// 🕳️ What makes the step an event just took empty: nothing could ever be built from the values the session holds now.
fn empty_step(session: &CadEngagementScratch, event_kind: &str, payload: Option<&DslValue>) -> Option<RefusalReason> {
    const NONE: f64 = 1e-9;
    let context = &session.context.0;
    if context.get("warn").and_then(DslValue::as_bool) == Some(true) {
        return Some(RefusalReason::EmptyStep);
    }
    let point = |key: &str| context.get(key).and_then(as_point);
    if session.interaction_id == "primitive.box" && (session.state == "first_corner_height" || event_kind == "pointer.move" && session.state == "first_corner_other_or_length") {
        if let (Some(origin), Some(corner)) = (point("origin"), point("corner")) {
            if (corner[0] - origin[0]).abs() <= NONE || (corner[1] - origin[1]).abs() <= NONE {
                return Some(RefusalReason::FlatBase);
            }
        }
    }
    if event_kind == "pointer.down" || event_kind == "set.length" {
        if let Some([.., before, last]) = context.get("points").and_then(DslValue::as_array) {
            if as_point(before).zip(as_point(last)).is_some_and(|(before, last)| (0..3).all(|axis| (before[axis] - last[axis]).abs() <= NONE)) {
                return Some(RefusalReason::SamePoint);
            }
        }
    }
    let finished = compiled_by_id(&session.interaction_id).is_some_and(|compiled| compiled.spec.commit.when.is_some() && compiled.state(&session.state).is_some_and(|state| state.r#final));
    if event_kind == "pointer.down" && finished && !can_commit(session) {
        return Some(RefusalReason::EmptyStep);
    }
    let sized = matches!(event_kind, "set.length" | "set.width" | "set.breadth" | "set.height" | "set.radius" | "set.diameter" | "set.thickness");
    let typed = payload.and_then(|payload| payload.as_f64().or_else(|| payload.get("value").and_then(DslValue::as_f64)));
    (sized && typed.is_some_and(|value| value.abs() <= NONE)).then_some(RefusalReason::ZeroValue)
}

/// 🖱️ Whether the step the session is in listens for `event_kind` at all.
fn takes_event(session: &CadEngagementScratch, event_kind: &str) -> bool {
    compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.state(&session.state)).is_some_and(|state| state.on.iter().any(|handler| handler.event == event_kind))
}

/// 🧲️ Applies one event and keeps a step from ending up empty. A snapped point that would empty it gives way to the free
/// point under the pointer; a click or value that still does is refused at its step, which stays open, and says why. A
/// pointer move keeps its preview.
pub fn apply_event(session: &mut CadEngagementScratch, event_kind: &str, payload: Option<&DslValue>) -> bool {
    if event_kind != "pointer.move" {
        session.context.0.remove(STEP_REFUSAL);
    }
    if event_kind.starts_with("set.") {
        session.context.0.remove(LAST_CLICK);
    }
    if event_kind == "pointer.down" && takes_footprint_point(session) && payload.is_some_and(|payload| repeats_point(session, payload)) {
        session.context.0.insert(STEP_REFUSAL.into(), DslValue::String(RefusalReason::SamePoint.code().into()));
        return true;
    }
    let before = session.clone();
    let applied = apply_event_unchecked(session, event_kind, payload);
    let ignored = !applied && event_kind == "pointer.down" && takes_event(session, event_kind);
    let empty = applied.then(|| empty_step(session, event_kind, payload)).flatten();
    let Some(mut reason) = empty.or_else(|| ignored.then_some(RefusalReason::EmptyStep)) else {
        if let Some(clicked) = payload.filter(|_| applied && event_kind == "pointer.down").and_then(|payload| payload.get("point")) {
            session.context.0.insert(LAST_CLICK.into(), clicked.clone());
        }
        return applied;
    };
    let free = payload.filter(|_| event_kind.starts_with("pointer.")).and_then(DslValue::as_object).map(|fields| {
        DslValue::object(fields.iter().filter(|(key, _)| key != "alt").cloned().chain([("alt".to_string(), DslValue::Bool(true))]).collect::<Vec<_>>())
    });
    if let Some(free) = free {
        let preview = std::mem::replace(session, before.clone());
        session.context.0.remove("snap");
        if apply_event_unchecked(session, event_kind, Some(&free)) {
            match empty_step(session, event_kind, Some(&free)) {
                None => return true,
                Some(still) => reason = still,
            }
        }
        if event_kind == "pointer.move" {
            *session = preview;
            return true;
        }
    }
    *session = before;
    session.context.0.insert(STEP_REFUSAL.into(), DslValue::String(reason.code().into()));
    true
}

fn apply_event_unchecked(session: &mut CadEngagementScratch, event_kind: &str, payload: Option<&DslValue>) -> bool {
    let compiled = compiled_by_id(&session.interaction_id);
    let axis = compiled.filter(|_| event_kind.starts_with("pointer.")).map(|compiled| pointer_axis_of(compiled, session));
    if axis.flatten().is_some() {
        if payload.is_none() {
            session.context.0.insert(POINTER_AXIS_PARALLEL.into(), DslValue::Bool(true));
            return false;
        }
        session.context.0.remove(POINTER_AXIS_PARALLEL);
    }
    if event_kind == "undo.pick" && !tool_picks(session).is_empty() {
        session.context.0.insert(TOOL_PICKS.into(), held_picks(&session.state, &[]));
    }
    let held = (session.interaction_id.clone(), session.state.clone(), session.context.clone());
    let applied = compiled.is_some_and(|compiled| apply_event_on_axis(compiled, session, event_kind, payload, 0, axis));
    if applied && session.interaction_id == held.0 && session.state != held.1 && can_commit(session) {
        hold(session, held.1, held.2);
    }
    applied
}

/// 🧷️ The context field that holds the step a commit-ready state was entered from.
const BEFORE_COMMIT: &str = "beforeCommit";

fn hold(session: &mut CadEngagementScratch, state: String, mut context: CadEngagementContext) {
    context.0.remove(BEFORE_COMMIT);
    let fields = semio_framework_value::ToValue::to_value(&context);
    session.context.0.insert(BEFORE_COMMIT.into(), DslValue::object([("state".to_string(), DslValue::String(state)), ("context".to_string(), fields)]));
}

/// ↩️ The tool after a refused commit: back in the step the refused event was given in, with every value picked or typed
/// before it. A session that was not led into its commit by an event stays as it is.
pub fn reopen(session: &CadEngagementScratch) -> CadEngagementScratch {
    let held = session.context.0.get(BEFORE_COMMIT).and_then(|held| Some((held.get("state")?.as_str()?.to_string(), held.get("context")?.as_object()?.to_vec())));
    match held {
        Some((state, context)) => CadEngagementScratch { state, context: CadEngagementContext(context.into_iter().collect()), ..session.clone() },
        None => session.clone(),
    }
}

/// 🚧️ The context flag of a pointer whose ray runs along the drag axis, so it names no point on it.
const POINTER_AXIS_PARALLEL: &str = "pointerAxisParallel";

/// 🔢️ The revision a viewport names its pointer events with: 0 on the ground plane, else a stamp of the drag axis.
pub fn pointer_revision(session: &CadEngagementScratch) -> u32 {
    pointer_axis(session).map_or(0, |(origin, direction)| axis_revision(origin, direction))
}

fn axis_revision(origin: [f64; 3], direction: [f64; 3]) -> u32 {
    let stamp = origin.iter().chain(&direction).fold(0xcbf2_9ce4_8422_2325_u64, |stamp, side| (stamp ^ (side + 0.0).to_bits()).wrapping_mul(0x0100_0000_01b3));
    u32::try_from((stamp >> 32) ^ (stamp & 0xffff_ffff)).map_or(1, |folded| folded.max(1))
}

/// ⌛️ Whether a pointer event was computed from a preview that no longer holds, so that its point must not be used.
pub fn outdated_pointer(session: &CadEngagementScratch, revision: Option<f64>) -> bool {
    revision.is_some_and(|named| named != f64::from(pointer_revision(session)))
}

/// 🎯️ The point a click names in the current step when it was measured on a preview that no longer holds: its own ray
/// (`origin` and `direction` in the working plane's frame) meets the step's drag axis at the closest point, else the working
/// plane. `None` where the ray runs along the axis or never reaches the plane.
pub fn point_on_ray(session: &CadEngagementScratch, origin: [f64; 3], direction: [f64; 3]) -> Option<[f64; 3]> {
    let direction = scene::unit(direction)?;
    match pointer_axis(session) {
        Some((base, axis)) => {
            let between = scene::sub(base, origin);
            let aligned = scene::dot(axis, direction);
            let spread = 1.0 - aligned * aligned;
            (spread > 1e-9).then(|| scene::add(base, scene::scale(axis, (aligned * scene::dot(direction, between) - scene::dot(axis, between)) / spread)))
        }
        None => {
            let reach = -origin[2] / direction[2];
            (direction[2].abs() > 1e-9 && reach >= 0.0).then(|| scene::add(origin, scene::scale(direction, reach)))
        }
    }
}

/// 📍️ The drag axis of the session's state as origin and unit direction, where the state declares one.
pub fn pointer_axis(session: &CadEngagementScratch) -> Option<([f64; 3], [f64; 3])> {
    pointer_axis_of(compiled_by_id(&session.interaction_id)?, session)
}

fn pointer_axis_of(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> Option<([f64; 3], [f64; 3])> {
    let axis = compiled.state(&session.state)?.pointer_axis.as_ref()?;
    let pass = DefinitionPass::new(compiled.definitions());
    let env = ExprEnv { context: &session.context.0, event: None, definitions: Some(&pass), result: session.result.record() };
    let point = |expr: &Expr| as_point(&evaluate_expr(expr, &env, &HashMap::new()));
    Some((point(&axis.origin)?, scene::unit(point(&axis.direction)?)?))
}

/// 🧲️ A snap result moved onto the drag axis: a snap on the side gives the height or distance it sits at.
fn along_axis(snapped: DslValue, axis: Option<([f64; 3], [f64; 3])>) -> DslValue {
    let (Some((origin, direction)), DslValue::Object(mut fields)) = (axis, snapped.clone()) else { return snapped };
    for (key, value) in &mut fields {
        if let (true, Some(point)) = (key.as_str() == "point", as_point(value)) {
            *value = vec3_json(scene::add(origin, scene::scale(direction, scene::dot(scene::sub(point, origin), direction))));
        }
    }
    DslValue::Object(fields)
}

/// ➕️ States where a numeric-only line commits the pending height (premigration `tryCommitNumericEntry`).
const NUMERIC_ENTRY_STATES: &[&str] = &["first_corner_height", "two_points_height", "slab_height", "column_height", "radius", "curve_height"];

/// 🪜️ The height states that take a number without declaring a handler.
fn height_state_entry(session: &CadEngagementScratch) -> Option<String> {
    NUMERIC_ENTRY_STATES.contains(&session.state.as_str()).then(|| "set.height".to_string())
}

/// 🔢️ The `set.*` event a bare number means in `session`'s current state.
pub fn numeric_entry_event(session: &CadEngagementScratch) -> Option<String> {
    match compiled_by_id(&session.interaction_id).map_or(TypedEntry::Undeclared, |compiled| typed_entry(compiled, session)) {
        TypedEntry::Event(event) => Some(event),
        TypedEntry::Withheld => None,
        TypedEntry::Undeclared => height_state_entry(session),
    }
}

/// 🎯️ True when the current state listens for `selection.changed` — the engagement commands then
/// feed it the live `"cad"` domain selection before their own event.
pub fn accepts_selection(session: &CadEngagementScratch) -> bool {
    compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.state(&session.state)).is_some_and(|state| state.on.iter().any(|handler| handler.event == "selection.changed"))
}

/// 🗃️ The context field of the operands a tool was given by picking, for the state named in it.
const TOOL_PICKS: &str = "toolPicks";

/// 🗃️ The value of [`TOOL_PICKS`]: the operands picked in `state`.
fn held_picks(state: &str, ids: &[String]) -> DslValue {
    DslValue::object([("state".to_string(), DslValue::String(state.to_string())), ("ids".to_string(), DslValue::Array(ids.iter().map(|id| DslValue::String(id.clone())).collect()))])
}

/// 🎯️ The operands picked for the current state.
fn tool_picks(session: &CadEngagementScratch) -> Vec<String> {
    let Some(held) = session.context.0.get(TOOL_PICKS).filter(|held| held.get("state").and_then(|state| state.as_str()) == Some(session.state.as_str())) else { return Vec::new() };
    held.get("ids").and_then(|ids| ids.as_array()).into_iter().flatten().filter_map(|id| id.as_str().map(str::to_string)).collect()
}

/// 🎨️ The two operand groups of a running boolean tool that takes them one after the other, as object ids; the second never
/// holds an object of the first, as the commit reads them.
pub fn operand_groups(session: &CadEngagementScratch) -> Option<[Vec<String>; 2]> {
    let fields = match session.interaction_id.as_str() {
        "solid.booleanDifference" => ["baseObjects", "cutterObjects"],
        "solid.booleanIntersection" => ["firstSet", "secondSet"],
        _ => return None,
    };
    let [first, mut second] = fields.map(|field| session.context.0.get(field).and_then(DslValue::as_array).into_iter().flatten().filter_map(target_id).collect::<Vec<_>>());
    second.retain(|id| !first.contains(id));
    Some([first, second])
}

/// 🖐️ Whether the session has been given operands by picking; the document selection then no longer feeds it.
pub fn picks_operands(session: &CadEngagementScratch) -> bool {
    session.context.0.contains_key(TOOL_PICKS)
}

/// 🎯️ What the current state asks the viewport for: the accepted kinds and the operands already picked.
pub fn tool_pick(session: &CadEngagementScratch) -> Option<(Vec<String>, Vec<String>)> {
    if !accepts_selection(session) {
        return None;
    }
    let selection = compiled_by_id(&session.interaction_id)?.state(&session.state)?.selection.as_ref()?;
    Some((selection.accept.clone(), tool_picks(session)))
}

/// 🎨️ Analyses the edge picks `ids` of a tool that blends edges, so that its effect and its outline read them by key.
fn prepare_blend(session: &CadEngagementScratch, ids: &[String], analyse: impl FnOnce(EdgeBlendShape) -> Result<edge_blends::EdgeBlend, edge_blends::RefusedBlend>) {
    let Some(shape) = compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.edge_blend).filter(|_| !ids.is_empty()) else { return };
    if let Some(index) = session.scene.0.as_deref() {
        index.prepare_blend(edge_blends::blend_key(ids, shape), || analyse(shape));
    }
}

/// 🔄️ After the scene changed under a running tool that blends edges: analyses its held picks against the new scene.
pub fn refresh_picks(session: &CadEngagementScratch, scene: impl FnOnce() -> std::sync::Arc<CommitScene>) {
    let held: Vec<String> = session.context.0.get(TOOL_PICKS).and_then(|held| held.get("ids")).and_then(DslValue::as_array).into_iter().flatten().filter_map(target_id).collect();
    prepare_blend(session, &held, |shape| edge_blends::analyse(&scene(), &held, shape));
}

/// 🖱️ Picks or unpicks one operand and feeds all operands of the state to it as one `selection.changed` event. A state that
/// takes one operand replaces it. `point` is where the viewport was clicked.
pub fn pick_for_tool(session: &mut CadEngagementScratch, scene: &CommitScene, id: &str, point: Option<[f64; 3]>) {
    let Some(multiple) = compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.state(&session.state)).and_then(|state| state.selection.as_ref()).map(|selection| selection.multiple) else { return };
    if !accepts_selection(session) {
        return;
    }
    let mut picks = tool_picks(session);
    match picks.iter().position(|held| held == id) {
        Some(at) => {
            picks.remove(at);
        }
        None => {
            if !multiple {
                picks.clear();
            }
            picks.push(id.to_string());
        }
    }
    session.context.0.insert(
        TOOL_PICKS.into(),
        held_picks(&session.state, &picks),
    );
    let index = session.scene.0.clone();
    prepare_blend(session, &picks, |shape| edge_blends::analyse(scene, &picks, shape));
    let targets = picks
        .iter()
        .map(|held| {
            let record = selection_record(scene, index.as_deref(), held);
            match (record, point.filter(|_| held == id)) {
                (DslValue::Object(mut fields), Some(point)) if !fields.iter().any(|(name, _)| name == "point") => {
                    fields.push(("point".into(), vec3_json(point)));
                    DslValue::Object(fields)
                }
                (record, _) => record,
            }
        })
        .collect();
    apply_event(session, "selection.changed", Some(&DslValue::object([("targets".to_string(), DslValue::Array(targets))])));
}

/// 🧩️ The event record of one picked vertex, edge or face.
fn component_record(scene: &CommitScene, id: &str) -> Option<DslValue> {
    let component = scene.component(id)?;
    let element = component.element.name();
    let points = &component.points;
    let first = *points.first()?;
    let (low, high) = points.iter().fold((first, first), |(low, high), point| (std::array::from_fn(|axis| low[axis].min(point[axis])), std::array::from_fn(|axis| high[axis].max(point[axis]))));
    let mut fields = vec![
        ("id".to_string(), DslValue::String(id.to_string())),
        ("kind".to_string(), DslValue::String(element.to_string())),
        ("owner".to_string(), DslValue::String(component.object.id.clone())),
        ("ownerKind".to_string(), DslValue::String(scene::operand_kind(component.object).selection_kind().into())),
        ("min".to_string(), vec3_json(low)),
        ("max".to_string(), vec3_json(high)),
    ];
    match element {
        "vertex" => fields.push(("point".to_string(), vec3_json(first))),
        "edge" => {
            let last = *points.last()?;
            fields.push(("start".to_string(), vec3_json(first)));
            fields.push(("end".to_string(), vec3_json(last)));
            fields.extend((component.polyline().len() == 2).then(|| ("length".to_string(), DslValue::float(distance(first, last)))));
            fields.extend(scene::unit(scene::sub(last, first)).map(|direction| ("direction".to_string(), vec3_json(direction))));
        }
        _ => fields.extend(points.chunks_exact(3).find_map(|triangle| scene::unit(scene::cross(scene::sub(triangle[1], triangle[0]), scene::sub(triangle[2], triangle[0])))).map(|normal| ("normal".to_string(), vec3_json(normal)))),
    }
    Some(DslValue::object(fields))
}

/// 🏷️ One selection target as an interaction event carries it: the object's id, the kind of operand it is, its bounds,
/// its exact measures (computed once per object and scene revision) and the ends of a straight edge. A straight curve is
/// an `edge`, a longer one a `wire`.
fn selection_record(scene: &CommitScene, index: Option<&SceneIndex>, id: &str) -> DslValue {
    if let Some(record) = scene.object(id).is_none().then(|| component_record(scene, id)).flatten() {
        return record;
    }
    let mut kind = "object";
    let mut facts: Vec<(&str, DslValue)> = Vec::new();
    if let Some(object) = scene.object(id) {
        let operand = scene::operand_kind(object);
        kind = operand.selection_kind();
        let measured = match index {
            Some(index) => index.measured(id, || quantities::exact_measures(scene, id)),
            None => quantities::exact_measures(scene, id),
        };
        facts.extend(measured.into_iter().map(|(name, value)| (name, DslValue::float(value))));
        facts.extend(quantities::outline_normal(scene, id).map(|normal| ("normal", vec3_json(normal))));
        if operand == scene::OperandKind::Curve {
            if let Some([start, end]) = scene.wire_of(id).and_then(|wire| <[[f64; 3]; 2]>::try_from(wire.points).ok()) {
                kind = "edge";
                facts.push(("start", vec3_json(start)));
                facts.push(("end", vec3_json(end)));
                facts.extend(scene::unit(scene::sub(end, start)).map(|direction| ("direction", vec3_json(direction))));
            }
        }
    } else if let Some(point) = id.contains('#').then(|| measures::vertex_position(scene, id)).flatten() {
        kind = "vertex";
        facts.push(("point", vec3_json(point)));
    }
    let mut fields = vec![("id".to_string(), DslValue::String(id.to_string())), ("kind".to_string(), DslValue::String(kind.into()))];
    if let Some((low, high)) = scene.bounds(id) {
        fields.push(("min".to_string(), vec3_json(low)));
        fields.push(("max".to_string(), vec3_json(high)));
    }
    fields.extend(facts.into_iter().map(|(name, value)| (name.to_string(), value)));
    DslValue::object(fields)
}

/// 🚫️ The context field that counts the selected things the current state does not take.
const IGNORED_PICKS: &str = "ignoredPicks";

/// 🎯️ Whether a state that accepts `accept` takes the target `record`: by its kind, where a surface also counts as a shell.
/// A tool that rounds or cuts edges takes a face only as a face of a solid, never a whole surface, which is no curve.
fn takes(accept: &[String], blends: bool, record: &DslValue) -> bool {
    let Some(kind) = record.get("kind").and_then(DslValue::as_str) else { return false };
    if blends && kind == "face" && record.get("owner").is_none() {
        return false;
    }
    accept.is_empty() || accept.iter().any(|accepted| accepted == kind || (kind == "face" && accepted == "shell"))
}

/// 🎯️ Feeds the framework selection into the session as one `selection.changed` event (targets = the domain's
/// objects as `{ id, kind, min, max }` records), only where the current state declares that handler. What the state does
/// not take is left out and counted for [`ignored_hint`].
pub fn inject_selection(session: &mut CadEngagementScratch, scene: &CommitScene, ids: &[String]) -> bool {
    session.context.0.remove(IGNORED_PICKS);
    if ids.is_empty() || !accepts_selection(session) {
        return false;
    }
    let Some(compiled) = compiled_by_id(&session.interaction_id) else { return false };
    let accept = compiled.state(&session.state).and_then(|state| state.selection.as_ref()).map(|selection| selection.accept.clone()).unwrap_or_default();
    let blends = compiled.edge_blend.is_some();
    let index = session.scene.0.clone();
    let (mut taken, mut records, mut solids) = (Vec::new(), Vec::new(), false);
    for id in ids {
        let record = selection_record(scene, index.as_deref(), id);
        if takes(&accept, blends, &record) {
            taken.push(id.clone());
            records.push(record);
        } else {
            solids |= record.get("kind").and_then(DslValue::as_str) == Some("solid");
        }
    }
    let ignored = ids.len() - taken.len();
    if ignored > 0 {
        session.context.0.insert(IGNORED_PICKS.into(), DslValue::object([("state".to_string(), DslValue::String(session.state.clone())), ("count".to_string(), DslValue::uint(ignored as u64)), ("solidEdges".to_string(), DslValue::Bool(blends && solids))]));
    }
    if taken.is_empty() {
        return false;
    }
    prepare_blend(session, &taken, |shape| edge_blends::analyse(scene, &taken, shape));
    apply_event(session, "selection.changed", Some(&DslValue::object([("targets".to_string(), DslValue::Array(records))])))
}

/// 💡️ The words that say the current state left selected things out: what to pick instead of a selected solid, else how
/// many were not fitting.
pub fn ignored_hint(session: &CadEngagementScratch, locale: Locale) -> Option<String> {
    let held = session.context.0.get(IGNORED_PICKS).filter(|held| held.get("state").and_then(DslValue::as_str) == Some(session.state.as_str()) && tool_picks(session).is_empty())?;
    let german = locale == Locale::De;
    if held.get("solidEdges").and_then(DslValue::as_bool) == Some(true) {
        return Some(if german { "Wähle Kanten des Körpers" } else { "Pick edges of the solid" }.to_string());
    }
    let count = held.get("count").and_then(DslValue::as_f64)?;
    Some(match (german, count > 1.5) {
        (true, true) => format!("{count} ausgewählte Objekte passen nicht zu diesem Schritt"),
        (true, false) => "Das ausgewählte Objekt passt nicht zu diesem Schritt".to_string(),
        (false, true) => format!("{count} selected objects do not fit this step"),
        (false, false) => "The selected object does not fit this step".to_string(),
    })
}

/// 💤️ Whether the session has nothing left to do: it rests where only `start` leads on, as after a cancel, a commit or a
/// refused start. Such a session is no running tool and nobody is shown it.
pub fn is_dormant(session: &CadEngagementScratch) -> bool {
    compiled_by_id(&session.interaction_id).is_some_and(|compiled| {
        session.state == compiled.spec.machine.initial && compiled.state(&session.state).is_some_and(|state| !state.r#final && state.on.iter().all(|handler| handler.event == "start"))
    })
}

/// 🔤️ Whether `id` names a transition of some tool, so that it is never taken for typed text.
pub fn is_transition_event(id: &str) -> bool {
    id.starts_with("value.") || parsed_specs().iter().any(|(_, spec)| spec.machine.states.iter().any(|state| state.on.iter().any(|handler| handler.event == id)))
}

/// 📞️ The caller a committed callee returns to: its saved context with the call's `outputs` evaluated against the
/// callee's context, and the committed objects offered as the call's result (`faceId`, `wireId`, `wireIds`, `curves`).
pub fn return_from_call(callee: &CadEngagementScratch, committed: &[CadObject]) -> Option<CadEngagementScratch> {
    let mut frames = callee.frames.clone();
    let frame = frames.pop()?;
    let mut caller = CadEngagementScratch { interaction_id: frame.interaction_id.clone(), state: frame.resume_state.clone(), context: frame.context.clone(), pane: callee.pane, last_response: None, frames, confirmed_in: None, scene: callee.scene.clone(), result: callee.result.clone() };
    let empty_vars = HashMap::new();
    if let Some(spec) = spec_by_id(&frame.interaction_id) {
        let outputs = spec.state(&frame.call_state).into_iter().flat_map(|state| state.on.iter()).flat_map(|handler| handler.transitions.iter()).flat_map(|transition| transition.effects.iter()).find_map(|effect| match effect {
            Effect::InteractionCall { interaction, outputs } if *interaction == callee.interaction_id => Some(outputs),
            _ => None,
        });
        let pass = DefinitionPass::new(&spec.definitions);
        let env = ExprEnv { context: &callee.context.0, event: None, definitions: Some(&pass), result: callee.result.record() };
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
    if session.context.0.get(POINTER_AXIS_PARALLEL).and_then(DslValue::as_bool) == Some(true) && pointer_axis(session).is_some() {
        return match locale {
            Locale::De => "Blick entlang der Zugachse: Wert eingeben",
            _ => "Looking along the drag axis: type the value",
        }
        .to_string();
    }
    if let Some(spec) = spec_by_id(&session.interaction_id) {
        if let Some(prompt) = spec.state(&session.state).and_then(|state| state.selection.as_ref()).and_then(|selection| selection.prompt.as_ref()) {
            return prompt.resolve(terminology, locale).to_string();
        }
        let env = ExprEnv { context: &session.context.0, event: None, definitions: None, result: session.result.record() };
        if let Some(text) = spec.display.states.iter().find(|state| state.state == session.state).and_then(|state| {
            state.items.iter().find_map(|item| match item {
                DisplayItemSpec::Label { role, text, when, .. } if role.as_deref() == Some("prompt") && when.as_ref().is_none_or(|guard| spec.guard(guard, &env)) => Some(text.resolve(terminology, locale).to_string()),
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
    if let Some((event, number)) = trimmed.split_once(' ').filter(|(event, _)| event.starts_with("set.")) {
        return line::parse_number(number).map(|value| (event.to_string(), Some(DslValue::float(value))));
    }
    if let Some(rest) = trimmed.strip_prefix("dist ") {
        return line::parse_number(rest).map(|distance| ("set.distance".into(), Some(DslValue::float(distance))));
    }
    if let Some(rest) = strip_prefix_ignore_case(trimmed, "SetHeight") {
        if let Some(height) = line::parse_number(rest) {
            return Some(("set.height".into(), Some(DslValue::float(height))));
        }
    }
    if let Some(rest) = strip_prefix_ignore_case(trimmed, "Dist") {
        if let Some(distance) = line::parse_number(rest) {
            return Some(("set.distance".into(), Some(DslValue::float(distance))));
        }
    }
    if let Some(rest) = strip_prefix_ignore_case(trimmed, "Set") {
        let digits = rest.find(|character: char| character.is_ascii_digit() || character == '-' || character == '.').unwrap_or(rest.len());
        let (field, number) = rest.split_at(digits);
        if !field.is_empty() && field.chars().all(|character| character.is_ascii_alphabetic()) {
            if let Some(value) = line::parse_number(number) {
                return Some((format!("set.{}", field.to_ascii_lowercase()), Some(DslValue::float(value))));
            }
        }
    }
    if current_state.is_some_and(|state| NUMERIC_ENTRY_STATES.contains(&state)) {
        if let Some(height) = line::parse_number(trimmed) {
            return Some(("set.height".into(), Some(DslValue::float(height))));
        }
    }
    Some((trimmed.into(), None))
}

/// 🔢️ `parse_repl_line` with the session's own numeric-entry event: a bare number in a state whose
/// spec declares a `set.*` handler becomes that event (`radius` → `set.radius`).
pub fn parse_repl_line_for(line: &str, session: Option<&CadEngagementScratch>) -> Option<(String, Option<DslValue>)> {
    if let Some(TypedValue::Set(event, value)) = session.and_then(|session| typed_value(session, line)) {
        return Some((event, Some(DslValue::float(value))));
    }
    if let (Some(session), Some(value)) = (session, line::parse_number(line)) {
        match compiled_by_id(&session.interaction_id).map_or(TypedEntry::Undeclared, |compiled| typed_entry(compiled, session)) {
            TypedEntry::Event(event) => return Some((event, Some(DslValue::float(value)))),
            TypedEntry::Withheld => return Some((line.trim().to_string(), None)),
            TypedEntry::Undeclared => {
                if let Some(event) = height_state_entry(session) {
                    return Some((event, Some(DslValue::float(value))));
                }
            }
        }
    }
    parse_repl_line(line, session.map(|session| session.state.as_str()))
}
//#endregion 🔖️Statechart

//#region 🔖️CommitRunner
/// 🎯️ Runs the spec's `commit.operation` against the session context — every commit family the
/// model-definition assets declare: `primitive.createBoxFromCorners`, the `construct.*` part and opening families,
/// `curve.line`/`curve.polyline`, `command.finish` result kinds, the `transform.*`
/// verbs on the injected selection, and the topology edits, constructions and measures over the scene's operands.
pub fn commit_session(kernel: &mut Brep, session: &CadEngagementScratch, scene: &CommitScene, label_count: usize, next_id: impl Fn(&str) -> String) -> Option<CommitOutcome> {
    commit_compiled(kernel, compiled_by_id(&session.interaction_id)?, session, scene, label_count, next_id)
}

fn commit_compiled(kernel: &mut Brep, compiled: &Compiled<'_>, session: &CadEngagementScratch, scene: &CommitScene, label_count: usize, next_id: impl Fn(&str) -> String) -> Option<CommitOutcome> {
    commit_operation(kernel, compiled, session, scene, label_count, next_id).map(|outcome| match outcome {
        CommitOutcome::Replace(mut replacement) => {
            replacement.consumed.retain(|id| scene.object(id).is_some());
            CommitOutcome::Replace(replacement)
        }
        other => other,
    })
}

/// 🎯️ The outcome of the operation as its family computes it; a consumed operand that is no object is input only.
fn commit_operation(kernel: &mut Brep, compiled: &Compiled<'_>, session: &CadEngagementScratch, scene: &CommitScene, label_count: usize, next_id: impl Fn(&str) -> String) -> Option<CommitOutcome> {
    let spec = compiled.spec;
    let pass = DefinitionPass::new(&spec.definitions);
    let env = ExprEnv { context: &session.context.0, event: None, definitions: Some(&pass), result: session.result.record() };
    let empty_vars = HashMap::new();
    let params: HashMap<String, DslValue> = spec.commit.operation.params.iter().map(|(key, value)| (key.clone(), evaluate_expr(value, &env, &empty_vars))).collect();
    let action = spec.commit.operation.action.as_str();
    let name = CadObjectName::Interaction { interaction_id: spec.id.clone(), ordinal: u32::try_from(label_count).unwrap_or(u32::MAX).saturating_add(1), part: None };
    let typology = spec.produces.typology.clone().unwrap_or_else(|| format!("spatial.shape.{}", spec.id));
    let context = &session.context.0;
    let request = Request { scene, context, params: &params, typology: &typology, name: &name, next_id: &next_id };
    if let Some(finished) = session.result.outcome(result::key(session, action, &params)) {
        return Some(finished.map_or_else(CommitOutcome::Rejected, |edit| CommitOutcome::Replace(edit.named(&name).replacement)));
    }
    perform(kernel, action, &request)
}

/// 🏁️ What committing a session produced: every outcome in order (a delegating caller commits after its callee), and
/// the caller left waiting in a state of its own when the callee returned to one that is not yet committable, or the tool
/// whose computed result was refused, back where its operands can be changed.
#[derive(Clone, Debug, PartialEq)]
pub struct CommitRun {
    pub outcomes: Vec<CommitOutcome>,
    pub resumed: Option<CadEngagementScratch>,
    /// 🔁️ `resumed` is the committed tool started again, not a caller waiting for more input.
    pub restarted: bool,
}

/// 🔁️ A `commit.repeat` tool after its commit: the initial state's `start` runs, then the `commit.carry` fields are set.
fn restarted(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> Option<CadEngagementScratch> {
    let commit = &compiled.spec.commit;
    let pass = DefinitionPass::new(&compiled.spec.definitions);
    let env = ExprEnv { context: &session.context.0, event: None, definitions: Some(&pass), result: session.result.record() };
    if !truthy(&evaluate_expr(&commit.repeat.as_ref()?.0, &env, &HashMap::new())) {
        return None;
    }
    let carried: Vec<(String, DslValue)> = commit.carry.iter().map(String::as_str).chain([typed::MARKED_VALUE]).filter_map(|field| session.context.0.get(field).filter(|value| !value.is_null()).map(|value| (field.to_string(), value.clone()))).collect();
    let mut next = CadEngagementScratch { interaction_id: session.interaction_id.clone(), state: compiled.spec.machine.initial.clone(), context: CadEngagementContext(carried.iter().cloned().collect()), pane: session.pane, last_response: None, frames: Vec::new(), confirmed_in: None, scene: AttachedScene(None, session.scene.1), result: result::AttachedResult::default() };
    apply_event_compiled(compiled, &mut next, "start", None, 0);
    next.context.0.extend(carried);
    Some(next)
}

/// ↩️ A tool whose computed result was refused, back in the state it was confirmed in, which shows the reason.
fn reopened(compiled: &Compiled<'_>, session: &CadEngagementScratch) -> Option<CadEngagementScratch> {
    let state = session.confirmed_in.clone()?;
    let shows_result = compiled.display(&state).iter().any(|item| matches!(item, DisplayItemSpec::Result { .. }));
    shows_result.then(|| CadEngagementScratch { state, confirmed_in: None, ..session.clone() })
}

fn outcome_created(outcome: &CommitOutcome) -> Vec<CreatedObject> {
    match outcome {
        CommitOutcome::Objects(objects) => objects.iter().map(|object| CreatedObject { object: object.clone(), geometry: None, attributes: Vec::new() }).collect(),
        CommitOutcome::Curves(created) => created.clone(),
        CommitOutcome::Replace(replacement) => replacement.created.clone(),
        _ => Vec::new(),
    }
}

/// 🏁️ Commits `session`, then every caller it returns to while the caller is itself committable. A rejected step ends the run.
pub fn commit_run(kernel: &mut Brep, session: &CadEngagementScratch, scene: &CommitScene, label_count: usize, next_id: impl Fn(&str) -> String) -> CommitRun {
    let (mut current, mut scene, mut produced) = (session.clone(), scene.clone(), 0usize);
    let mut run = CommitRun { outcomes: Vec::new(), resumed: None, restarted: false };
    loop {
        let outcome = commit_session(kernel, &current, &scene, label_count + produced, &next_id).unwrap_or_else(|| CommitOutcome::Rejected(RefusalReason::NothingToCommit.into()));
        let made = outcome_created(&outcome);
        let created: Vec<CadObject> = made.iter().map(|created| created.object.clone()).collect();
        let rejected = matches!(outcome, CommitOutcome::Rejected(_));
        run.outcomes.push(outcome);
        scene = scene.with_created(&made);
        produced += created.len();
        let Some(caller) = (!rejected).then(|| return_from_call(&current, &created)).flatten() else {
            run.resumed = compiled_by_id(&current.interaction_id).and_then(|compiled| if rejected { reopened(compiled, &current) } else { restarted(compiled, &current) });
            run.restarted = !rejected && run.resumed.is_some();
            break;
        };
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
        CommitOutcome::Curves(created) => created.into_iter().next().map(|created| created.object),
        CommitOutcome::Replace(replacement) => replacement.created.into_iter().next().map(|created| created.object),
        _ => None,
    }
}
//#endregion 🔖️CommitRunner

//#region 🔖️Preview
/// 🖼️ The current state's display items as evaluated display values.
pub fn preview_display_items(session: &CadEngagementScratch, terminology: Terminology, locale: Locale) -> Vec<DslValue> {
    compiled_by_id(&session.interaction_id).map_or_else(Vec::new, |compiled| display::display_values(compiled, session, terminology, locale))
}

/// 🌍️ The current state's display as the primitives the world viewport draws.
pub fn preview_viewport(session: &CadEngagementScratch, terminology: Terminology) -> ViewportPreview {
    compiled_by_id(&session.interaction_id).map_or_else(ViewportPreview::default, |compiled| display::viewport(compiled, session, terminology))
}

/// ⏳️ The words that say how far the live result is, while it is computed.
pub fn computing_text(session: &CadEngagementScratch, locale: Locale) -> Option<String> {
    let record = session.result.record().filter(|record| record.get("status").and_then(DslValue::as_str) == Some("computing"))?;
    if let Some((done, total)) = record.get("solidsLoaded").and_then(DslValue::as_u64).zip(record.get("solidCount").and_then(DslValue::as_u64)) {
        return Some(match locale {
            Locale::En => format!("Loading solids … {done} of {total}"),
            Locale::De => format!("Volumenkörper werden geladen … {done} von {total}"),
        });
    }
    let percent = (record.get("progress").and_then(DslValue::as_f64).unwrap_or(0.0) * 100.0).round();
    Some(match locale {
        Locale::En => format!("Computing … {percent} %"),
        Locale::De => format!("Wird berechnet … {percent} %"),
    })
}

/// 📋️ The current state's readout rows.
pub fn readout_rows(session: &CadEngagementScratch, terminology: Terminology, locale: Locale) -> Vec<ReadoutRow> {
    compiled_by_id(&session.interaction_id).map_or_else(Vec::new, |compiled| display::readout(compiled, session, terminology, locale))
}
//#endregion 🔖️Preview

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
