//! 🧵️ BIM authoring gestures. A gesture is a retained tool statechart per window instance: the pointer commands (`canvasPointerDown/Move/Up`, `canvasDoubleClick`, `canvasCommitDraft`,
//! `canvasEscape`, `worldPointerDown/Move/Up`) advance the session of the window they address, and every advance answers one history row of `create-*` / `set-*` / `move-*` mutations
//! (or none), a selection request, and the marks the window shows meanwhile. The marks travel in the window transient (ephemeral, local, never a document operation); the sessions
//! live in the app instance's operation owner, so a gesture survives from one pointer command to the next and dies with its window, its utility or its instance.
//!
//! Layout: `plane` (geometry), `snap` (what a pointer means), `session` (events, context, steps, previews), one node per tool family (`chain`, `area`, `point`, `opening`, `select`,
//! `transform`, `split`), `typed` (the keyboard twin of the pointer: typed points and, through `run_cursor`, the arrow-key cursor), `overlay` (marks to canvas records). This node owns the registry of tools, the owner and `run` and `run_typed`, the entries the
//! pointer and keyboard commands call.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane;
use semio_s_artifact_bim_model_tests::editor::bim::presence::BimPresenceMutation;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::place;
#[path = "🌀️route/🦀️.rs"]
pub mod route;

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::P;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{GestureKey, Modifiers, Pointer, Step, Surface, Tool, ToolContext, ToolEvent};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Shape};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::snap_mark;
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::{BimWindowTransient, GestureStage};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactInstanceOperationOwner, ArtifactView, Effect, Emit, Fault, PluginLifecycleStep};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
use std::collections::BTreeMap;
use std::sync::Arc;

//#region 🔖️Registry
/// 🖱️ The commands that carry a pointer, a key or a typed line to the gesture of the addressed window.
pub const POINTER_COMMAND_IDS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasEscape", "worldPointerDown", "worldPointerMove", "worldPointerUp", "engagementInput", "engagementSubmit", "cursorLeft", "cursorRight", "cursorUp", "cursorDown", "cursorLeftFar", "cursorRightFar", "cursorUpFar", "cursorDownFar", "cursorPlace"];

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
        "select" => Box::new(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::select::Select::default()),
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
        "paste" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::Paste>::default(),
        "draw-section" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::views::ViewLine::new(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Section)),
        "draw-elevation" => Box::new(semio_s_artifact_bim_model_coordination::editor::bim::gestures::views::ViewLine::new(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Elevation)),
        "corner" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::corner::Corner>::default(),
        "fillet" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::fillet::Fillet>::default(),
        "match" => Box::<semio_s_artifact_bim_model_move_storey::editor::bim::gestures::matching::Match>::default(),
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

/// 🏷️ The name a snap marker carries, in the viewer's language.
pub fn snap_name(labels: &semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels, kind: semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapKind) -> String {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapKind;
    let text = match kind {
        SnapKind::Endpoint => labels.snap_endpoint,
        SnapKind::Intersection => labels.snap_intersection,
        SnapKind::Midpoint => labels.snap_midpoint,
        SnapKind::Opening => labels.snap_opening,
        SnapKind::Perpendicular => labels.snap_perpendicular,
        SnapKind::Grid => labels.snap_grid,
        SnapKind::Edge => labels.snap_edge,
        SnapKind::Face => labels.snap_face,
        SnapKind::Underlay => labels.snap_underlay,
        SnapKind::Extension => labels.snap_extension,
        SnapKind::Orthogonal => labels.snap_orthogonal,
        SnapKind::Free => return String::new(),
    };
    text.as_str().to_string()
}

//#region 🔖️Owner
/// 📏️ How far beside the pointer the angle and the snap name stand, in pixels.
const LABEL_OFFSET_PIXELS: f64 = 14.0;

/// 🧭️ The gesture of one window: the utility it was started for and its statechart.
pub struct ToolSession {
    utility: String,
    tool: Box<dyn Tool>,
    last: Option<P>,
    reach: f64,
    hit: Option<semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapHit>,
    locks: semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::Locks,
}

impl ToolSession {
    pub fn new(utility: &str, window_kind: &str) -> Self {
        Self { utility: utility.to_string(), tool: build_tool(utility, window_kind), last: None, reach: semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::REACH, hit: None, locks: Default::default() }
    }

    pub fn utility(&self) -> &str {
        &self.utility
    }

    /// 🔓️ No typed dimension, with the focus on the one a number fills first.
    fn unlocked(&self) -> semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::Locks {
        semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::Locks { focus: self.tool.fields().first().copied().unwrap_or_default(), ..Default::default() }
    }

    /// ➡️ Hands one event to the tool. A pointer is held to the locked dimensions; Escape drops the locks, then the step in progress and, with nothing in progress, puts the tool down.
    fn step_of(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        let anchor = self.tool.anchor();
        let held = |session: &mut Self, mut pointer: Pointer| {
            session.reach = pointer.tolerance;
            session.last = Some(pointer.at);
            if let Some(anchor) = anchor.filter(|_| session.tool.dimensioned() && session.locks.active()) {
                pointer = Pointer { at: session.locks.apply(anchor, pointer.at), tolerance: semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::REACH, modifiers: Modifiers { shift: false, ..pointer.modifiers } };
            }
            pointer
        };
        let event = match *event {
            ToolEvent::Down(pointer) => ToolEvent::Down(held(self, pointer)),
            ToolEvent::Move(pointer) => ToolEvent::Move(held(self, pointer)),
            ToolEvent::Up(pointer) => ToolEvent::Up(held(self, pointer)),
            ToolEvent::Double(pointer) => ToolEvent::Double(held(self, pointer)),
            ToolEvent::Escape if self.locks.active() => {
                self.locks = self.unlocked();
                return Step::default();
            }
            other => other,
        };
        let busy = self.tool.busy();
        ctx.caches.borrow_mut().hit = None;
        let mut step = self.tool.event(ctx, &event);
        let hit = ctx.caches.borrow_mut().hit.take();
        if matches!(event, ToolEvent::Down(_) | ToolEvent::Move(_) | ToolEvent::Up(_)) {
            self.hit = hit;
        }
        if self.tool.anchor() != anchor {
            self.locks = self.unlocked();
        }
        if event == ToolEvent::Escape && !busy && self.utility != semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY {
            step.arm = Some(semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY.to_string());
        }
        step
    }

