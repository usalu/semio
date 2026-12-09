//! 🧵️ BIM authoring gestures. A gesture is a retained tool statechart per window instance: the pointer commands (`canvasPointerDown/Move/Up`, `canvasDoubleClick`, `canvasCommitDraft`,
//! `canvasEscape`, `worldPointerDown/Move`) advance the session of the window they address, and every advance answers one history row of `create-*` / `set-*` / `move-*` mutations
//! (or none), a selection request, and the marks the window shows meanwhile. The marks travel in the window transient (ephemeral, local, never a document operation); the sessions
//! live in the app instance's operation owner, so a gesture survives from one pointer command to the next and dies with its window, its utility or its instance.
//!
//! Layout: `plane` (geometry), `snap` (what a pointer means), `session` (events, context, steps, previews), one node per tool family (`chain`, `area`, `point`, `opening`, `select`,
//! `transform`, `split`), `typed` (the keyboard twin of the pointer: typed points and, through `run_cursor`, the arrow-key cursor), `overlay` (marks to canvas records). This node owns the registry of tools, the owner and `run` and `run_typed`, the entries the
//! pointer and keyboard commands call.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::place;
#[path = "🌀️route/🦀️.rs"]
pub mod route;

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::P;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{GestureKey, Modifiers, Pointer, Step, Surface, Tool, ToolContext, ToolEvent};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview;
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::BimWindowTransient;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactInstanceOperationOwner, ArtifactView, Effect, Emit, Fault, NoConfigMutation, PluginLifecycleStep};
use std::collections::BTreeMap;
use std::sync::Arc;

//#region 🔖️Registry
/// 🖱️ The commands that carry a pointer, a key or a typed line to the gesture of the addressed window.
pub const POINTER_COMMAND_IDS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasEscape", "worldPointerDown", "worldPointerMove", "engagementInput", "engagementSubmit", "cursorLeft", "cursorRight", "cursorUp", "cursorDown", "cursorLeftFar", "cursorRightFar", "cursorUpFar", "cursorDownFar", "cursorPlace"];

/// ⌨️ The keys that drive a gesture in progress: Escape cancels it, Enter finishes it, the arrow keys with the command key move the keyboard cursor by a fine step and with shift by a coarse one, and Enter with the command key clicks at the cursor.
pub const GESTURE_KEYBINDINGS: &[(&str, &str)] = &[("escape", "canvasEscape"), ("enter", "canvasCommitDraft"), ("mod+arrowleft", "cursorLeft"), ("mod+arrowright", "cursorRight"), ("mod+arrowup", "cursorUp"), ("mod+arrowdown", "cursorDown"), ("mod+shift+arrowleft", "cursorLeftFar"), ("mod+shift+arrowright", "cursorRightFar"), ("mod+shift+arrowup", "cursorUpFar"), ("mod+shift+arrowdown", "cursorDownFar"), ("mod+enter", "cursorPlace")];

