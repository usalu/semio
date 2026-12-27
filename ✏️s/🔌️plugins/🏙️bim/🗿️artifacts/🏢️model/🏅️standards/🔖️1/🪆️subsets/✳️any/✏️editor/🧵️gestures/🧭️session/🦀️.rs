//! 🧭️ The vocabulary every authoring tool speaks: the pointer events a window delivers (already in model metres), the context a tool reads (the model, its inference, the surface
//! the pointer is on, the selections of both domains), what a tool answers (`Step`: the mutations of one history row, a selection request, a utility to arm) and what it shows
//! meanwhile (`Preview`: marks painted over the window, never part of the document). A tool is a small statechart: `event` advances it, `preview` projects it.

use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::AnnotationHost;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::PLAN_SCALE;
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
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::pick::{unlined, SectionPick};
use std::collections::BTreeMap;
use value_derive::{FromValue, ToValue};

//#region 🔖️Codes
/// 🚫️ The model has no storey the tool could draw on.
pub const STOREY_MISSING: &str = "bim.tool.storey-missing";
/// 🚫️ The library holds no type of the kind the tool places.
pub const TYPE_MISSING: &str = "bim.tool.type-missing";
/// 🚫️ The model refused what the tool proposed; nothing was written.
pub const REJECTED: &str = "bim.tool.rejected";
/// 🔺️ A corner removal refused because the outline is down to three.
pub const CORNER_MINIMUM: &str = "bim.tool.corner-minimum";
//#endregion 🔖️Codes

//#region 🔖️Events
/// ⌨️ The modifier keys held during a pointer event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
}

impl Modifiers {
    pub fn subtractive(&self) -> bool {
        self.ctrl || self.meta
    }

    /// 👯️ Whether a drag copies what it moves: alt, control or command held.
    pub fn copies(&self) -> bool {
        self.alt || self.ctrl || self.meta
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
/// 🎛️ Which dimension of a gesture a typed number fills: the length or angle of the segment from the anchor, or the height or base offset of what is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Field {
    #[default]
    Length,
    Angle,
    Height,
    Offset,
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

/// 🎥️ The camera of a 3D window, as far as a tool needs it to read a height from a point of the working plane: where it stands, the one direction of its rays when the projection is parallel,
/// and the height of the working plane. The ray of a point runs through that point of the plane and the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub position: [f64; 3],
    pub direction: Option<[f64; 3]>,
    pub floor: f64,
}

impl Eye {
    fn ray(&self, at: P) -> ([f64; 3], [f64; 3]) {
        let origin = [at[0], at[1], self.floor];
        (origin, self.direction.unwrap_or_else(|| std::array::from_fn(|axis| origin[axis] - self.position[axis])))
    }

    /// ↕️ The height at which the ray of the plane point `at` passes the vertical line over `over`, measured where the ray is closest to it in plan; none when the ray is vertical.
    pub fn height(&self, at: P, over: P) -> Option<f64> {
        let (origin, direction) = self.ray(at);
        let flat = direction[0] * direction[0] + direction[1] * direction[1];
        (flat > 1e-12).then(|| origin[2] + direction[2] * ((over[0] - origin[0]) * direction[0] + (over[1] - origin[1]) * direction[1]) / flat)
    }

    /// 📏️ How far the ray of the plane point `at` passes from `point`.
    pub fn distance(&self, at: P, point: [f64; 3]) -> f64 {
        let (origin, direction) = self.ray(at);
        let squared: f64 = direction.iter().map(|d| d * d).sum();
        let to: [f64; 3] = std::array::from_fn(|axis| point[axis] - origin[axis]);
        let along = if squared > 0.0 { (0..3).map(|axis| to[axis] * direction[axis]).sum::<f64>() / squared } else { 0.0 };
        (0..3).map(|axis| (to[axis] - along * direction[axis]).powi(2)).sum::<f64>().sqrt()
    }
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
    pub entry: &'a str,
    pub decimal_comma: bool,
    pub snaps_off: u16,
    /// 👁️ Whether the window shows an element besides its hide and isolate lists (view filters, storey, design options), and the key of what that depends on.
    pub admits: Option<&'a dyn Fn(&str) -> bool>,
    pub admits_key: &'a str,
    pub options: &'a [(String, String)],
    pub hidden: &'a [String],
    pub isolated: &'a [String],
    pub eye: Option<Eye>,
    /// 🔍️ The view of a section or detail window: what is annotated there belongs to that view.
    pub on_view: Option<String>,
    /// 🗂️ The configuration of the section window addressed; its design options and worksets hide what is not picked.
    pub section: Option<&'a semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::config::BimSectionWindowConfig>,
    pub entered: &'a str,
    /// 🏢️ The storey the author works on.
    pub working: &'a str,
}

impl<'a> ToolContext<'a> {
    pub fn new(snapshot: &'a ModelSnapshot, inference: &'a ModelInference, surface: Surface, authoring_seed: &str) -> Self {
        Self { snapshot, inference, surface, selected: &[], library: &[], labels: None, mint: IdMint::seeded(authoring_seed), instance: None, identity: None, caches: Default::default(), entry: "", decimal_comma: false, snaps_off: 0, admits: None, admits_key: "", options: &[], hidden: &[], isolated: &[], eye: None, on_view: None, section: None, entered: "", working: "" }
    }