    /// 🫧️ The marks of the tool and, while a segment hangs on its anchor, the length and angle from the anchor to where the pointer means, with the field a typed number fills in brackets; every snap is marked and named.
    pub fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        use semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::Field;
        let mut preview = self.tool.preview(ctx);
        let anchor = self.tool.anchor().filter(|_| self.tool.dimensioned());
        let target = self.hit.as_ref().map(|hit| hit.point).or_else(|| self.last.map(|last| anchor.map_or(last, |anchor| self.locks.apply(anchor, last))));
        if let (Some(anchor), Some(at)) = (anchor, target) {
            if plane::dist(anchor, at) > plane::COINCIDENT {
                let field = |focus: Field, text: String| if self.locks.touched && self.locks.focus == focus { format!("[{text}]") } else { text };
                let labels = ctx.labels.unwrap_or(&semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels::NATIVE_EN);
                let mut above = 0.0;
                for wanted in self.tool.fields() {
                    match wanted {
                        Field::Length => {
                            preview.marks.retain(|mark| mark.shape != Shape::Label || mark.text != format!("{:.2} m", plane::dist(anchor, at)));
                            preview.marks.push(Mark::label(plane::mid(anchor, at), field(Field::Length, format!("{:.2} m", plane::dist(anchor, at)))));
                        }
                        Field::Angle => preview.marks.push(Mark::label([at[0] + LABEL_OFFSET_PIXELS * self.reach, at[1] + LABEL_OFFSET_PIXELS * self.reach], field(Field::Angle, format!("{:.1}°", plane::angle(anchor, at).to_degrees())))),
                        Field::Height | Field::Offset => {
                            let Some(value) = self.tool.dimension(ctx, *wanted) else { continue };
                            let name = if *wanted == Field::Height { labels.field_height } else { labels.field_base_offset };
                            above += 1.0;
                            preview.marks.push(Mark::label([at[0] + LABEL_OFFSET_PIXELS * self.reach, at[1] + (1.0 + above) * LABEL_OFFSET_PIXELS * self.reach], field(*wanted, format!("{}: {value:.2} m", name.as_str()))));
                        }
                    }
                }
            }
        }
        if let Some(hit) = self.hit.as_ref().filter(|hit| hit.kind != semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapKind::Free) {
            if preview.marks.iter().all(|mark| mark.shape != Shape::Snap) {
                preview.marks.push(snap_mark(hit));
            }
            let labels = ctx.labels.unwrap_or(&semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels::NATIVE_EN);
            preview.marks.push(Mark::label([hit.point[0] + LABEL_OFFSET_PIXELS * self.reach, hit.point[1] - LABEL_OFFSET_PIXELS * self.reach], snap_name(labels, hit.kind)));
        }
        preview.running = self.tool.busy();
        preview
    }

    /// 🪜️ How far the gesture has come (see [`Tool::stage`]).
    pub fn stage(&self) -> u8 {
        self.tool.stage()
    }

    /// ➡️ Advances the statechart by one event and projects the marks it shows afterwards.
    pub fn advance(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> (Step, Preview) {
        let step = self.step_of(ctx, event);
        (step, self.preview(ctx))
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
        (step, self.preview(ctx))
    }

    /// ⌨️ Feeds one typed line to the tool as a click at the point it names: a press, the release and a move to the same exact point, in one step. An empty line finishes the gesture, as
    /// Enter does; a line that names no point is refused and leaves the gesture untouched.
    pub fn enter(&mut self, ctx: &mut ToolContext<'_>, line: &str) -> (Step, Preview) {
        use semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::{number, Entry, Field};
        let localized = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::localized_input(line, ctx.decimal_comma);
        let line = localized.as_ref();
        if let Some(step) = self.tool.line(ctx, line) {
            return (step, self.preview(ctx));
        }
        if self.utility == semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY && self.tool.anchor().is_none() && !line.trim().is_empty() {
            return (Step::refuse(NONE_ACTIVE), self.preview(ctx));
        }
        let anchor = self.tool.anchor().filter(|_| self.tool.dimensioned());
        if let (Some(value), Field::Height | Field::Offset) = (number(line).filter(|_| anchor.is_some()), self.locks.focus) {
            let step = if self.tool.set_dimension(self.locks.focus, value) { Step::default() } else { Step::refuse(semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::INVALID) };
            return (step, self.preview(ctx));
        }
        if let Some(degrees) = line.trim().strip_prefix('<').and_then(number).filter(|_| anchor.is_some()) {
            self.locks.angle = Some(degrees.to_radians());
            return (Step::default(), self.preview(ctx));
        }
        let Some(entry) = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::parse(line) else { return (Step::refuse(semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::INVALID), self.preview(ctx)) };
        let mut locks = std::mem::take(&mut self.locks);
        if let (Entry::Length(value), Some(anchor)) = (entry, anchor) {
            locks.set(value);
            if !self.tool.fields().contains(&Field::Length) {
                locks.length = Some(1.0);
            }
            let toward = self.last.filter(|last| plane::dist(anchor, *last) > plane::COINCIDENT).unwrap_or([anchor[0] + value.abs(), anchor[1]]);
            return self.click(ctx, locks.apply(anchor, toward));
        }
        let Some(at) = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::resolve(&entry, self.tool.anchor(), self.last) else { return self.advance(ctx, &ToolEvent::Finish) };
        self.click(ctx, at)
    }

    /// 🔑️ Offers a key to the tool; the flag says whether the tool took it (a tool that has no use for the key leaves it to its other meaning).
    pub fn key(&mut self, ctx: &mut ToolContext<'_>, key: GestureKey) -> (bool, Step, Preview) {
        let mut step = self.tool.key(ctx, key);
        if step.is_none() {
            match key {
                GestureKey::Next | GestureKey::Previous if self.tool.dimensioned() && self.tool.anchor().is_some() => {
                    if let Some(value) = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::number(&semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::localized_input(ctx.entry, ctx.decimal_comma)) {
                        self.locks.set(value);
                        self.tool.set_dimension(self.locks.focus, value);
                    }
                    self.locks.next(self.tool.fields(), key == GestureKey::Previous);
                    step = Some(Step::default());
                }
                GestureKey::Back if self.utility != semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY => step = Some(Step::default()),
                _ => {}
            }
        }
        (step.is_some(), step.unwrap_or_default(), self.preview(ctx))
    }

    fn click(&mut self, ctx: &mut ToolContext<'_>, at: P) -> (Step, Preview) {
        let pointer = Pointer { at, modifiers: Modifiers::default(), tolerance: semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::REACH };
        let mut step = Step::default();
        let events = [ToolEvent::Down(pointer), ToolEvent::Up(pointer), ToolEvent::Move(pointer)];
        let events = if self.tool.dragging() { &events[1..2] } else { &events[..] };
        for event in events {
            step = step.then(self.advance(ctx, event).0);
            if step.refused.is_some() {
                break;
            }
        }
        (step, self.preview(ctx))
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

/// 🪞️ What a window drew last: the revision it was read at, the revision since which it is unchanged, and the value itself.
struct Drawn {
    seen: [u8; 32],
    since: [u8; 32],
    value: Box<dyn std::any::Any + Send + Sync>,
}

/// 🧊️ How the plan windows of one app instance were painted: layers built, layers reused. A pointer move that only shows another preview reuses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderCensus {
    pub built: u64,
    pub reused: u64,
}

/// 🧳️ The sessions of every window of one app instance, retained between pointer commands, the static layers of its plan windows and the prepared scene pages of its world and section windows, closed with the instance.
#[derive(Default)]
pub struct GestureOwner {
    sessions: BTreeMap<String, ToolSession>,
    layers: BTreeMap<String, (plan::LayerKey, Arc<plan::StaticLayer>)>,
    census: RenderCensus,
    drawn: BTreeMap<String, Drawn>,
    kept: BTreeMap<String, Box<dyn std::any::Any + Send + Sync>>,
    world_scenes: world::SceneSlots,
    meshes: world::MeshCache,
    section_scenes: section::SceneSlots,
    caches: semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolCaches,
    worked: BTreeMap<String, Option<u32>>,
    overviews: BTreeMap<String, (u32, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig)>,
    restored: BTreeMap<String, (store::Viewport3dOrbit, bool)>,
    tick: u64,
    ghosts_before: u64,
}

impl GestureOwner {
    /// 👻️ Every preview published until now belongs to a tool put down, in whichever window it stands; `seen` is the newest order the addressed window holds.
    pub fn drop_ghosts(&mut self, seen: u64) {
        self.ghosts_before = self.tick(seen);
    }

    /// 👻️ The order below which a preview is a ghost.
    pub fn ghosts_before(&self) -> u64 {
        self.ghosts_before
    }

    /// ✍️ Notes that the author pressed, keyed or typed in `window`: the view it shows stays where it is from then on.
    pub fn work(&mut self, window: &str) {
        self.worked.insert(window.to_string(), None);
    }

    /// ✍️ Whether the author has worked in `window` on the view of this framing `revision`; the first paint after a step binds the step to the view it shows.
    pub fn worked(&mut self, window: &str, revision: u32) -> bool {
        self.worked.get_mut(window).is_some_and(|at| *at.get_or_insert(revision) == revision)
    }

    /// 🎥️ The unnavigated 3D window `window`: while `held`, the configuration it last painted on this `revision`, else `fresh`, which it then keeps.
    pub fn overview(&mut self, window: &str, revision: u32, held: bool, fresh: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig) -> semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig {
        match self.overviews.get(window) {
            Some((at, kept)) if held && *at == revision => kept.clone(),
            _ => {
                self.overviews.insert(window.to_string(), (revision, fresh.clone()));
                fresh
            }
        }
    }

    /// 🧭️ Whether the kept camera of the 3D window `window` misses the model: judged once, at the first paint where `looks` can tell, and true only while the window still holds that camera, so a camera the author moves is never taken back.
    pub fn stale_camera(&mut self, window: &str, camera: store::Viewport3dOrbit, looks: Option<bool>) -> bool {
        if let Some(looks) = looks {
            self.restored.entry(window.to_string()).or_insert((camera, !looks));
        }
        self.restored.get(window).is_some_and(|(kept, stale)| *stale && *kept == camera)
    }

    /// 🔢️ The order of the next window-transient publication: greater than every earlier one of this instance and than `seen`, the newest the window already holds.
    pub fn tick(&mut self, seen: u64) -> u64 {
        self.tick = self.tick.max(seen) + 1;
        self.tick
    }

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

    /// 🔑️ Offers `key` to the session of `window` for `utility`, started when there is none, so a drawing tool that was just armed takes its Backspace; the flag says whether the tool took it.
    pub fn key(&mut self, window: &str, window_kind: &str, utility: &str, ctx: &mut ToolContext<'_>, key: GestureKey) -> (bool, Step, Preview) {
        self.lent(ctx, |owner, ctx| owner.session(window, window_kind, utility).key(ctx, key))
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

    fn layer(&mut self, window: &str, key: &plan::LayerKey) -> (Option<Arc<plan::StaticLayer>>, bool) {
        let kept = self.layers.get(window);
        let current = kept.is_some_and(|(kept, _)| kept == key);
        if current {
            self.census.reused += 1;
        }
        (kept.map(|(_, layer)| layer.clone()), current)
    }

    fn keep(&mut self, window: &str, key: plan::LayerKey, layer: Arc<plan::StaticLayer>) {
        match self.layers.get(window) {
            Some((_, kept)) if Arc::ptr_eq(kept, &layer) => self.census.reused += 1,
            _ => self.census.built += 1,
        }
        self.layers.insert(window.to_string(), (key, layer));
    }
}

/// ✍️ [`GestureOwner::worked`] of `instance`; no for an instance whose owner is busy or absent.
pub fn window_worked(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, revision: u32) -> bool {
    instance.is_some_and(|owner| owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.worked(window, revision))).unwrap_or_default())
}

