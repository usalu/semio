//! 🧭️ The vocabulary every authoring tool speaks: the pointer events a window delivers (already in model metres), the context a tool reads (the model, its inference, the surface
//! the pointer is on, the selections of both domains), what a tool answers (`Step`: the mutations of one history row, a selection request, a utility to arm) and what it shows
//! meanwhile (`Preview`: marks painted over the window, never part of the document). A tool is a small statechart: `event` advances it, `preview` projects it.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::P;
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Shape, Style};
use crate::editor::bim::gestures::snap::{SnapHit, SnapKind, SnapRequest};
use semio_s_artifact_bim_model_entities::editor::bim::entities::id_taken;
use semio_s_artifact_bim_model_kit::editor::bim::kit::IdMint;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_ui_locale::LabelText;
use std::collections::BTreeMap;
use value_derive::{FromValue, ToValue};

//#region 🔖️Codes
/// 🚫️ The model has no storey the tool could draw on.
pub const STOREY_MISSING: &str = "bim.tool.storey-missing";
/// 🚫️ The library holds no type of the kind the tool places.
pub const TYPE_MISSING: &str = "bim.tool.type-missing";
/// 🚫️ The model refused what the tool proposed; nothing was written.
pub const REJECTED: &str = "bim.tool.rejected";
//#endregion 🔖️Codes

//#region 🔖️Events
/// ⌨️ The modifier keys held during a pointer event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub meta: bool,
}

impl Modifiers {
    pub fn subtractive(&self) -> bool {
        self.ctrl || self.meta
    }

    /// 🔀️ The framework merge mode of the held modifiers.
    pub fn merge(&self) -> &'static str {
        match (self.shift, self.subtractive()) {
            (true, true) => "invertive",
            (true, false) => "additive",
            (false, true) => "subtractive",
            (false, false) => "replace",
        }
    }
}

/// 🖱️ One pointer sample: where it is on the surface in model metres, the modifiers and how far one pixel reaches in metres (the pick and snap tolerance).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    pub at: P,
    pub modifiers: Modifiers,
    pub tolerance: f64,
}

/// 🖱️ What a window tells a tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolEvent {
    Down(Pointer),
    Move(Pointer),
    Up(Pointer),
    Double(Pointer),
    Finish,
    Escape,
    Lost,
}

/// 🔑️ The metres a raise or a lower key moves the elevation of a component or MEP route tool.
pub const ELEVATION_STEP: f64 = 0.1;

/// 🔑️ A key of the gesture in progress that is no pointer event: a turn of the ghost in radians, a mirror, the next or previous choice (family, section kind), a higher or lower elevation, the next system and the back
/// key that takes the last point back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GestureKey {
    Turn(f64),
    Mirror,
    Next,
    Previous,
    Raise,
    Lower,
    System,
    Back,
}
//#endregion 🔖️Events

//#region 🔖️Context
/// 🪟️ The surface a pointer is on: the plan or the world of a storey (coordinates are plan metres), or the section (coordinates are `(u, v)` along the line and up).
#[derive(Clone, Debug, PartialEq)]
pub enum Surface {
    Plan { storey: String },
    World { storey: String },
    Section { start: P, end: P },
    Sheet { sheet: String },
}

/// 👁️ What a tool reads while it advances.
pub struct ToolContext<'a> {
    pub snapshot: &'a ModelSnapshot,
    pub inference: &'a ModelInference,
    pub surface: Surface,
    pub selected: &'a [String],
    pub library: &'a [String],
    pub labels: Option<&'static BimLabels>,
    pub mint: IdMint,
    pub instance: semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::Instance<'a>,
    pub identity: Option<u64>,
    pub caches: std::cell::RefCell<ToolCaches>,
}

impl<'a> ToolContext<'a> {
    pub fn new(snapshot: &'a ModelSnapshot, inference: &'a ModelInference, surface: Surface, authoring_seed: &str) -> Self {
        Self { snapshot, inference, surface, selected: &[], library: &[], labels: None, mint: IdMint::seeded(authoring_seed), instance: None, identity: None, caches: Default::default() }
    }

    /// 🪜️ The storey a plan or world tool draws on.
    pub fn storey(&self) -> Option<&str> {
        match &self.surface {
            Surface::Plan { storey } | Surface::World { storey } => Some(storey.as_str()).filter(|storey| self.snapshot.storeys.contains_key(*storey)),
            Surface::Section { .. } | Surface::Sheet { .. } => None,
        }
    }