/// 🛠️ Every utility that owns a gesture, with the tool it arms.
pub fn build_tool(utility: &str, window_kind: &str) -> Box<dyn Tool> {
    use semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::Kind as Opening;
    match utility {
        "support" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::structure::Structure::new("support")),
        "load-point" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::structure::Structure::new("load-point")),
        "load-line" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::structure::Structure::new("load-line")),
        "load-area" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::structure::Structure::new("load-area")),
        "select" if window_kind == semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID => Box::<semio_s_artifact_bim_model_coordination::editor::bim::gestures::viewports::Arrange>::default(),
        "viewport" => Box::<semio_s_artifact_bim_model_coordination::editor::bim::gestures::viewports::Place>::default(),
        "select" if window_kind != semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::select::Select::default()),
        "move" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::Transform::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::Kind::Move)),
        "rotate" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::Transform::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::Kind::Rotate)),
        "wall" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::Wall)),
        "wall-arc" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::WallArc)),
        "curtain-wall" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::CurtainWall)),
        "beam" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::Beam)),
        "beam-arc" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::BeamArc)),
        "column-tilt" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::frame::Tilt>::default(),
        "curtain-grid" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::frame::Lines>::default(),
        "curtain-cell" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::frame::Cell>::default(),
        "railing" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::Railing)),
        "ramp" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::Ramp)),
        "grid" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::Grid)),
        "measure" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Chain::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::chain::Kind::Measure)),
        "slab" => Box::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Area::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Kind::Slab)),
        "slab-walls" => Box::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Area::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Kind::SlabFromWalls)),
        "ceiling" => Box::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Area::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Kind::Ceiling)),
        "ceiling-space" => Box::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Area::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Kind::CeilingFromSpace)),
        "split-wall" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::split::Split>::default(),
        "sweep" => Box::<semio_s_artifact_bim_model_coordination::editor::bim::gestures::sweep::Sweeping>::default(),
        "copy" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Duplicate::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Kind::Copy)),
        "mirror" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Duplicate::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Kind::Mirror)),
        "array" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Duplicate::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Kind::Array)),
        "array-radial" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Duplicate::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::duplicate::Kind::Radial)),
        "offset" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Reshape::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Kind::Offset)),
        "trim" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Reshape::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Kind::Trim)),
        "extend" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Reshape::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Kind::Extend)),
        "align" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Reshape::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Kind::Align)),
        "split" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Reshape::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::reshape::Kind::Split)),
        "dimension" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Annotate::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Kind::Dimension)),
        "tag" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Annotate::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Kind::Tag)),
        "text-note" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Annotate::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Kind::Note)),
        "leader" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Annotate::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::Kind::Leader)),
        "roof" => Box::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Area::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::area::Kind::Roof)),
        "component" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::place::Place>::default(),
        "route" => Box::<route::Route>::default(),
        "column" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::point::Point::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::point::Kind::Column)),
        "space" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::point::Point::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::point::Kind::Space)),
        "stair" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::point::Point::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::point::Kind::Stair)),
        "window" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::Placing::new(Opening::Window)),
        "door" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::Placing::new(Opening::Door)),
        "opening" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::Placing::new(Opening::Void)),
        _ => Box::new(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Idle),
    }
}
//#endregion 🔖️Registry

//#region 🔖️Owner
/// 🧭️ The gesture of one window: the utility it was started for and its statechart.
pub struct ToolSession {
    utility: String,
    tool: Box<dyn Tool>,
    last: Option<P>,
}

impl ToolSession {
    pub fn new(utility: &str, window_kind: &str) -> Self {
        Self { utility: utility.to_string(), tool: build_tool(utility, window_kind), last: None }
    }

    pub fn utility(&self) -> &str {
        &self.utility
    }

    fn step_of(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        if let ToolEvent::Down(pointer) | ToolEvent::Move(pointer) | ToolEvent::Up(pointer) | ToolEvent::Double(pointer) = event {
            self.last = Some(pointer.at);
        }
        self.tool.event(ctx, event)
    }