/// 🎥️ [`GestureOwner::overview`] of `instance`; `fresh` for an instance whose owner is busy or absent.
pub fn window_overview(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, revision: u32, held: bool, fresh: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig) -> semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig {
    instance.and_then(|owner| owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.overview(window, revision, held, fresh.clone()))).ok()).unwrap_or(fresh)
}

/// 🧭️ [`GestureOwner::stale_camera`] of `instance`; no for an instance whose owner is busy or absent.
pub fn window_stale_camera(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, camera: store::Viewport3dOrbit, looks: Option<bool>) -> bool {
    instance.is_some_and(|owner| owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.stale_camera(window, camera, looks))).unwrap_or_default())
}

/// 🧊️ The static layer of the plan window `window` for `key`: the one the instance kept when its key still holds, else the one `build` makes from the kept one and the instance keeps. An instance whose owner is busy or absent builds without keeping.
pub fn plan_layer(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, key: plan::LayerKey, build: impl FnOnce(Option<Arc<plan::StaticLayer>>) -> Arc<plan::StaticLayer>) -> Arc<plan::StaticLayer> {
    let Some(owner) = instance else { return build(None) };
    let (kept, current) = owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.layer(window, &key))).unwrap_or_default();
    if let Some(hit) = kept.clone().filter(|_| current) {
        return hit;
    }
    let layer = build(kept);
    let _ = owner.with_mut::<GestureOwner, _>(|owner| {
        owner.keep(window, key, layer.clone());
        Ok(())
    });
    layer
}