    /// 🪜️ The storey a plan or world tool draws on.
    pub fn storey(&self) -> Option<&str> {
        match &self.surface {
            Surface::Plan { storey } | Surface::World { storey } => Some(storey.as_str()).filter(|storey| self.snapshot.storeys.contains_key(*storey)),
            Surface::Section { .. } | Surface::Sheet { .. } => None,
        }
    }

    /// 📌️ Where a new annotation goes: the section or detail view shown, else the storey.
    pub fn host(&self) -> Option<AnnotationHost> {
        match &self.on_view {
            Some(view) => Some(AnnotationHost::View { view: view.clone() }),
            None => self.storey().map(AnnotationHost::on_storey),
        }
    }

    /// 📐️ The scale annotations are sized for here: that of the detail view shown, else the plan scale.
    pub fn annotation_scale(&self) -> u32 {
        self.on_view.as_ref().and_then(|view| self.snapshot.views.get(view)).map_or(PLAN_SCALE, |view| view.scale)
    }

    pub fn building(&self) -> Option<&str> {
        self.storey().and_then(|storey| self.snapshot.storeys.get(storey)).map(|row| row.building.as_str())
    }

    pub fn mint(&mut self, prefix: &str) -> String {
        let snapshot = self.snapshot;
        self.mint.mint(prefix, |id| id_taken(snapshot, id))
    }

    /// 🎛️ The value of a tool option the window remembers; none when it is unset or empty.
    pub fn option(&self, key: &str) -> Option<&str> {
        self.options.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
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

    /// 👁️ What the window shows under its hide and isolate lists.
    pub fn shown(&self) -> semio_s_artifact_bim_model_kit::editor::bim::kit::Shown<'a> {
        semio_s_artifact_bim_model_kit::editor::bim::kit::Shown::of(self.snapshot, self.hidden, self.isolated)
    }