    /// ➡️ Advances the statechart by one event and projects the marks it shows afterwards.
    pub fn advance(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> (Step, Preview) {
        let step = self.step_of(ctx, event);
        (step, self.tool.preview(ctx))
    }

    /// 🧵️ Advances the statechart by every event of one coalesced pointer batch, oldest first, and projects the marks once afterwards: the steps are one step, and the first refusal ends the batch.
    pub fn advance_path(&mut self, ctx: &mut ToolContext<'_>, events: &[ToolEvent]) -> (Step, Preview) {
        let mut step = Step::default();
        for event in events {
            step = step.then(self.step_of(ctx, event));
            if step.refused.is_some() {
                break;
            }
        }
        (step, self.tool.preview(ctx))
    }

    /// ⌨️ Feeds one typed line to the tool as a click at the point it names: a press, the release and a move to the same exact point, in one step. An empty line finishes the gesture, as
    /// Enter does; a line that names no point is refused and leaves the gesture untouched.
    pub fn enter(&mut self, ctx: &mut ToolContext<'_>, line: &str) -> (Step, Preview) {
        if let Some(step) = self.tool.line(ctx, line) {
            return (step, self.tool.preview(ctx));
        }
        let Some(entry) = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::parse(line) else { return (Step::refuse(semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::INVALID), self.tool.preview(ctx)) };
        let Some(at) = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::resolve(&entry, self.tool.anchor(), self.last) else { return self.advance(ctx, &ToolEvent::Finish) };
        self.click(ctx, at)
    }

    /// 🔑️ Offers a key to the tool; the flag says whether the tool took it (a tool that has no use for the key leaves it to its other meaning).
    pub fn key(&mut self, ctx: &mut ToolContext<'_>, key: GestureKey) -> (bool, Step, Preview) {
        let step = self.tool.key(ctx, key);
        (step.is_some(), step.unwrap_or_default(), self.tool.preview(ctx))
    }

    fn click(&mut self, ctx: &mut ToolContext<'_>, at: P) -> (Step, Preview) {
        let pointer = Pointer { at, modifiers: Modifiers::default(), tolerance: semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::REACH };
        let mut step = Step::default();
        for event in [ToolEvent::Down(pointer), ToolEvent::Up(pointer), ToolEvent::Move(pointer)] {
            step = step.then(self.advance(ctx, &event).0);
            if step.refused.is_some() {
                break;
            }
        }
        (step, self.tool.preview(ctx))
    }

    /// ⌨️ Where the keyboard cursor stands: where the pointer last was, else the point the gesture hangs on, else `start`.
    pub fn cursor(&self, start: P) -> P {
        self.last.or_else(|| self.tool.anchor()).unwrap_or(start)
    }

    /// ⌨️ Moves the keyboard cursor by `delta` metres from where the pointer last was (else the point the gesture hangs on, else `start`) and shows the tool's marks there, as a pointer move to the exact point would.
    pub fn nudge(&mut self, ctx: &mut ToolContext<'_>, delta: P, start: P) -> (Step, Preview) {
        let at = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::resolve(&semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::Entry::Relative(delta), Some(self.cursor(start)), None).unwrap_or(start);
        self.advance(ctx, &ToolEvent::Move(Pointer { at, modifiers: Modifiers::default(), tolerance: semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::REACH }))
    }

    /// ⌨️ Clicks at the keyboard cursor, as the typed point `x, y` would.
    pub fn place(&mut self, ctx: &mut ToolContext<'_>, start: P) -> (Step, Preview) {
        let at = self.cursor(start);
        self.click(ctx, at)
    }
}

/// 🧊️ How the plan windows of one app instance were painted: layers built, layers reused. A pointer move that only shows another preview reuses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderCensus {
    pub built: u64,
    pub reused: u64,
}

/// 🧳️ The sessions of every window of one app instance, retained between pointer commands, and the static layers of its plan windows, closed with the instance.
#[derive(Default)]
pub struct GestureOwner {
    sessions: BTreeMap<String, ToolSession>,
    layers: BTreeMap<String, (plan::LayerKey, Arc<plan::StaticLayer>)>,
    census: RenderCensus,
    caches: semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolCaches,
}