    pub fn building(&self) -> Option<&str> {
        self.storey().and_then(|storey| self.snapshot.storeys.get(storey)).map(|row| row.building.as_str())
    }

    pub fn mint(&mut self, prefix: &str) -> String {
        let snapshot = self.snapshot;
        self.mint.mint(prefix, |id| id_taken(snapshot, id))
    }

    /// 📚️ The type a placement uses: the selected library entry of the family when there is one, else the first of the family.
    pub fn library_type<T>(&self, family: &semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap<String, T>) -> Option<String> {
        self.library.iter().find(|id| family.contains_key(*id)).or_else(|| family.keys().next()).cloned()
    }

    /// 🛡️ Whether the model accepts `mutation` as it stands: the tools propose only what applies.
    pub fn accepts(&self, mutation: &ModelMutation) -> bool {
        accepts_on(self.snapshot, mutation)
    }

    /// 🧠️ The value of `family` and `key` derived from the model once per model identity (see [`Memo`]); `make` must read nothing but the snapshot.
    pub fn memo<T: std::any::Any + Send + Sync>(&self, family: &'static str, key: &str, make: impl FnOnce() -> T) -> std::sync::Arc<T> {
        self.caches.borrow_mut().memo.get(self.identity, family, key, make)
    }

    /// 🎯️ The element of the plan of the storey under the pointer within `reach` metres: a cut region containing it, else the nearest stroked line. With a model identity the plan is flattened and gridded once ([`PlanPick`]) and a move tests only
    /// the elements near the pointer; without one the plan is scanned.
    pub fn pick_element(&self, at: P, reach: f64) -> Option<String> {
        let storey = self.storey()?;
        let linework = self.inference.plan_linework.get(storey)?;
        if self.identity.is_none() {
            return semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::pick(linework, (at[0], at[1]), reach);
        }
        self.memo("plan-pick", storey, || semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::PlanPick::of(linework)).at((at[0], at[1]), reach).0
    }

    /// 🏷️ The default name of the next element of a kind: the kind's label in the viewer's language and the next ordinal. Without a viewer (no view addressed) the label set is the first
    /// language's, read from the same `BimLabels` block, never a string of its own.
    pub fn name_of(&self, label: fn(&BimLabels) -> LabelText, existing: usize) -> String {
        format!("{} {}", label(self.labels.unwrap_or(&BimLabels::NATIVE_EN)).as_str(), existing + 1)
    }

    /// 🧲️ The snapped model point of a pointer: the strongest candidate of the storey within reach, else the orthogonal direction from `anchor`.
    pub fn snapped(&self, pointer: &Pointer, anchor: Option<P>, exclude: &[String], extra: &[P]) -> SnapHit {
        if matches!(self.surface, Surface::Section { .. } | Surface::Sheet { .. }) {
            return SnapHit { point: pointer.at, kind: SnapKind::Free, source: String::new() };
        }
        self.caches.borrow_mut().snap.snap(self.snapshot, self.identity, pointer.at, &SnapRequest { storey: self.storey(), tolerance: pointer.tolerance * SNAP_PIXELS, anchor, lock_orthogonal: pointer.modifiers.shift && anchor.is_some(), exclude, extra })
    }
}

/// 🧊️ What a gesture derives from the model once and reuses for every pointer move until the model changes: the snap indices and the values [`Memo`] holds.
#[derive(Default)]
pub struct ToolCaches {
    pub snap: crate::editor::bim::gestures::snap::SnapCache,
    pub memo: Memo,
}

/// 🪪️ The identity of the model a command reads, folded from its authenticated content revision: equal for the same content, so what was derived from it stays valid.
pub fn identity_of(revision: &[u8; 32]) -> u64 {
    revision.chunks_exact(8).fold(0u64, |folded, chunk| folded.rotate_left(17) ^ u64::from_le_bytes(chunk.try_into().unwrap_or_default()))
}

/// 🧠️ Values derived from one model (a host index, a pick index, a count), kept per model identity: a new identity drops them all. Without an identity nothing is kept and every value is made afresh.
#[derive(Default)]
pub struct Memo {
    identity: Option<u64>,
    rows: Vec<(&'static str, String, std::sync::Arc<dyn std::any::Any + Send + Sync>)>,
}

impl Memo {
    /// 🧠️ The value of `family` and `key` for the model `identity` names, made by `make` the first time.
    pub fn get<T: std::any::Any + Send + Sync>(&mut self, identity: Option<u64>, family: &'static str, key: &str, make: impl FnOnce() -> T) -> std::sync::Arc<T> {
        let Some(identity) = identity else { return std::sync::Arc::new(make()) };
        if self.identity != Some(identity) {
            self.rows.clear();
            self.identity = Some(identity);
        }
        if let Some(held) = self.rows.iter().find(|row| row.0 == family && row.1 == key).and_then(|row| row.2.clone().downcast::<T>().ok()) {
            return held;
        }
        let value = std::sync::Arc::new(make());
        self.rows.push((family, key.to_string(), value.clone()));
        value
    }