/// 🪞️ The revision since which `window` shows what `read` returns at `revision`, so an edit that draws nothing keys like the one before it. `read` runs once for each new revision. `view` is what of the window the value was read for: a value read for another view never carries its revision over.
pub fn drawn_since<V: PartialEq + Send + Sync + 'static, T: PartialEq + Send + Sync + 'static>(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, view: V, revision: [u8; 32], read: impl FnOnce() -> T) -> [u8; 32] {
    let Some(owner) = instance else { return revision };
    if let Ok(Some(since)) = owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.drawn.get(window).filter(|drawn| drawn.seen == revision && drawn.value.downcast_ref::<(V, T)>().is_some_and(|held| held.0 == view)).map(|drawn| drawn.since))) {
        return since;
    }
    let value = (view, read());
    owner.with_mut::<GestureOwner, _>(|owner| {
        let since = owner.drawn.get(window).filter(|drawn| drawn.value.downcast_ref::<(V, T)>() == Some(&value)).map_or(revision, |drawn| drawn.since);
        owner.drawn.insert(window.to_string(), Drawn { seen: revision, since, value: Box::new(value) });
        Ok(since)
    })
    .unwrap_or(revision)
}

/// 🗃️ What `make` returns for `key`, kept by the instance for `window` while the key holds.
pub fn kept<K: PartialEq + Send + Sync + 'static, V: Clone + Send + Sync + 'static>(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, key: K, make: impl FnOnce() -> V) -> V {
    let Some(owner) = instance else { return make() };
    if let Ok(Some(hit)) = owner.with_mut::<GestureOwner, _>(|owner| Ok(owner.kept.get(window).and_then(|held| held.downcast_ref::<(K, V)>()).filter(|held| held.0 == key).map(|held| held.1.clone()))) {
        return hit;
    }
    let value = make();
    let _ = owner.with_mut::<GestureOwner, _>(|owner| {
        owner.kept.insert(window.to_string(), Box::new((key, value.clone())));
        Ok(())
    });
    value
}

/// ♻️ The pages of the world window `window` for `key`, kept by the instance while the key holds (see [`semio_plugin::scene_pages_once`]); `build` borrows the mesh cache all world windows of the instance share.
pub fn world_pages(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, key: Option<world::SceneKey>, build: impl FnOnce(&mut world::MeshCache) -> semio_plugin::UiAssemblyResult<semio_plugin::PreparedScenePages<semio_plugin::World3dScene>>) -> semio_plugin::UiAssemblyResult<Arc<semio_plugin::PreparedScenePages<semio_plugin::World3dScene>>> {
    semio_plugin::scene_pages_once(
        |act| {
            if let Some(instance) = instance {
                let _ = instance.with_mut::<GestureOwner, _>(|owner| {
                    act(&mut owner.world_scenes);
                    Ok(())
                });
            }
        },
        window,
        key,
        || {
            let mut meshes = world::MeshCache::default();
            let swap = |meshes: &mut world::MeshCache| {
                if let Some(instance) = instance {
                    let _ = instance.with_mut::<GestureOwner, _>(|owner| {
                        std::mem::swap(meshes, &mut owner.meshes);
                        Ok(())
                    });
                }
            };
            swap(&mut meshes);
            let built = build(&mut meshes);
            swap(&mut meshes);
            built
        },
    )
}