impl GestureOwner {
    /// 🧊️ Lends the snap indices this owner keeps between pointer commands to the context of one command, so a move queries the index the move before built.
    fn lent<R>(&mut self, ctx: &mut ToolContext<'_>, act: impl FnOnce(&mut Self, &mut ToolContext<'_>) -> R) -> R {
        std::mem::swap(&mut *ctx.caches.borrow_mut(), &mut self.caches);
        let out = act(self, ctx);
        std::mem::swap(&mut *ctx.caches.borrow_mut(), &mut self.caches);
        out
    }

    /// ➡️ Advances the session of `window` for `utility`; a session started for another utility is dropped first (a utility switch cancels the gesture in progress).
    pub fn advance(&mut self, window: &str, window_kind: &str, utility: &str, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> (Step, Preview) {
        self.lent(ctx, |owner, ctx| owner.session(window, window_kind, utility).advance(ctx, event))
    }

    /// 🧵️ Advances the session of `window` for `utility` by one coalesced pointer batch (see [`ToolSession::advance_path`]).
    pub fn advance_path(&mut self, window: &str, window_kind: &str, utility: &str, ctx: &mut ToolContext<'_>, events: &[ToolEvent]) -> (Step, Preview) {
        self.lent(ctx, |owner, ctx| owner.session(window, window_kind, utility).advance_path(ctx, events))
    }

    /// ⌨️ Feeds the typed `line` to the session of `window` for `utility`, started afresh when it was started for another utility.
    pub fn enter(&mut self, window: &str, window_kind: &str, utility: &str, ctx: &mut ToolContext<'_>, line: &str) -> (Step, Preview) {
        self.lent(ctx, |owner, ctx| owner.session(window, window_kind, utility).enter(ctx, line))
    }

    /// ⌨️ Moves the keyboard cursor of the session of `window` by `delta`, or clicks at it when there is no delta.
    #[allow(clippy::too_many_arguments)]
    pub fn cursor(&mut self, window: &str, window_kind: &str, utility: &str, ctx: &mut ToolContext<'_>, delta: Option<P>, start: P) -> (Step, Preview) {
        self.lent(ctx, |owner, ctx| {
            let session = owner.session(window, window_kind, utility);
            match delta {
                Some(delta) => session.nudge(ctx, delta, start),
                None => session.place(ctx, start),
            }
        })
    }

    /// 🔑️ Offers `key` to the session of `window` for `utility`; the flag says whether the tool took it. A window without a session of that utility has nothing to take it.
    pub fn key(&mut self, window: &str, utility: &str, ctx: &mut ToolContext<'_>, key: GestureKey) -> (bool, Step, Preview) {
        self.lent(ctx, |owner, ctx| match owner.sessions.get_mut(window).filter(|session| session.utility() == utility) {
            Some(session) => session.key(ctx, key),
            None => (false, Step::default(), Preview::default()),
        })
    }

    fn session(&mut self, window: &str, window_kind: &str, utility: &str) -> &mut ToolSession {
        if self.sessions.get(window).is_none_or(|session| session.utility() != utility) {
            self.sessions.insert(window.to_string(), ToolSession::new(utility, window_kind));
        }
        self.sessions.entry(window.to_string()).or_insert_with(|| ToolSession::new(utility, window_kind))
    }

    pub fn windows(&self) -> Vec<String> {
        self.sessions.keys().cloned().collect()
    }

    fn layer(&mut self, window: &str, key: &plan::LayerKey) -> Option<Arc<plan::StaticLayer>> {
        let hit = self.layers.get(window).filter(|(kept, _)| kept == key).map(|(_, layer)| layer.clone());
        if hit.is_some() {
            self.census.reused += 1;
        }
        hit
    }

    fn keep(&mut self, window: &str, key: plan::LayerKey, layer: Arc<plan::StaticLayer>) {
        self.census.built += 1;
        self.layers.insert(window.to_string(), (key, layer));
    }
}

/// 🧊️ The static layer of the plan window `window` for `key`: the one the instance kept when its key still holds, else the one `build` makes and the instance keeps. An instance whose owner is busy or absent builds without keeping, so a render never waits.
pub fn plan_layer(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, key: plan::LayerKey, build: impl FnOnce() -> plan::StaticLayer) -> Arc<plan::StaticLayer> {
    let Some(owner) = instance else { return Arc::new(build()) };
    if let Ok(Some(hit)) = owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.layer(window, &key))) {
        return hit;
    }
    let layer = Arc::new(build());
    let _ = owner.with_mut::<GestureOwner, _>(|owner| {
        owner.keep(window, key, layer.clone());
        Ok(())
    });
    layer
}

/// 🧊️ How many plan layers `instance` built and reused so far; none for an instance that holds no gesture owner.
pub fn render_census(instance: &semio_plugin::ArtifactInstanceOperationOwnerHandle) -> RenderCensus {
    instance.with_mut::<GestureOwner, _>(|owner| Ok(owner.census)).unwrap_or_default()
}

impl ArtifactInstanceOperationOwner for GestureOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn retirement_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand::default())
    }

    fn maintenance_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,_grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,_grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        self.sessions.clear();
        self.layers.clear();
        self.caches = Default::default();
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.sessions.is_empty()
    }
}
//#endregion 🔖️Owner