    /// 🖱️ Whether a pointer or a box in the window can reach element `id`.
    pub fn sees<'s>(&'s self) -> impl Fn(&str) -> bool + 's {
        let shown = self.shown();
        move |id| shown.element(id) && self.admits.is_none_or(|admits| admits(id))
    }

    /// 🗝️ The key of a memo of `storey` that depends on what the window shows.
    pub fn view_key(&self, storey: &str) -> String {
        if self.hidden.is_empty() && self.isolated.is_empty() && self.admits_key.is_empty() {
            storey.to_string()
        } else {
            format!("{storey}|{:?}|{:?}|{}", self.hidden, self.isolated, self.admits_key)
        }
    }

    /// 🙈️ Every element and grid line the window does not show, listed once per model and lists.
    fn unseen(&self) -> std::sync::Arc<Vec<String>> {
        let key = format!("{:?}|{:?}", self.hidden, self.isolated);
        self.memo("unseen", &key, || {
            let shown = self.shown();
            let elements = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::authored::option_rules::element_ids(self.snapshot);
            elements.iter().map(|id| id.to_string()).chain(self.snapshot.grids.keys().cloned()).filter(|id| !shown.element(id)).collect()
        })
    }

    /// 🎯️ The element of the plan of the storey under the pointer within `reach` metres: a cut region containing it, else the nearest stroked line. With a model identity the plan is flattened and gridded once ([`PlanPick`]) and a move tests only
    /// the elements near the pointer; without one the plan is scanned.
    pub fn pick_element(&self, at: P, reach: f64) -> Option<String> {
        self.plan_pick()?.at((at[0], at[1]), reach).0
    }

    /// ⬛️ The elements of a plan window whose area holds the pointer, the smallest first ([`PlanPick::areas`](semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::PlanPick::areas)); none elsewhere.
    pub fn pick_areas(&self, at: P) -> Vec<String> {
        if !matches!(self.surface, Surface::Plan { .. }) {
            return Vec::new();
        }
        self.plan_pick().map(|pick| pick.areas((at[0], at[1]))).unwrap_or_default()
    }

    /// 🗂️ The pick of the plan of the storey as the window shows it, built once per model and lists where the model has an identity, else afresh.
    fn plan_pick(&self) -> Option<std::sync::Arc<semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::PlanPick>> {
        let storey = self.storey()?;
        let linework = self.inference.plan_linework.get(storey)?;
        let filtered = || {
            let (mut linework, sees) = (linework.clone(), self.sees());
            linework.regions.retain(|region| region.element.is_empty() || sees(&region.element));
            linework.polylines.retain(|line| line.element.is_empty() || sees(&line.element));
            linework
        };
        let all = self.hidden.is_empty() && self.isolated.is_empty() && self.admits.is_none();
        let build = || semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::PlanPick::of(&if all { linework.clone() } else { filtered() });
        if self.identity.is_none() {
            return Some(std::sync::Arc::new(build()));
        }
        Some(self.memo("plan-pick", &self.view_key(storey), build))
    }

    /// 🪓️ What the pointer hits: in a section or elevation window the drawing of its view, front to back (see [`SectionPick`]), else [`Self::pick_element`].
    pub fn pick_shown(&self, at: P, reach: f64) -> Option<String> {
        if !matches!(self.surface, Surface::Section { .. }) {
            return self.pick_element(at, reach);
        }
        self.section_pick()?.at(at, reach).map(str::to_string)
    }

    /// 🗂️ The pick of the view a section window shows, built once per model and lists; none elsewhere.
    pub fn section_pick(&self) -> Option<std::sync::Arc<SectionPick>> {
        let view = self.on_view.as_deref().filter(|_| matches!(self.surface, Surface::Section { .. }))?;
        let drawing = &self.inference.view_linework.get(view)?.lines;
        let choices = self.section.map(|config| (&config.selected_options, &config.workset_visibility));
        let key = format!("{view}|{:?}|{:?}|{choices:?}", self.hidden, self.isolated);
        Some(self.memo("section-pick", &key, || {
            let shown = self.shown();
            let seen = |id: &str| shown.element(id) && choices.is_none_or(|(options, worksets)| semio_s_artifact_bim_model_kit::editor::bim::kit::visible_in_options(self.snapshot, id, options, worksets));
            let backdrop = |id: &str| self.snapshot.walls.contains_key(id) || self.snapshot.curtain_walls.contains_key(id) || self.snapshot.slabs.contains_key(id) || self.snapshot.roofs.contains_key(id) || self.snapshot.ceilings.contains_key(id);
            SectionPick::of(drawing, &unlined(self.snapshot, self.inference, view, drawing), &backdrop, &seen)
        }))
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
        let unseen = (!self.hidden.is_empty() || !self.isolated.is_empty()).then(|| self.unseen());
        let exclude: std::borrow::Cow<'_, [String]> = match &unseen {
            Some(unseen) if exclude.is_empty() => std::borrow::Cow::Borrowed(unseen.as_slice()),
            Some(unseen) => std::borrow::Cow::Owned(exclude.iter().chain(unseen.iter()).cloned().collect()),
            None => std::borrow::Cow::Borrowed(exclude),
        };
        let mut caches = self.caches.borrow_mut();
        let hit = caches.snap.snap(self.snapshot, self.identity, pointer.at, &SnapRequest { storey: self.storey(), tolerance: pointer.tolerance * SNAP_PIXELS, anchor, lock_orthogonal: pointer.modifiers.shift && anchor.is_some(), exclude: &exclude, extra, off: self.snaps_off });
        caches.hit = Some(hit.clone());
        hit
    }
}

/// 🧊️ What a gesture derives from the model once and reuses for every pointer move until the model changes: the snap indices and the values [`Memo`] holds.
#[derive(Default)]
pub struct ToolCaches {
    pub snap: crate::editor::bim::gestures::snap::SnapCache,
    pub memo: Memo,
    pub hit: Option<SnapHit>,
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

/// 👪️ The mutation that puts what `mutations` create into the entered group `group`, none when the group is gone or nothing loose is created.
pub fn joining(snapshot: &ModelSnapshot, group: &str, mutations: &[ModelMutation]) -> Option<ModelMutation> {
    use protocol::ColdMutation;
    if !snapshot.groups.contains_key(group) {
        return None;
    }
    let add: Vec<String> = mutations.iter().flat_map(|mutation| semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::loose_members(&mutation.diff(snapshot).into_parts().0)).collect();
    (!add.is_empty()).then(|| ModelMutation::SetGroup(semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::set_group::SetGroup { id: group.to_string(), name: None, add, remove: Vec::new() }))
}

/// 🛡️ Whether `snapshot` accepts `mutation`: its diff against it raises no error.
pub fn accepts_on(snapshot: &ModelSnapshot, mutation: &ModelMutation) -> bool {
    use protocol::{ColdMutation, Mutation};
    let (_diff, messages) = mutation.diff(snapshot).into_parts();
    !messages.iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal))
}