/// ♻️ The pages of the section window `window` for `key`, kept by the instance while the key holds (see [`semio_plugin::scene_pages_once`]).
pub fn section_pages(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, key: Option<section::SceneKey>, build: impl FnOnce() -> semio_plugin::UiAssemblyResult<semio_plugin::PreparedScenePages<semio_plugin::Canvas2dScene>>) -> semio_plugin::UiAssemblyResult<Arc<semio_plugin::PreparedScenePages<semio_plugin::Canvas2dScene>>> {
    semio_plugin::scene_pages_once(
        |act| {
            if let Some(instance) = instance {
                let _ = instance.with_mut::<GestureOwner, _>(|owner| {
                    act(&mut owner.section_scenes);
                    Ok(())
                });
            }
        },
        window,
        key,
        build,
    )
}

/// 🧮️ How many prepared world and section scenes `instance` built and reused so far, in that order.
pub fn scene_census(instance: &semio_plugin::ArtifactInstanceOperationOwnerHandle) -> [semio_plugin::ScenePageCensus; 2] {
    instance.with_mut::<GestureOwner, _>(|owner| Ok([owner.world_scenes.census(), owner.section_scenes.census()])).unwrap_or_default()
}

/// 🧱️ How many solid meshes `instance` serialised and reused so far.
pub fn mesh_census(instance: &semio_plugin::ArtifactInstanceOperationOwnerHandle) -> world::MeshCensus {
    instance.with_mut::<GestureOwner, _>(|owner| Ok(owner.meshes.census())).unwrap_or_default()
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
        self.drawn.clear();
        self.kept.clear();
        self.world_scenes.clear();
        self.meshes.clear();
        self.section_scenes.clear();
        self.caches = Default::default();
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.sessions.is_empty() && self.world_scenes.is_empty() && self.meshes.is_empty() && self.section_scenes.is_empty()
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
    pub pixel: Option<f64>,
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

/// 🔍️ The view what is annotated in the addressed window belongs to: the view a section window shows, or the detail view a plan window shows. A plan window of a storey annotates the storey.
fn annotated_view(ctx: &BimDispatchCtx, snapshot: &ModelSnapshot) -> Option<String> {
    match ctx.window_kind.as_str() {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID => semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::active_view(snapshot, &ctx.section),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID => semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::active_view(snapshot, &ctx.plan).filter(|id| snapshot.views.get(id).is_some_and(|view| view.detail_of.is_some())),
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
    let tolerance = match surface {
        Surface::World { .. } => raw.pixel.unwrap_or(reach),
        _ => reach,
    };
    Pointer { at, modifiers: raw.modifiers, tolerance }
}

/// 🧭️ `raw` with the world ground point of a 3D window in the plan coordinates of the building it draws on; every other surface keeps it.
pub fn grounded(snapshot: &ModelSnapshot, surface: &Surface, raw: &Raw) -> Raw {
    let Surface::World { storey } = surface else { return *raw };
    let ground = raw.ground.map(|[x, y]| {
        let [x, y, _] = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::to_plan(snapshot, storey, None, [x, y, 0.0]);
        [x, y]
    });
    Raw { ground, ..*raw }
}
//#endregion 🔖️Surface

//#region 🔖️Run
/// 🚫️ The refusal of a gesture command dispatched outside its retained route (no session owner).
pub const RETAINED_ROUTE: &str = "bim.gesture.retained-route";

/// 🚫️ The refusal of a typed line while no tool is active and nothing is being dragged: the line stays in the entry field.
pub const NONE_ACTIVE: &str = "bim.tool.none-active";

/// 🧱️ The emit of a step: its mutations as one history row, its selection request and the utility it arms; a refused step is the command's fault.
pub fn emit_of(step: Step, ctx: &BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if let Some(code) = step.refused {
        return Err(step.params.into_iter().fold(fault(code, "the authoring tool could not write what the pointer meant"), |fault, (name, value)| fault.with_param(name, value)));
    }
    let opened: Vec<Effect> = step
        .mutations
        .iter()
        .filter_map(|mutation| match mutation {
            ModelMutation::CreateView(created) => ctx.view.as_ref().map(|view| semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::markers::open_effect(view, created.view.kind, &created.id)),
            _ => None,
        })
        .collect();
    let mut emit = if step.mutations.is_empty() { Emit::default() } else { Emit::mutations(step.mutations) };
    if let Some(pick) = step.pick {
        emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &pick.targets, pick.merge));
    }
    if let (Some(utility), Some(window)) = (step.arm, ctx.view.as_ref().and_then(|view| view.window_id.clone())) {
        emit.effects.push(Effect::SetActiveUtility { window_id: window, utility_id: utility });
    }
    emit.effects.extend(opened);
    Ok(emit)
}

/// ➡️ What drives one step of a gesture: a window event, or a typed line.
enum Feed<'a> {
    Event(ToolEvent),
    Path(Vec<ToolEvent>),
    Line(&'a str),
    Cursor { delta: Option<P>, start: P },
    Key(GestureKey),
    Context(Pointer),
}

/// ➡️ Advances the addressed window's gesture by `event` and answers the emit; the new preview is left in `ctx.transient_out` when it differs from the window's current one.
pub fn run(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, event: impl FnOnce(&Pointer) -> ToolEvent, raw: &Raw) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, reach)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    let pointer = pointer_of(ctx, &surface, reach, &grounded(doc.snapshot, &surface, raw));
    settle(ctx, doc, surface, Feed::Event(event(&pointer)))
}