//#region 🔖️Surface
/// 🖱️ The raw pointer a window command carries: canvas pixels with the canvas size, the held modifiers and, in the world, the ground point the host ray-cast.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Raw {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub modifiers: Modifiers,
    pub ground: Option<[f64; 2]>,
}

/// 📐️ The metres one pixel spans in the world window, whose ray-cast gives no zoom.
const WORLD_PIXEL_METRES: f64 = 0.02;

/// 🪟️ The surface the addressed window shows and the pixels-to-metres reach there; none for a window without gestures.
pub fn surface_of(ctx: &BimDispatchCtx, snapshot: &ModelSnapshot) -> Option<(Surface, f64)> {
    match ctx.window_kind.as_str() {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID => Some((Surface::Plan { storey: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::active_storey(snapshot, &ctx.plan).unwrap_or_default() }, 1.0 / ctx.plan.viewport.zoom.max(0.01))),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID => {
            let (start, end) = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::plane_of(snapshot, &ctx.section).map_or(([0.0, 0.0], [0.0, 0.0]), |plane| ([plane.start.x, plane.start.y], [plane.end.x, plane.end.y]));
            Some((Surface::Section { start, end }, 1.0 / ctx.section.viewport.zoom.max(0.01)))
        }
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID => Some((Surface::World { storey: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::world_storey(snapshot, &ctx.world.isolated_storey) }, WORLD_PIXEL_METRES)),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID => Some((Surface::Sheet { sheet: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::active_sheet(snapshot, &ctx.sheet).unwrap_or_default() }, 1.0 / ctx.sheet.viewport.zoom.max(0.01))),
        _ => None,
    }
}

/// 🖱️ The pointer in the surface's own coordinates: plan metres, section `(u, v)` or the world ground point.
pub fn pointer_of(ctx: &BimDispatchCtx, surface: &Surface, reach: f64, raw: &Raw) -> Pointer {
    let at = match surface {
        Surface::Plan { .. } => {
            let (x, y) = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::pixel_to_model(&ctx.plan.viewport, raw.x, raw.y, raw.width, raw.height);
            [x, y]
        }
        Surface::Section { .. } => {
            let zoom = ctx.section.viewport.zoom.max(0.01);
            [(raw.x - raw.width * 0.5) / zoom + ctx.section.viewport.x, -((raw.y - raw.height * 0.5) / zoom + ctx.section.viewport.y)]
        }
        Surface::World { .. } => raw.ground.unwrap_or([0.0, 0.0]),
        Surface::Sheet { .. } => {
            let zoom = ctx.sheet.viewport.zoom.max(0.01);
            [(raw.x - raw.width * 0.5) / zoom + ctx.sheet.viewport.x, (raw.y - raw.height * 0.5) / zoom + ctx.sheet.viewport.y]
        }
    };
    Pointer { at, modifiers: raw.modifiers, tolerance: reach }
}
//#endregion 🔖️Surface

//#region 🔖️Run
/// 🚫️ The refusal of a gesture command dispatched outside its retained route (no session owner).
pub const RETAINED_ROUTE: &str = "bim.gesture.retained-route";

/// 🧱️ The emit of a step: its mutations as one history row, its selection request and the utility it arms; a refused step is the command's fault.
pub fn emit_of(step: Step, ctx: &BimDispatchCtx) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    if let Some(code) = step.refused {
        return Err(fault(code, "the authoring tool could not write what the pointer meant"));
    }
    let mut emit = if step.mutations.is_empty() { Emit::default() } else { Emit::mutations(step.mutations) };
    if let Some(pick) = step.pick {
        emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &pick.targets, pick.merge));
    }
    if let (Some(utility), Some(window)) = (step.arm, ctx.view.as_ref().and_then(|view| view.window_id.clone())) {
        emit.effects.push(Effect::SetActiveUtility { window_id: window, utility_id: utility });
    }
    Ok(emit)
}

/// ➡️ What drives one step of a gesture: a window event, or a typed line.
enum Feed<'a> {
    Event(ToolEvent),
    Path(Vec<ToolEvent>),
    Line(&'a str),
    Cursor { delta: Option<P>, start: P },
    Key(GestureKey),
}