//#region 🔖️Step
/// 🚫️ The mutations do not fit one history row.
pub const TOO_LARGE: &str = "bim.clipboard.too-large";
/// 🚫️ The edit is larger than one synchronisation carries; its notice names both sizes in KB.
pub const OVERSIZE: &str = "bim.edit.too-large";
/// 📨️ The bytes the store charges for the envelope of one operation beside its payload.
const ENVELOPE_BYTES: usize = 512;
/// 📦️ The most bytes one operation may take through the plugin port.
const PORT_OPERATION_BYTES: usize = 262_144;
/// 📚️ The most bytes all operations of one edit may take, envelopes included.
const EDIT_BYTES: usize = 983_040;

/// 🚫️ Why mutations are refused: the code of the notice and the values it names.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub code: &'static str,
    pub params: Vec<(&'static str, String)>,
}

impl From<&'static str> for Refused {
    fn from(code: &'static str) -> Self {
        Self { code, params: Vec::new() }
    }
}

fn oversized(bytes: usize, capacity: usize) -> Refused {
    Refused { code: OVERSIZE, params: vec![("size", bytes.div_ceil(1024).to_string()), ("limit", (capacity / 1024).to_string())] }
}

/// ⚖️ Whether `mutations` can be recorded as one history row that synchronises: the largest operation, the whole edit and the staged rows are counted before anything is written.
pub fn admitted(mutations: &[ModelMutation]) -> Result<(), Refused> {
    use semio_os_kernel::OpBinary as _;
    let (mut largest, mut sum) = (0usize, 0usize);
    for mutation in mutations {
        let bytes = mutation.encode_op().map_err(|_| Refused::from(TOO_LARGE))?.len();
        largest = largest.max(bytes);
        sum = sum.saturating_add(bytes + ENVELOPE_BYTES);
    }
    let operation = PORT_OPERATION_BYTES.min(semio_os_kernel::os_store::one_item::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES);
    if largest > operation {
        return Err(oversized(largest, operation));
    }
    if sum > EDIT_BYTES {
        return Err(oversized(sum, EDIT_BYTES));
    }
    semio_os_kernel::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture::<ModelSnapshot, ModelMutation>(mutations).map(|_| ()).map_err(|_| TOO_LARGE.into())
}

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
    pub params: Vec<(&'static str, String)>,
    pub enter: Option<String>,
    pub edit: Option<semio_s_artifact_bim_model_storey_levels::editor::bim::marks::TextEdit>,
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
        if self.refused.is_none() {
            self.params = next.params;
        }
        self.refused = self.refused.or(next.refused);
        self.enter = next.enter.or(self.enter);
        self.edit = next.edit.or(self.edit);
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
    Mark { shape: Shape::Snap, style: Style::Snap, closed: false, points: hit.point.to_vec(), text: format!("{:?}", hit.kind).to_lowercase(), heights: Vec::new() }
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

    /// ⏳️ Whether a step of the gesture is in progress, so Escape ends that step and not the tool.
    fn busy(&self) -> bool {
        self.anchor().is_some()
    }

    /// 🪜️ How far the gesture has come: 0 with nothing placed, 1 with the first point placed, 2 with the next.
    fn stage(&self) -> u8 {
        u8::from(self.anchor().is_some())
    }

    /// 📏️ Whether the segment from the anchor to the pointer has a length and an angle the author reads and types.
    fn dimensioned(&self) -> bool {
        true
    }

    /// 🎛️ The dimensions of the step in progress that can be typed, the one a number fills first leading; Tab moves through them.
    fn fields(&self) -> &'static [Field] {
        &[Field::Length, Field::Angle]
    }

    /// 📐️ The current value of a height or offset dimension, in metres.
    fn dimension(&self, _ctx: &ToolContext<'_>, _field: Field) -> Option<f64> {
        None
    }

    /// ✍️ Takes a typed height or offset; false when the value is none the dimension allows.
    fn set_dimension(&mut self, _field: Field, _value: f64) -> bool {
        false
    }

    /// 🫳️ Whether something is held and dragged, so a typed point releases it rather than clicking anew.
    fn dragging(&self) -> bool {
        false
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