/// 🖱️ Selects what the context menu opened at `raw` is about to act on; no tool sees the press, and a running gesture keeps the selection as it is.
pub fn run_context(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, raw: &Raw) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, reach)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    if ctx.window_transient.preview.running {
        return Ok(Emit::default());
    }
    let pointer = pointer_of(ctx, &surface, reach, &grounded(doc.snapshot, &surface, raw));
    settle(ctx, doc, surface, Feed::Context(pointer))
}

/// 🧵️ The newest coalesced samples one pointer move batch feeds its tool besides the move itself; older ones are stale and dropped (latest wins), so one batch costs a bounded number of tool events.
pub const TRAIL_MAXIMUM: usize = 8;

/// 🧵️ Advances the addressed window's gesture by every sample of one coalesced pointer batch, oldest first (`trail`, in canvas pixels, the last of which is `raw` itself), and answers the emit like [`run`]. Only the newest [`TRAIL_MAXIMUM`] samples are fed, the preview is projected once and written once.
pub fn run_trail(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, raw: &Raw, trail: &[[f64; 2]]) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, reach)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    let raw = &grounded(doc.snapshot, &surface, raw);
    let earlier = &trail[trail.len().saturating_sub(TRAIL_MAXIMUM)..];
    let mut events: Vec<ToolEvent> = earlier.iter().filter(|sample| **sample != [raw.x, raw.y]).map(|[x, y]| ToolEvent::Move(pointer_of(ctx, &surface, reach, &Raw { x: *x, y: *y, ..*raw }))).collect();
    events.push(ToolEvent::Move(pointer_of(ctx, &surface, reach, raw)));
    settle(ctx, doc, surface, Feed::Path(events))
}

/// ⌨️ Advances the addressed window's gesture by the typed `line` (a point, an offset, a length or nothing to finish) and answers the emit like [`run`].
pub fn run_typed(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, line: &str) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, _)) = surface_of(ctx, doc.snapshot) else { return Ok(Emit::default()) };
    settle(ctx, doc, surface, Feed::Line(line))
}