/// ➡️ Advances the addressed window's gesture by `event` and answers the emit; the new preview is left in `ctx.transient_out` when it differs from the window's current one.
pub fn run(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, event: impl FnOnce(&Pointer) -> ToolEvent, raw: &Raw) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, reach)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    let pointer = pointer_of(ctx, &surface, reach, raw);
    settle(ctx, doc, surface, Feed::Event(event(&pointer)))
}

/// 🧵️ The newest coalesced samples one pointer move batch feeds its tool besides the move itself; older ones are stale and dropped (latest wins), so one batch costs a bounded number of tool events.
pub const TRAIL_MAXIMUM: usize = 8;

/// 🧵️ Advances the addressed window's gesture by every sample of one coalesced pointer batch, oldest first (`trail`, in canvas pixels, the last of which is `raw` itself), and answers the emit like [`run`]. Only the newest [`TRAIL_MAXIMUM`] samples are fed, the preview is projected once and written once.
pub fn run_trail(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, raw: &Raw, trail: &[[f64; 2]]) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, reach)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    let earlier = &trail[trail.len().saturating_sub(TRAIL_MAXIMUM)..];
    let mut events: Vec<ToolEvent> = earlier.iter().filter(|sample| **sample != [raw.x, raw.y]).map(|[x, y]| ToolEvent::Move(pointer_of(ctx, &surface, reach, &Raw { x: *x, y: *y, ..*raw }))).collect();
    events.push(ToolEvent::Move(pointer_of(ctx, &surface, reach, raw)));
    settle(ctx, doc, surface, Feed::Path(events))
}

/// ⌨️ Advances the addressed window's gesture by the typed `line` (a point, an offset, a length or nothing to finish) and answers the emit like [`run`].
pub fn run_typed(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, line: &str) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, _)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    settle(ctx, doc, surface, Feed::Line(line))
}

fn settle(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, surface: Surface, feed: Feed<'_>) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    settle_taken(ctx, doc, surface, feed).map(|(emit, _)| emit)
}

/// ⏱️ The latency sites of one gesture step, by what drove it: the trace keeps a percentile ring per site, so a regression of the pointer path shows as a moved percentile.
pub const STEP_SITE_MOVE: &str = "bim.gesture.step.move";
pub const STEP_SITE_PRESS: &str = "bim.gesture.step.press";
pub const STEP_SITE_RELEASE: &str = "bim.gesture.step.release";
pub const STEP_SITE_OTHER: &str = "bim.gesture.step.other";

/// ⏱️ The `(p50, p95, p99)` microseconds the trace recorded for the gesture step `site` ([`STEP_SITE_MOVE`] and its siblings), or none before the first step of that site.
pub fn step_latency(site: &str) -> Option<(u32, u32, u32)> {
    semio_framework_trace::site_percentiles(site)
}