    /// 🔢️ How many values are held.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// 🧲️ The reach of a snap in pixels.
pub const SNAP_PIXELS: f64 = 10.0;
/// 🎯️ The reach of a pick or a handle in pixels.
pub const PICK_PIXELS: f64 = 8.0;
//#endregion 🔖️Context

/// 🛡️ Whether `snapshot` accepts `mutation`: its diff against it raises no error.
pub fn accepts_on(snapshot: &ModelSnapshot, mutation: &ModelMutation) -> bool {
    use protocol::{ColdMutation, Mutation};
    let (_diff, messages) = mutation.diff(snapshot).into_parts();
    !messages.iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal))
}

//#region 🔖️Step
/// 🎯️ A selection request: the `(granularity, id)` targets and the framework merge mode.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub targets: Vec<(String, String)>,
    pub merge: &'static str,
}

/// 🧱️ What a tool answers to one event.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub mutations: Vec<ModelMutation>,
    pub pick: Option<Pick>,
    pub arm: Option<String>,
    pub refused: Option<&'static str>,
}

impl Step {
    pub fn mutate(mutations: Vec<ModelMutation>) -> Self {
        Self { mutations, ..Self::default() }
    }

    pub fn refuse(code: &'static str) -> Self {
        Self { refused: Some(code), ..Self::default() }
    }

    pub fn select(targets: Vec<(String, String)>, merge: &'static str) -> Self {
        Self { pick: Some(Pick { targets, merge }), ..Self::default() }
    }

    /// ➡️ This step followed by the next one of the same gesture: both write into one history row, the later pick and arm win, and the first refusal stands.
    pub fn then(mut self, next: Step) -> Self {
        self.mutations.extend(next.mutations);
        self.pick = next.pick.or(self.pick);
        self.arm = next.arm.or(self.arm);
        self.refused = self.refused.or(next.refused);
        self
    }

    /// 🛡️ The step writing `mutation` when the model accepts it, else the refusal.
    pub fn write(ctx: &ToolContext<'_>, mutation: ModelMutation) -> Self {
        if ctx.accepts(&mutation) { Self::mutate(vec![mutation]) } else { Self::refuse(REJECTED) }
    }
}
//#endregion 🔖️Step

//#region 🔖️Preview
/// 📏️ A length label at the middle of a segment, in metres with two decimals.
pub fn length_label(a: P, b: P) -> Mark {
    Mark::label(semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::mid(a, b), format!("{:.2} m", semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::dist(a, b)))
}

/// 🧲️ The marker a snap hit shows: a snap mark named by the kind of the hit.
pub fn snap_mark(hit: &SnapHit) -> Mark {
    Mark { shape: Shape::Snap, style: Style::Snap, closed: false, points: hit.point.to_vec(), text: format!("{:?}", hit.kind).to_lowercase() }
}
//#endregion 🔖️Preview

//#region 🔖️Tool
/// 🧭️ One authoring tool: a statechart advanced by events and projected as marks.
pub trait Tool: Send {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step;

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview;

    /// ⚓️ The point the gesture in progress hangs on (the last corner of a chain, the pivot of a turn): what a typed offset, polar offset or length is measured from.
    fn anchor(&self) -> Option<P> {
        None
    }

    /// 🔑️ A key of the gesture; `None` when the tool has no use for it, so the key keeps its other meaning.
    fn key(&mut self, _ctx: &mut ToolContext<'_>, _key: GestureKey) -> Option<Step> {
        None
    }

    /// ⌨️ A typed option line (an elevation, a section, a system); `None` when the line is no option of the tool, so it is read as a point.
    fn line(&mut self, _ctx: &mut ToolContext<'_>, _line: &str) -> Option<Step> {
        None
    }
}

/// 💤️ The tool of a utility that owns no gesture.
#[derive(Default)]
pub struct Idle;

impl Tool for Idle {
    fn event(&mut self, _ctx: &mut ToolContext<'_>, _event: &ToolEvent) -> Step {
        Step::default()
    }

    fn preview(&self, _ctx: &ToolContext<'_>) -> Preview {
        Preview::default()
    }
}
//#endregion 🔖️Tool