fn settle(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, surface: Surface, feed: Feed<'_>) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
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

fn settle_taken(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, surface: Surface, feed: Feed<'_>) -> Result<(Emit<ModelMutation, BimConfigMutation>, bool), Fault> {
    let _latency = semio_framework_trace::StepTimer::start(site_of(&feed));
    let Some(owner) = ctx.gestures.clone() else { return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route")) };
    let snapshot = doc.snapshot;
    let operation = doc.operation_optional();
    let window = ctx.view.as_ref().and_then(|view| view.window_id.clone()).unwrap_or_default();
    let seed = operation.map_or("", |operation| operation.authoring_seed.as_str());
    let labels = ctx.labels();
    let seen = shown_selection(ctx, snapshot);
    let instance = Some(&owner);
    let held = ctx.window_transient.preview.edit.clone();
    let hovering = matches!(feed, Feed::Path(_) | Feed::Cursor { .. } | Feed::Event(ToolEvent::Move(_)));
    let family = semio_s_artifact_bim_model_dispatch_context::editor::bim::tool_options::group_of(&ctx.utility).map(|group| group.family.kind()).filter(|kind| *kind != "family" && !hovering);
    let drawing = matches!(surface, Surface::Plan { .. } | Surface::World { .. }) && semio_s_artifact_bim_model_kit::editor::bim::utilities::draws(&ctx.utility);
    let started = if drawing { semio_s_artifact_bim_model_dispatch_context::editor::bim::starter::starter(snapshot, semio_s_artifact_bim_model_dispatch_context::editor::bim::starter::Need::Storey, family, labels).map_err(|code| fault(code, "the model could not be prepared for drawing"))? } else { None };
    let model = started.as_ref().map_or(snapshot, |started| &started.model);
    let mut committed = Vec::new();
    if let Some(edit) = &held {
        match &feed {
            Feed::Line(line) => return close_text_edit(ctx, snapshot, edit, line).map(|emit| (emit, true)),
            Feed::Event(ToolEvent::Escape) => return close_text_edit(ctx, snapshot, edit, "").map(|emit| (emit, true)),
            Feed::Key(_) => return Ok((Emit::default(), true)),
            Feed::Event(ToolEvent::Down(_)) => committed.extend(text_mutation(ctx, snapshot, edit, &ctx.window_transient.engagement_input)?),
            _ => {}
        }
    }
    let pressed = matches!(feed, Feed::Event(ToolEvent::Down(_)));
    let mut demand = demand_of(&surface, &ctx.utility, seen.as_slice(), snapshot);
    let sectioned = matches!(surface, Surface::Section { .. });
    let drawn_on = if started.is_some() { surface_of(ctx, model).map_or(surface.clone(), |(surface, _)| surface) } else { surface.clone() };
    if let Some(view) = annotated_view(ctx, snapshot).filter(|_| sectioned || matches!(feed, Feed::Event(ToolEvent::Double(_)))) {
        demand = demand.with(semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelNode::View(view));
    }
    if sectioned {
        demand.add(&semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::Demand::of(semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::ROOMS));
    }
    let motion = matches!(feed, Feed::Path(_) | Feed::Cursor { delta: Some(_), .. } | Feed::Context(_) | Feed::Event(ToolEvent::Move(_)));
    let ((taken, step, mut preview), stage) = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_document_demand(instance, doc, &demand, |inference, _| {
        let (sight, sight_key) = (semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::sight(model, ctx), semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::sight_key(ctx));
        let mut tool = ToolContext::new(model, inference, drawn_on, seed);
        tool.admits = Some(&*sight);
        tool.admits_key = &sight_key;
        tool.instance = instance;
        tool.library = &ctx.tool_library;
        tool.options = &ctx.tool_options;
        tool.snaps_off = snaps_off(&ctx.tool_options);
        (tool.hidden, tool.isolated) = visibility_of(ctx);
        tool.eye = eye_of(ctx, snapshot, inference, &seen);
        tool.on_view = annotated_view(ctx, snapshot);
        tool.section = sectioned.then_some(&ctx.section);
        tool.selected = &seen;
        tool.labels = labels;
        tool.entry = &ctx.window_transient.engagement_input;
        tool.decimal_comma = ctx.view.as_ref().is_some_and(|view| view.locale == semio_ui_locale::Locale::De);
        tool.entered = &ctx.window_transient.entered_group;
        tool.working = &ctx.presence.storey;
        tool.identity = operation.map(|operation| semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::identity_of(&operation.canonical_base_revision));
        owner.with_mut::<GestureOwner, _>(|owner| {
            let advanced = match &feed {
                Feed::Event(event) => with_taken(owner.advance(&window, &ctx.window_kind, &ctx.utility, &mut tool, event)),
                Feed::Path(events) => with_taken(owner.advance_path(&window, &ctx.window_kind, &ctx.utility, &mut tool, events)),
                Feed::Line(line) => with_taken(owner.enter(&window, &ctx.window_kind, &ctx.utility, &mut tool, line)),
                Feed::Cursor { delta, start } => with_taken(owner.cursor(&window, &ctx.window_kind, &ctx.utility, &mut tool, *delta, *start)),
                Feed::Key(key) => owner.key(&window, &ctx.window_kind, &ctx.utility, &mut tool, *key),
                Feed::Context(pointer) => {
                    let picked = if matches!(tool.surface, Surface::Sheet { .. }) {
                        semio_s_artifact_bim_model_coordination::editor::bim::gestures::viewports::context_pick(&tool, pointer)
                    } else {
                        semio_s_artifact_bim_model_move_storey::editor::bim::gestures::select::context_pick(&tool, pointer)
                    };
                    (true, picked, ctx.window_transient.preview.clone())
                }
            };
            if !motion {
                owner.work(&window);
            }
            Ok((advanced, owner.sessions.get(&window).map_or(0, ToolSession::stage)))
        })
    })?;
    let addressed = ctx.view.as_ref().is_some_and(|view| view.window_id.is_some());
    let gesture = if motion { ctx.window_transient.gesture.clone() } else { GestureStage { utility: ctx.utility.clone(), stage } };
    let mut step = step;
    let opened = step.edit.take();
    let closed = pressed && held.is_some();
    let fresh = opened.is_some();
    preview.edit = opened.or_else(|| held.filter(|_| !pressed));
    let entered_group = step.enter.take().unwrap_or_else(|| ctx.window_transient.entered_group.clone());
    step.mutations.extend(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::joining(snapshot, &ctx.window_transient.entered_group, &step.mutations));
    if taken && addressed && (!motion || preview != ctx.window_transient.preview || gesture != ctx.window_transient.gesture || entered_group != ctx.window_transient.entered_group) {
        ctx.stepped = !motion;
        ctx.transient_out = Some(BimWindowTransient { preview, pointer_generation: ctx.window_transient.pointer_generation + 1, engagement_input: ctx.window_transient.engagement_input.clone(), gesture, entered_group, step_generation: ctx.window_transient.step_generation, entry_generation: ctx.window_transient.entry_generation, outline_anchor: ctx.window_transient.outline_anchor.clone(), outline_offset: ctx.window_transient.outline_offset, outline_generation: ctx.window_transient.outline_generation });
    }
    if !committed.is_empty() {
        committed.append(&mut step.mutations);
        step.mutations = committed;
    }
    let consumed = fresh || closed || (matches!(feed, Feed::Key(GestureKey::Next | GestureKey::Previous)) && !ctx.window_transient.engagement_input.is_empty());
    if consumed {
        keep_entry(ctx, "");
    }
    let bootstrap = started.map(|started| started.mutations).unwrap_or_default();
    emit_of(step, ctx).map(|mut emit| {
        if !emit.artifact_mutations.is_empty() {
            emit.artifact_mutations.splice(0..0, bootstrap);
        }
        (emit, taken)
    })
}

/// ✍️ What `line` writes as the edited text: nothing for an empty or unchanged one, else one mutation the model accepts.
fn text_mutation(ctx: &BimDispatchCtx, snapshot: &ModelSnapshot, edit: &semio_s_artifact_bim_model_storey_levels::editor::bim::marks::TextEdit, line: &str) -> Result<Option<ModelMutation>, Fault> {
    let refused = |code: &'static str| fault(code, "the text could not be written");
    let decimal_comma = snapshot.dimensions.contains_key(&edit.element) && ctx.view.as_ref().is_some_and(|view| view.locale == semio_ui_locale::Locale::De);
    let localized = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::localized_input(line, decimal_comma);
    let mutation = semio_s_artifact_bim_model_coordination::editor::bim::gestures::text::commit(snapshot, &edit.element, &localized).map_err(refused)?;
    match mutation {
        Some(mutation) if !semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::accepts_on(snapshot, &mutation) => Err(refused(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::REJECTED)),
        mutation => Ok(mutation),
    }
}

/// 🚪️ Ends the text edit of the addressed window with `line` (empty: unchanged): one history row at most, the field closed and emptied.
fn close_text_edit(ctx: &mut BimDispatchCtx, snapshot: &ModelSnapshot, edit: &semio_s_artifact_bim_model_storey_levels::editor::bim::marks::TextEdit, line: &str) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let mutations = text_mutation(ctx, snapshot, edit, line)?.into_iter().collect();
    let mut transient = ctx.window_transient.clone();
    transient.preview.edit = None;
    transient.pointer_generation += 1;
    ctx.transient_out = Some(transient);
    keep_entry(ctx, "");
    emit_of(Step { mutations, ..Step::default() }, ctx)
}

fn with_taken((step, preview): (Step, Preview)) -> (bool, Step, Preview) {
    (true, step, preview)
}

/// 🔑️ Offers `key` to the gesture of the addressed window and answers the emit of what the tool did, or `None` when the tool took no use of the key, so the key keeps its other meaning.
pub fn run_key(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, key: GestureKey) -> Result<Option<Emit<ModelMutation, BimConfigMutation>>, Fault> {
    if ctx.gestures.is_none() {
        return Err(fault(RETAINED_ROUTE, "gesture commands are reachable only through their retained route"));
    }
    let Some((surface, _)) = surface_of(ctx, doc.snapshot) else { return Ok(None) };
    settle_taken(ctx, doc, surface, Feed::Key(key)).map(|(emit, taken)| taken.then_some(emit))
}

/// 🎯️ What a gesture on `surface` reads of the model, so the first pointer move after a commit computes that and leaves the rest to the background: the levels, layouts and frames, the
/// plan (rooms and linework) of the storey it draws on, and what single tools add.
pub fn demand_of(surface: &Surface, utility: &str, selected: &[String], snapshot: &ModelSnapshot) -> semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::Demand {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, Demand, ModelNode, NodeKind};
    let shapes = kinds::LEVELS | kinds::LAYOUTS | kinds::CURTAINS | kinds::FRAMES | kinds::OPTIONS;
    match surface {
        Surface::Plan { storey } | Surface::World { storey } => {
            let mut wanted = shapes | kinds::ROOMS;
            match utility {
                "component" => wanted |= NodeKind::Family.bit(),
                "support" | "load-point" | "load-line" | "load-area" => wanted |= kinds::STRUCTURE,
                _ => {}
            }
            if matches!(surface, Surface::World { .. }) && matches!(selected, [only] if snapshot.columns.get(only).is_some()) {
                wanted |= kinds::SOLIDS | kinds::PHASES;
            }
            Demand::of(wanted).with(ModelNode::Plan(storey.clone()))
        }
        Surface::Section { .. } => Demand::of(shapes),
        Surface::Sheet { sheet } => {
            let mut demand = Demand::sheet(sheet);
            demand.add(&Demand::of(if utility == "viewport" { kinds::LEVELS | kinds::VIEWS } else { kinds::LEVELS }));
            demand
        }
    }
}