fn site_of(feed: &Feed<'_>) -> &'static str {
    match feed {
        Feed::Path(_) | Feed::Event(ToolEvent::Move(_)) | Feed::Cursor { .. } => STEP_SITE_MOVE,
        Feed::Event(ToolEvent::Down(_)) => STEP_SITE_PRESS,
        Feed::Event(ToolEvent::Up(_)) => STEP_SITE_RELEASE,
        _ => STEP_SITE_OTHER,
    }
}

fn settle_taken(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, surface: Surface, feed: Feed<'_>) -> Result<(Emit<ModelMutation, NoConfigMutation>, bool), Fault> {
    let _latency = semio_framework_trace::StepTimer::start(site_of(&feed));
    let Some(owner) = ctx.gestures.clone() else { return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route")) };
    let snapshot = doc.snapshot;
    let operation = doc.operation_optional();
    let window = ctx.view.as_ref().and_then(|view| view.window_id.clone()).unwrap_or_default();
    let seed = operation.map_or("", |operation| operation.authoring_seed.as_str());
    let labels = ctx.labels();
    let instance = Some(&owner);
    let (taken, step, preview) = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_document_inference(instance, doc, |inference| {
        let mut tool = ToolContext::new(snapshot, inference, surface, seed);
        tool.instance = instance;
        tool.selected = &ctx.selected;
        tool.library = &ctx.library_selected;
        tool.labels = labels;
        tool.identity = operation.map(|operation| semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::identity_of(&operation.canonical_base_revision));
        owner.with_mut::<GestureOwner, _>(|owner| {
            Ok(match &feed {
                Feed::Event(event) => with_taken(owner.advance(&window, &ctx.window_kind, &ctx.utility, &mut tool, event)),
                Feed::Path(events) => with_taken(owner.advance_path(&window, &ctx.window_kind, &ctx.utility, &mut tool, events)),
                Feed::Line(line) => with_taken(owner.enter(&window, &ctx.window_kind, &ctx.utility, &mut tool, line)),
                Feed::Cursor { delta, start } => with_taken(owner.cursor(&window, &ctx.window_kind, &ctx.utility, &mut tool, *delta, *start)),
                Feed::Key(key) => owner.key(&window, &ctx.utility, &mut tool, *key),
            })
        })
    })?;
    let addressed = ctx.view.as_ref().is_some_and(|view| view.window_id.is_some());
    if taken && addressed && preview != ctx.window_transient.preview {
        ctx.transient_out = Some(BimWindowTransient { preview, pointer_generation: ctx.window_transient.pointer_generation + 1, engagement_input: ctx.window_transient.engagement_input.clone() });
    }
    emit_of(step, ctx).map(|emit| (emit, taken))
}

fn with_taken((step, preview): (Step, Preview)) -> (bool, Step, Preview) {
    (true, step, preview)
}

/// 🔑️ Offers `key` to the gesture of the addressed window and answers the emit of what the tool did, or `None` when the tool took no use of the key, so the key keeps its other meaning.
pub fn run_key(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, key: GestureKey) -> Result<Option<Emit<ModelMutation, NoConfigMutation>>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, _)) = surface_of(ctx, doc.snapshot) else { return Ok(None) };
    settle_taken(ctx, doc, surface, Feed::Key(key)).map(|(emit, taken)| taken.then_some(emit))
}

/// ⌨️ The point a keyboard cursor starts from when the pointer never was in the window and the gesture hangs on nothing: the centre of the view (the plan and the section centre their camera, the world has no plan point).
pub fn cursor_start(ctx: &BimDispatchCtx) -> P {
    match ctx.window_kind.as_str() {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID => [ctx.plan.viewport.x, -ctx.plan.viewport.y],
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID => [ctx.section.viewport.x, -ctx.section.viewport.y],
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID => [ctx.sheet.viewport.x, ctx.sheet.viewport.y],
        _ => [0.0, 0.0],
    }
}

/// ⌨️ Moves the keyboard cursor of the addressed window by `delta` metres, or clicks at it when `delta` is none, and answers the emit like [`run`]: the arrow keys move the cursor, the place key clicks, so every placement tool can be driven without a pointer or a typed line.
pub fn run_cursor(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, delta: Option<P>) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, _)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    let start = cursor_start(ctx);
    settle(ctx, doc, surface, Feed::Cursor { delta, start })
}

/// ⌨️ Keeps `line` as the entry typed into the addressed window: the window transient holds it for the field, the presence shares it with the other authors. Writes only what changes.
pub fn keep_entry(ctx: &mut BimDispatchCtx, line: &str) {
    if ctx.view.as_ref().is_none_or(|view| view.window_id.is_none()) {
        return;
    }
    let mut transient = ctx.transient_out.take().unwrap_or_else(|| ctx.window_transient.clone());
    transient.engagement_input = line.to_string();
    if transient != ctx.window_transient {
        ctx.transient_out = Some(transient);
    }
    if ctx.presence.engagement_input != line {
        ctx.presence_out.push(ctx.presence.typing(line));
    }
}

/// ➡️ The event a cancelled or completed gesture command carries without a pointer.
pub fn run_keyed(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, event: ToolEvent) -> Result<Emit<ModelMutation, NoConfigMutation>, Fault> {
    run(ctx, doc, |_| event, &Raw::default())
}
//#endregion 🔖️Run