/// 🎥️ The camera of the addressed 3D window when the one selected element is a column, whose base and top are dragged by the height the camera sees; none for every other gesture.
pub fn eye_of(ctx: &BimDispatchCtx, snapshot: &ModelSnapshot, inference: &semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference, selected: &[String]) -> Option<semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Eye> {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world;
    if ctx.window_kind != world::WINDOW_KIND_ID || !matches!(selected, [only] if snapshot.columns.get(only).is_some()) {
        return None;
    }
    let config = &ctx.world;
    let camera = if config.framed { config.camera } else { world::framing_camera(&world::visible_solids(snapshot, inference, config)) };
    let storey = world::world_storey(snapshot, &config.isolated_storey);
    let level = inference.storey_levels.get(&storey);
    let (position, target) = (world::to_plan(snapshot, &storey, level, camera.position), world::to_plan(snapshot, &storey, level, camera.target));
    let parallel = matches!(config.projection.kind.as_str(), "orthographic" | "axonometric");
    Some(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Eye {
        position,
        direction: parallel.then(|| std::array::from_fn(|axis| target[axis] - position[axis])),
        floor: level.map_or(0.0, |level| level.elevation),
    })
}

/// 🎚️ The mask of the snap kinds the app config switches off (the choices `snap.<kind>` of value `off`).
pub fn snaps_off(options: &[(String, String)]) -> u16 {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapKind;
    options.iter().filter(|(_, value)| value == "off").filter_map(|(key, _)| key.strip_prefix("snap.").and_then(SnapKind::of_key)).fold(0, |mask, kind| mask | kind.bit())
}

/// 🙈️ The hide and isolate lists of the addressed window; a window without them shows everything.
pub fn visibility_of<'a>(ctx: &'a BimDispatchCtx<'_>) -> (&'a [String], &'a [String]) {
    match ctx.window_kind.as_str() {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID => (&ctx.plan.hidden_elements, &ctx.plan.isolated_elements),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID => (&ctx.world.hidden_elements, &ctx.world.isolated_elements),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID => (&ctx.section.hidden_elements, &ctx.section.isolated_elements),
        _ => (&[], &[]),
    }
}

/// 👁️ The selected elements the addressed window shows: what it does not show is never moved, copied or deleted from it.
pub fn shown_selection(ctx: &BimDispatchCtx, snapshot: &ModelSnapshot) -> Vec<String> {
    semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::visible(snapshot, ctx, &ctx.selected)
}

/// 🙈️ Moves the selected elements and openings the addressed window does not show out of the selection, so that no command of that window reaches them.
pub fn conceal_hidden_selection(ctx: &mut BimDispatchCtx, snapshot: &ModelSnapshot) {
    if ctx.selected.is_empty() {
        return;
    }
    let (kept, concealed): (Vec<String>, Vec<String>) = {
        let sight = semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::sight(snapshot, ctx);
        ctx.selected.iter().cloned().partition(|id| sight(id))
    };
    ctx.selected = kept;
    ctx.concealed = concealed;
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
pub fn run_cursor(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, delta: Option<P>) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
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
        ctx.presence_out.push(BimPresenceMutation::Typed { engagement_input: line.to_string() });
    }
}

/// ➡️ The event a cancelled or completed gesture command carries without a pointer.
pub fn run_keyed(ctx: &mut BimDispatchCtx, doc: &ArtifactView<'_, ModelSnapshot>, event: ToolEvent) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    run(ctx, doc, |_| event, &Raw::default())
}
//#endregion 🔖️Run




