//! 🧭️ The gumball tool (design §5, §13): every viewport transform gesture is a `🔄️machine` statechart folded by the
//! tool-machine runner that yields ONE relative leaf (`drag-`/`rotate-`/`scale-transforms`) of the transform operators
//! the gesture composes into; the release commits it with the absolute splice rows that insert a missing operator as ONE
//! `ToolTransaction`. Tools are never history; the yielded leaf is, so editing it re-derives the operator on any base.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as protocol;

use semio_s_artifact_procedural_3d_editor_config::Generation3dConfigMutation;
use semio_s_artifact_procedural_3d_editor_selection::component_group;
use semio_s_artifact_procedural_3d_editor_selection::ComponentTarget;
use semio_s_artifact_procedural_3d_editor_selection::DOMAIN;
use semio_s_artifact_procedural_3d_mut_transforms::drag_transforms::drag_transforms;
use semio_s_artifact_procedural_3d_mut_transforms::rotate_transforms::rotate_transforms;
use semio_s_artifact_procedural_3d_mut_transforms::scale_transforms::scale_transforms;
use semio_s_artifact_procedural_3d_model::transforms::compose_scale;
use semio_s_artifact_procedural_3d_model::transforms::AxisAngle;
use semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue;
use semio_s_artifact_procedural_3d_mutations::Generation3dMutation;
use semio_s_artifact_procedural_3d_model::with_host;
use semio_s_artifact_procedural_3d_mutations::GraphEditor;

use semio_s_artifact_procedural_3d_model::{graph_instance_id, parse_graph_instance_id, parse_graph_port_id, widget_id, GraphTargetKind};
use semio_framework_value::DslValue;
use machine::Command;
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, Widget};
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin, InteractionWrite};
use semio_ui_locale::LocalizedLabel;
pub use semio_framework_tool_machine::GesturePhase;
use semio_framework_tool_machine::{drive_gesture, GestureTool, ToolAbortReason, ToolMachineRunner, ToolRefusal, ToolStep, ToolTransaction, ToolTransactionState, ToolYield};

impl From<GumballRefusal> for Fault {
    fn from(refusal: GumballRefusal) -> Self {
        let fault = Fault::new(FaultOrigin::App, FaultCode::new(refusal.code()), refusal.detail());
        match refusal {
            GumballRefusal::KindUnavailable(kind) | GumballRefusal::TransformUnavailable(kind) => fault.with_param("kind", kind),
            _ => fault,
        }
    }
}

/// 📢️ The localized notice of every gumball refusal code (design §20.12), the editor's declared fault-notice table: one
/// fixed sentence per code, `{kind}` filled from the fault's `kind` param; the English developer detail is never shown.
pub fn gumball_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 12]> = std::sync::LazyLock::new(|| {
        [
            ("generation3d.gumball.unknown-operation", LocalizedLabel::native("This transform is not available.", "Diese Transformation ist nicht verfügbar.")),
            ("generation3d.gumball.no-shape-source", LocalizedLabel::native("Select a node that produces a shape.", "Einen Knoten auswählen, der eine Form erzeugt.")),
            ("generation3d.gumball.kind-unavailable", LocalizedLabel::native("The node kind {kind} is not available here.", "Die Knotenart {kind} ist hier nicht verfügbar.")),
            ("generation3d.gumball.no-shape-output", LocalizedLabel::native("The selected output holds no shape.", "Die ausgewählte Ausgabe enthält keine Form.")),
            ("generation3d.gumball.list-output", LocalizedLabel::native("Take one shape out of the list before transforming it.", "Vor dem Transformieren eine einzelne Form aus der Liste entnehmen.")),
            ("generation3d.gumball.identifier-occupied", LocalizedLabel::native("Another node already uses the transform's name.", "Ein anderer Knoten verwendet bereits den Namen der Transformation.")),
            ("generation3d.gumball.transform-unavailable", LocalizedLabel::native("The transform {kind} is not available here.", "Die Transformation {kind} ist hier nicht verfügbar.")),
            ("generation3d.gumball.mesh-missing", LocalizedLabel::native("The selected mesh no longer exists.", "Das ausgewählte Netz existiert nicht mehr.")),
            ("generation3d.gumball.not-indexed-mesh", LocalizedLabel::native("Select one indexed mesh output; convert B-Rep geometry to a mesh first.", "Eine einzelne indizierte Netzausgabe auswählen; B-Rep-Geometrie zuerst in ein Netz umwandeln.")),
            ("generation3d.gumball.selection-changed", LocalizedLabel::native("The component selection changed during the transform.", "Die Komponentenauswahl hat sich während der Transformation geändert.")),
            ("generation3d.gumball.component-selection", LocalizedLabel::native("Select components of a single mesh.", "Komponenten eines einzelnen Netzes auswählen.")),
            ("generation3d.gumball.host-edit", LocalizedLabel::native("The transform could not be added to the graph.", "Die Transformation konnte dem Graphen nicht hinzugefügt werden.")),
        ]
    });
    &*NOTICES
}

pub fn selection_ids(ids: &[String], fallback: &[String]) -> Vec<String> {
    if ids.is_empty() { fallback.to_vec() } else { ids.to_vec() }
}

/// 🧷️ Accepts pinned components only while the same set continues through its transforms.
pub fn validate_component_gesture(snapshot: &FlowHostSnapshot, pinned: &[String], selected: &[String]) -> Result<(), Fault> {
    if pinned.is_empty() { return Ok(()); }
    let (origin, pinned_components) = component_group(pinned).map_err(GumballRefusal::ComponentSelection)?;
    let (target, components) = component_group(selected).map_err(GumballRefusal::ComponentSelection)?;
    if origin.granularity != target.granularity || origin.index != target.index || pinned_components != components {
        return Err(GumballRefusal::SelectionChanged.into());
    }
    let mut widget_id = target.widget;
    let origin_channel = origin.channel();
    let target_channel = target.channel();
    let mut channel = target_channel.as_ref();
    let mut visited = std::collections::BTreeSet::new();
    while visited.insert(widget_id) {
        if origin.widget == widget_id && origin_channel == channel { return Ok(()); }
        let Some(Widget::Neuron { neuron_kind, params, .. }) = snapshot.widgets.iter().find(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == widget_id) else { break };
        if !matches!(neuron_kind.as_str(), "brep.mesh.translateComponents" | "brep.mesh.rotateComponents" | "brep.mesh.scaleComponents") || channel != "meshOut" { break; }
        let text = |key| params.get(key).and_then(|value| value.as_dictionary()).and_then(|value| value.get("value")).and_then(|value| value.as_atom()).and_then(|value| value.as_str());
        if text("mode") != Some(target.granularity) || text("selection").and_then(|value| serde_json::from_str::<Vec<u32>>(value).ok()).as_ref() != Some(&components) { break; }
        let mut inputs = snapshot.synapses.iter().filter(|wire| wire.to == widget_id && wire.to_port == "mesh");
        let Some(source) = inputs.next() else { break };
        if inputs.next().is_some() { break; }
        widget_id = &source.from;
        channel = &source.from_port;
    }
    Err(GumballRefusal::SelectionChanged.into())
}

//#region 🛠️GumballTool
/// 🎬️ How one gumball gesture moves its operators — the parameters of the relative leaf it yields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GumballMotion {
    Translate([f64; 3]),
    Rotate(AxisAngle),
    Scale([f64; 3]),
}

impl GumballMotion {
    /// 🗺️ The operator family this motion composes into (`translate`, `rotate`, `scale`).
    pub fn operation(&self) -> &'static str {
        match self {
            Self::Translate(_) => "translate",
            Self::Rotate(_) => "rotate",
            Self::Scale(_) => "scale",
        }
    }

    /// 🎚️ Whether the motion is one a leaf admits and that moves: finite numbers, a non-zero axis, factors above zero, not
    /// the identity.
    pub fn moves(&self) -> bool {
        match self {
            Self::Translate(offset) => offset.iter().all(|value| value.is_finite()) && *offset != [0.0; 3],
            Self::Rotate(rotation) => rotation.axis.iter().chain([&rotation.angle]).all(|value| value.is_finite()) && rotation.axis != [0.0; 3] && rotation.angle != 0.0,
            Self::Scale(factors) => factors.iter().all(|value| value.is_finite() && *value > 0.0) && *factors != [1.0; 3],
        }
    }

    /// ➕️ This motion followed by `tick` as ONE net motion of the same family: offsets add, rotations compose, factors
    /// multiply; `None` across families or for an inadmissible composition.
    pub fn then(&self, tick: &Self) -> Option<Self> {
        match (self, tick) {
            (Self::Translate(offset), Self::Translate(next)) => Some(Self::Translate(std::array::from_fn(|axis| offset[axis] + next[axis]))),
            (Self::Rotate(rotation), Self::Rotate(next)) => rotation.then(*next).ok().map(Self::Rotate),
            (Self::Scale(factors), Self::Scale(next)) => compose_scale(*factors, *next).ok().map(Self::Scale),
            _ => None,
        }
    }

    /// 🧮️ The relative leaf this motion yields over the operator `targets`.
    pub fn leaf(&self, targets: Vec<String>) -> Generation3dMutation {
        match self {
            Self::Translate(offset) => drag_transforms(targets, *offset),
            Self::Rotate(rotation) => rotate_transforms(targets, rotation.axis, rotation.angle),
            Self::Scale(factors) => scale_transforms(targets, *factors),
        }
    }

    /// 🧬️ The motion a relative leaf states — how an open gesture recovers its accumulated motion.
    pub fn of_leaf(leaf: &Generation3dMutation) -> Option<Self> {
        match leaf {
            Generation3dMutation::DragTransforms(leaf) => Some(Self::Translate([leaf.dx, leaf.dy, leaf.dz])),
            Generation3dMutation::RotateTransforms(leaf) => Some(Self::Rotate(AxisAngle { axis: [leaf.ax, leaf.ay, leaf.az], angle: leaf.angle })),
            Generation3dMutation::ScaleTransforms(leaf) => Some(Self::Scale([leaf.sx, leaf.sy, leaf.sz])),
            _ => None,
        }
    }
}

/// 📼️ One gumball tick the tool yields: the operator ids the motion composes into and the motion.
#[derive(Clone, Debug, PartialEq)]
pub struct GumballRecord {
    pub targets: Vec<String>,
    pub motion: GumballMotion,
}

impl GumballRecord {
    fn moves(&self) -> bool {
        !self.targets.is_empty() && self.motion.moves()
    }

    /// 🔬️ The record a relative leaf states — how a resumed gesture recovers the stream it accumulated.
    fn of_leaf(leaf: &Generation3dMutation) -> Option<Self> {
        let targets = match leaf {
            Generation3dMutation::DragTransforms(leaf) => &leaf.targets,
            Generation3dMutation::RotateTransforms(leaf) => &leaf.targets,
            Generation3dMutation::ScaleTransforms(leaf) => &leaf.targets,
            _ => return None,
        };
        Some(Self { targets: targets.clone(), motion: GumballMotion::of_leaf(leaf)? })
    }
}

/// 🧰️ The gumball tool's context: the one record a streamed gesture has accumulated so far (`None` at rest) — tool state,
/// never history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GumballToolContext {
    pub stream: Option<GumballRecord>,
}

/// 🔑️ The transaction key of a gesture's relative leaf — every tick upserts it, so an open transaction holds ONE net leaf.
pub const GENERATION3D_GUMBALL_LEAF_KEY: &str = "transform";

fn gumball_tool_context(input: GumballToolContext) -> GumballToolContext {
    input
}

fn record_moves(_context: &GumballToolContext, event: Option<&gumball_tool::Event>) -> bool {
    matches!(event, Some(gumball_tool::Event::Once(record) | gumball_tool::Event::Stream(record) | gumball_tool::Event::Finish(record)) if record.moves())
}

fn yield_once(_context: &mut GumballToolContext, event: Option<&gumball_tool::Event>, sink: &mut Vec<Command<gumball_tool::GumballTool>>) {
    let Some(gumball_tool::Event::Once(record) | gumball_tool::Event::Finish(record)) = event else { return };
    sink.push(Command::Effect(ToolYield::upsert(GENERATION3D_GUMBALL_LEAF_KEY, record.motion.leaf(record.targets.clone()))));
    sink.push(Command::Effect(ToolYield::Commit));
}

fn begin_stream(context: &mut GumballToolContext, event: Option<&gumball_tool::Event>, sink: &mut Vec<Command<gumball_tool::GumballTool>>) {
    let Some(gumball_tool::Event::Stream(record)) = event else { return };
    sink.push(Command::Effect(ToolYield::upsert(GENERATION3D_GUMBALL_LEAF_KEY, record.motion.leaf(record.targets.clone()))));
    context.stream = Some(record.clone());
}

fn continue_stream(context: &mut GumballToolContext, event: Option<&gumball_tool::Event>, sink: &mut Vec<Command<gumball_tool::GumballTool>>) {
    let (Some(gumball_tool::Event::Stream(tick)), Some(stream)) = (event, context.stream.as_mut()) else { return };
    if let Some(motion) = (stream.targets == tick.targets).then(|| stream.motion.then(&tick.motion)).flatten() {
        stream.motion = motion;
    }
    sink.push(Command::Effect(ToolYield::upsert(GENERATION3D_GUMBALL_LEAF_KEY, stream.motion.leaf(stream.targets.clone()))));
}

fn finish_stream(context: &mut GumballToolContext, event: Option<&gumball_tool::Event>, sink: &mut Vec<Command<gumball_tool::GumballTool>>) {
    let Some(mut stream) = context.stream.take() else { return };
    if let Some(gumball_tool::Event::Finish(tick)) = event {
        if let Some(motion) = (stream.targets == tick.targets).then(|| stream.motion.then(&tick.motion)).flatten() {
            stream.motion = motion;
        }
    }
    sink.push(Command::Effect(if stream.moves() { ToolYield::upsert(GENERATION3D_GUMBALL_LEAF_KEY, stream.motion.leaf(stream.targets)) } else { ToolYield::retract(GENERATION3D_GUMBALL_LEAF_KEY) }));
    sink.push(Command::Effect(ToolYield::Commit));
}

fn cancel_stream(context: &mut GumballToolContext, _event: Option<&gumball_tool::Event>, sink: &mut Vec<Command<gumball_tool::GumballTool>>) {
    context.stream = None;
    sink.push(Command::Effect(ToolYield::Abort));
}

machine::statechart! {
    machine gumball_tool {
        context: GumballToolContext;
        event Event { Once(GumballRecord), Stream(GumballRecord), Finish(GumballRecord), Cancel }
        input: GumballToolContext;
        output: ();
        effect: ToolYield<Generation3dMutation>;
        context_from_input: gumball_tool_context;
        initial: idle;
        state idle {
            on Once if record_moves => idle do yield_once;
            on Finish if record_moves => idle do yield_once;
            on Stream if record_moves => streaming do begin_stream;
        }
        state streaming {
            on Stream => streaming do continue_stream;
            on Finish => idle do finish_stream;
            on Cancel => idle do cancel_stream;
        }
    }
}

/// 🏠️ The gumball tool's host: its chart declares no timer, no invoke and no foreign effect, so every duty is empty.
pub struct GumballToolHost;

impl machine::Host<gumball_tool::GumballTool> for GumballToolHost {
    fn execute_effect(&mut self, _actor: machine::ActorId, _effect: ToolYield<Generation3dMutation>) {}
    fn schedule(&mut self, _actor: machine::ActorId, _timer: machine::TimerId, _delay_ms: u64) {}
    fn cancel_timer(&mut self, _actor: machine::ActorId, _timer: machine::TimerId) {}
    fn start_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn cancel_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn now_ms(&self) -> u64 {
        semio_framework_job::default_now_ms().unwrap_or(0)
    }
}

/// 💾️ One window's open gumball gesture between dispatches — ephemeral local tool state the app instance retains, never
/// history: the statechart configuration, the verb, the admission, the document revision it opened on, its open transaction
/// (ONE net relative leaf) and the selection it transforms. The splice that inserts a missing operator is re-derived from
/// the selection on the committed base at the release and for every preview, so the open transaction never holds a
/// structural row.
#[derive(Clone, Debug, PartialEq,semio_framework_value::RetireOwned)]
pub struct GumballGesture {
    states: Vec<String>,
    verb: String,
    authoring_seed: String,
    base_revision: String,
    transaction: protocol::TransactionRef,
    entries: Vec<(String, Generation3dMutation)>,
    ids: Vec<String>,
}

impl GumballGesture {
    /// 🔁️ Whether a dispatch of `verb` in `phase` on `base_revision` continues this gesture — exactly the rule
    /// [`drive_gesture`] applies, read before the drive so the splice is derived from the selection the gesture transforms.
    fn continues(&self, verb: &str, phase: GesturePhase, base_revision: &str) -> bool {
        self.verb == verb && self.base_revision == base_revision && !matches!(phase, GesturePhase::Once | GesturePhase::Abort(_))
    }

    /// 🥅️ The gesture's ONE net relative leaf.
    fn leaf(&self) -> Option<&Generation3dMutation> {
        self.entries.iter().find(|(key, _)| key == GENERATION3D_GUMBALL_LEAF_KEY).map(|(_, leaf)| leaf)
    }
}

/// 🎫️ One gumball tick handed to the tool: the selection it transforms (kept by the gesture it opens) and its record.
pub struct GumballTick {
    pub ids: Vec<String>,
    pub record: GumballRecord,
}

/// 🤖️ One window's gumball tool for ONE dispatch on the shared streamed-gesture runner ([`drive_gesture`]), a
/// `🛠️tool-machine` runner scoped `<appId>#<verb>`.
pub struct Generation3dGumballTool {
    runner: ToolMachineRunner<gumball_tool::GumballTool, GumballToolHost>,
    verb: String,
    authoring_seed: String,
    base_revision: String,
    ids: Vec<String>,
}

impl GestureTool for Generation3dGumballTool {
    type Gesture = GumballGesture;
    type Tick = GumballTick;
    type Mutation = Generation3dMutation;

    fn start(verb: &str, authoring_seed: &str, base_revision: &str) -> Result<Self, ToolRefusal> {
        let runner = ToolMachineRunner::start(format!("{}#{verb}", semio_s_artifact_procedural_3d_model::GENERATION3D_EDITOR_APP_ID), protocol::ActorId(authoring_seed.into()), GumballToolContext::default(), GumballToolHost)?;
        Ok(Self { runner, verb: verb.to_string(), authoring_seed: authoring_seed.to_string(), base_revision: base_revision.to_string(), ids: Vec::new() })
    }

    fn resume(gesture: &GumballGesture) -> Result<Self, ToolRefusal> {
        let stream = gesture.leaf().and_then(GumballRecord::of_leaf);
        let persisted = machine::PersistedSnapshot { version: 1, fingerprint: <gumball_tool::GumballTool as machine::Machine>::definition().fingerprint, states: gesture.states.clone(), history: Vec::new(), done: false };
        let snapshot = machine::restore::<gumball_tool::GumballTool, machine::NoMigrations>(&persisted, GumballToolContext { stream }, &[]).map_err(|_| ToolRefusal::Closed)?;
        let transaction = ToolTransaction::resume(gesture.transaction.clone(), gesture.entries.clone());
        let runner = ToolMachineRunner::resume(format!("{}#{}", semio_s_artifact_procedural_3d_model::GENERATION3D_EDITOR_APP_ID, gesture.verb), protocol::ActorId(gesture.authoring_seed.as_str().into()), GumballToolContext::default(), snapshot, Some(transaction), GumballToolHost)?;
        Ok(Self { runner, verb: gesture.verb.clone(), authoring_seed: gesture.authoring_seed.clone(), base_revision: gesture.base_revision.clone(), ids: gesture.ids.clone() })
    }

    fn verb(&self) -> &str {
        &self.verb
    }

    fn base_revision(&self) -> &str {
        &self.base_revision
    }

    fn abort(&mut self, reason: ToolAbortReason) {
        self.runner.abort(reason);
    }

    fn send(&mut self, phase: GesturePhase, tick: Option<GumballTick>) -> Result<ToolStep<Generation3dMutation>, ToolRefusal> {
        let event = match (phase, tick) {
            (GesturePhase::Abort(_), _) => gumball_tool::Event::Cancel,
            (_, None) => return Ok(ToolStep::Idle),
            (phase, Some(tick)) => {
                if self.runner.at_rest() {
                    self.ids = tick.ids;
                }
                match phase {
                    GesturePhase::Stream => gumball_tool::Event::Stream(tick.record),
                    GesturePhase::Commit if !self.runner.at_rest() => gumball_tool::Event::Finish(tick.record),
                    _ => gumball_tool::Event::Once(tick.record),
                }
            }
        };
        self.runner.send(event, semio_framework_tool_machine::authoring_clock(0))
    }

    fn persist(self) -> Option<GumballGesture> {
        let (snapshot, transaction) = self.runner.into_parts();
        let transaction = transaction.filter(|transaction| transaction.state() == ToolTransactionState::Open)?;
        Some(GumballGesture {
            states: machine::persist(&snapshot).states,
            verb: self.verb,
            authoring_seed: self.authoring_seed,
            base_revision: self.base_revision,
            transaction: transaction.reference().clone(),
            entries: transaction.entries().to_vec(),
            ids: self.ids,
        })
    }
}

/// 📨️ One dispatch of a gumball verb: the verb, the selection (shape instance ids or mesh component ids) it transforms,
/// the tick's motion, its phase, and the admission it runs under.
pub struct GumballDispatch<'a> {
    pub verb: &'static str,
    pub window: &'a str,
    pub ids: Vec<String>,
    pub motion: GumballMotion,
    pub phase: GesturePhase,
    pub authoring_seed: &'a str,
    pub base_revision: [u8; 32],
}

/// 🗂️ Every window's open gumball gesture of one app instance, and a revision that moves whenever what the previews fold
/// in changes (a gesture opens, ticks, commits or aborts).
pub struct GumballGestures {
    open:std::mem::ManuallyDrop<Option<semio_framework_artifact_flow_flow::OrderedMap<GumballGesture>>>,
    revision:u64,
    retirement:semio_framework_value::retained_clone::RetainedCloneClose,
    closing:bool,
}
impl Default for GumballGestures{fn default()->Self{Self{open:std::mem::ManuallyDrop::new(Some(Default::default())),revision:0,retirement:Default::default(),closing:false}}}

/// 🧲️ The selection a gumball gesture carries onto the operators it transforms: the `graph` nodes and, for a
/// mesh-component selection, the components re-addressed onto the component operator (`granularity`, ids). The commit
/// lands it as replacing interaction writes; an open gesture's previews paint it without touching the interaction store.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GumballSelection {
    pub nodes: Vec<String>,
    pub components: Option<(String, Vec<String>)>,
}

impl GumballSelection {
    /// ✍️ The replacing interaction writes the commit lands.
    pub fn writes(&self) -> Vec<InteractionWrite> {
        let mut writes = vec![InteractionWrite::replace("graph", "node", self.nodes.iter().map(|id| GraphTargetKind::Node.target(id)))];
        if let Some((granularity, components)) = &self.components {
            writes.push(InteractionWrite::replace(DOMAIN, granularity, components.iter().cloned()));
        }
        writes
    }
}

/// 🔭️ What every open gesture shows on one base: the rows a derived view folds in (each gesture's splice, then its ONE
/// net relative leaf) and the selections those rows carry the gestures' marks onto — a preview, never history.
#[derive(Default)]
pub struct GumballPreview {
    pub rows: Vec<Generation3dMutation>,
    pub selections: Vec<GumballSelection>,
}

/// 🎛️ The channels a component gesture sets on the component operator: its granularity, its component set and — for a
/// turn or a scaling — the selection pivot.
pub fn component_gesture_inputs(mode: &str, components: &[u32], operation: &str) -> Vec<(&'static str, WidgetInputValue)> {
    let mut inputs = vec![("mode", WidgetInputValue::Text(mode.into())), ("selection", WidgetInputValue::Text(serde_json::to_string(components).unwrap_or_default()))];
    if operation != "translate" {
        inputs.push(("pivot", WidgetInputValue::Text("selection".into())));
    }
    inputs
}

/// 🧩️ What one gumball selection needs on `host_snapshot`: the absolute splice rows that insert every missing transform
/// operator with its DEFAULT params, then one `change-widget-input` per channel the gesture sets on an inserted operator
/// (design §19.4: a component operator's mode, components and pivot, every transform's identity), the operator ids the
/// motion composes into, and the selection that follows the gesture onto them. A mesh-component selection splices ONE
/// component operator for the whole component set; an operator that exists already gets no input row.
pub fn gumball_splice(host_snapshot: &FlowHostSnapshot, ids: &[String], operation: &str) -> Result<(Vec<Generation3dMutation>, Vec<String>, GumballSelection), Fault> {
    with_host(host_snapshot, |host| {
        let mut editor = GraphEditor::new(host);
        let (targets, selection, mut wanted) = if ids.iter().any(|id| ComponentTarget::parse(id).is_some()) {
            let (id, mode, components) = ensure_component_node(&mut editor, ids, operation)?;
            let wanted = component_gesture_inputs(&mode, &components, operation);
            let instance = graph_instance_id(&id, "meshOut", false, 0);
            let addressed = components.iter().map(|component| format!("{instance}.{mode}.{component}")).collect();
            (vec![id.clone()], GumballSelection { nodes: vec![id], components: Some((mode, addressed)) }, wanted)
        } else {
            let mut targets: Vec<String> = Vec::new();
            for id in ids {
                let next = ensure_gumball_node(&mut editor, id, operation)?;
                if !targets.contains(&next) {
                    targets.push(next);
                }
            }
            (targets.clone(), GumballSelection { nodes: targets, components: None }, Vec::new())
        };
        wanted.extend(gumball_identity(operation));
        let mut inputs = Vec::new();
        for target in &targets {
            if host_snapshot.widgets.iter().any(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == target.as_str()) {
                continue;
            }
            if let Some(record) = editor.snapshot().widgets.iter().find(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == target.as_str()) {
                inputs.extend(record_input_leaves(record, &wanted));
            }
        }
        let mut rows = editor.finish();
        rows.extend(inputs);
        Ok((rows, targets, selection))
    }).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("generation3d.flow-host.retire-refused"), error.to_string()))?
}

fn retire_rows(rows: Vec<Generation3dMutation>) {
    for row in rows {
        row.retire_cold();
    }
}

impl GumballGestures {
    /// 🔎️ Whether no window holds an open gesture.
    pub fn is_empty(&self) -> bool {
        self.open.as_ref().is_none_or(|map|map.is_empty())
    }

    /// 🔢️ Moves whenever what the previews fold in changes.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// 🧯️ Host abort of `window`'s open gesture: its transaction vanishes with zero trace. Answers whether one was open.
    pub fn abort(&mut self, window: &str, _reason: ToolAbortReason) -> bool {
        if self.closing{return false}
        let dropped=self.remove_gesture(window);
        if dropped {
            self.revision = self.revision.wrapping_add(1);
        }
        dropped
    }

    /// 👁️ What a derived view folds onto `host_snapshot` to show every open gesture: each gesture's splice re-derived on
    /// that base, then its ONE net relative leaf, and the selection the gesture carries onto its operators — a preview,
    /// never history and never the interaction store.
    pub fn provisional(&self, host_snapshot: &FlowHostSnapshot) -> GumballPreview {
        let mut preview = GumballPreview::default();
        let Some(open)=self.open.as_ref()else{return preview};
        for gesture in open.values() {
            let Some(motion) = gesture.leaf().and_then(GumballMotion::of_leaf) else { continue };
            let Ok((splice, targets, selection)) = gumball_splice(host_snapshot, &gesture.ids, motion.operation()) else { continue };
            preview.rows.extend(splice);
            preview.rows.push(motion.leaf(targets));
            preview.selections.push(selection);
        }
        preview
    }

    /// 🛠️ Drives `request.window`'s gumball tool through ONE dispatch on the shared streamed-gesture runner
    /// ([`drive_gesture`]): `Once` commits the motion as one transaction; `Stream` upserts it into the window's open
    /// transaction, which the app instance retains and every preview folds in; `Commit` folds the tail in and commits the
    /// whole gesture as ONE edit (the splice rows re-derived on the committed base, then the net relative leaf, every row
    /// stamped with the transaction); `Abort` drops the open gesture with zero trace. An open gesture another verb or a
    /// one-shot interrupts is aborted `captureLost`; one whose document moved under it is aborted `baseMoved`; a selection
    /// the base no longer splices drops the gesture and refuses with the gumball's named code; a refused start or tick
    /// raises its tool-transaction fault and changes nothing.
    pub fn dispatch(&mut self, request: GumballDispatch<'_>, host_snapshot: &FlowHostSnapshot) -> Result<Emit<Generation3dMutation, Generation3dConfigMutation>, Fault> {
        if let GesturePhase::Abort(reason) = request.phase {
            self.abort(request.window, reason);
            return Ok(Emit::default());
        }
        let base_revision: String = request.base_revision.iter().map(|byte| format!("{byte:02x}")).collect();
        let ids = match self.live().get(request.window).filter(|gesture| gesture.continues(request.verb, request.phase, &base_revision)) {
            Some(gesture) => gesture.ids.clone(),
            None => request.ids,
        };
        let (splice, targets, selection) = match gumball_splice(host_snapshot, &ids, request.motion.operation()) {
            Ok(parts) => parts,
            Err(fault) => {
                self.abort(request.window, ToolAbortReason::Tool);
                return Err(fault);
            }
        };
        let tick = GumballTick { ids, record: GumballRecord { targets, motion: request.motion } };
        let drive = match drive_gesture::<Generation3dGumballTool>(self.live().get(request.window), request.verb, request.phase, Some(tick), request.authoring_seed, &base_revision) {
            Ok(drive) => drive,
            Err(refusal) => {
                retire_rows(splice);
                return Err(Fault::new(FaultOrigin::App, refusal.code(), "the gumball tool refused the dispatch"));
            }
        };
        if let Some(next) = drive.next {
            match next {
                Some(gesture)=>self.replace_gesture(request.window.to_string(),gesture),
                None=>{self.remove_gesture(request.window);},
            }
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(match drive.committed {
            Some((transaction, leaves)) => {
                let rows: Vec<Generation3dMutation> = splice.into_iter().chain(leaves).collect();
                let emit = if request.authoring_seed.is_empty() { Emit::mutations(rows) } else { Emit::commit_transaction(transaction, rows) };
                Emit { interaction_writes: selection.writes(), ..emit }
            }
            None => {
                retire_rows(splice);
                Emit::default()
            }
        })
    }
}

/// 🎯️ The selection a gumball dispatch transforms: in component mode the component selection, pinned to the set the
/// gesture started on (`validate_component_gesture`); otherwise the explicit ids, else the `graph` selection.
pub fn gumball_ids(snapshot: &FlowHostSnapshot, explicit: &[String], components: Option<&[String]>, graph: &[String]) -> Result<Vec<String>, Fault> {
    match components {
        Some(selected) => {
            validate_component_gesture(snapshot, explicit, selected)?;
            Ok(selected.to_vec())
        }
        None if !explicit.is_empty() => Ok(explicit.to_vec()),
        None => graph.iter().map(|target| graph_gumball_instance(snapshot, target).map_err(Into::into)).collect(),
    }
}

fn graph_gumball_instance(snapshot: &FlowHostSnapshot, target: &str) -> Result<String, GumballRefusal> {
    match GraphTargetKind::parse(target) {
        Some((GraphTargetKind::Handle, id)) => {
            let port = parse_graph_port_id(id).ok_or(GumballRefusal::NoShapeOutput)?;
            Ok(graph_instance_id(port.widget, &port.channel, port.input, 0))
        }
        Some((GraphTargetKind::Node, id)) => {
            let kind = source_neuron_kind(snapshot, id).ok_or(GumballRefusal::NoShapeSource)?;
            let infos = semio_os_flow::flow_neuron_kind_infos_ref();
            let info = infos.get().get(kind).ok_or_else(|| GumballRefusal::KindUnavailable(kind.into()))?;
            let output = info.outputs.iter().find(|port| port.value_types.iter().any(|kind| kind == "mesh" || kind == "geometry")).ok_or(GumballRefusal::NoShapeOutput)?;
            Ok(graph_instance_id(id, &output.name, false, 0))
        }
        _ => Err(GumballRefusal::NoShapeSource),
    }
}

fn source_neuron_kind<'a>(snapshot: &'a FlowHostSnapshot, widget: &str) -> Option<&'a str> {
    snapshot.widgets.iter().find_map(|value| match value {
        Widget::Neuron { id, neuron_kind, .. } if id == widget => Some(neuron_kind.as_str()),
        _ => None,
    })
}

/// 🕹️ ONE one-shot gumball transaction of `ids` — the entry a view without a retained instance (the marks-free handler)
/// takes; a view without command authority publishes the rows plainly.
pub fn gumball_once(verb: &'static str, ids: Vec<String>, motion: GumballMotion, doc: &semio_plugin::ArtifactView<'_, semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot>) -> Result<Emit<Generation3dMutation, Generation3dConfigMutation>, Fault> {
    if ids.is_empty() {
        return Ok(Emit::default());
    }
    let (authoring_seed, base_revision) = doc.operation().map(|operation| (operation.authoring_seed.clone(), operation.canonical_base_revision)).unwrap_or_default();
    GumballGestures::default().dispatch(GumballDispatch { verb, window: "", ids, motion, phase: GesturePhase::Once, authoring_seed: &authoring_seed, base_revision }, &doc.snapshot.host_snapshot)
}
//#endregion 🛠️GumballTool

/// 🪡️ Splices an adjustable component transform with its DEFAULT params (the gesture's channels follow as
/// `change-widget-input` leaves, [`gumball_splice`]) and reuses it only for its own component set.
pub fn ensure_component_node(editor: &mut GraphEditor<'_>, ids: &[String], operation: &str) -> Result<(String, String, Vec<u32>), GumballRefusal> {
    let (target, components) = component_group(ids).map_err(GumballRefusal::ComponentSelection)?;
    let channel = target.channel();
    if !matches!(operation, "translate" | "rotate" | "scale") { return Err(GumballRefusal::UnknownOperation); }
    if target.index != 0 { return Err(GumballRefusal::ListOutput); }
    let kind = editor.snapshot().widgets.iter().find_map(|widget| match widget {
        Widget::Neuron { id, neuron_kind, .. } if id == target.widget => Some(neuron_kind.clone()),
        _ => None,
    }).ok_or(GumballRefusal::MeshMissing)?;
    let infos = semio_os_flow::flow_neuron_kind_infos_ref();
    let source = infos.get().get(&kind).ok_or_else(|| GumballRefusal::KindUnavailable(kind.clone()))?;
    if !source.outputs.iter().any(|port| port.name == channel.as_ref() && !port.cardinality.is_collection() && port.value_types.iter().any(|kind| kind == "mesh")) {
        return Err(GumballRefusal::NotIndexedMesh);
    }
    let next_kind = format!("brep.mesh.{operation}Components");
    let selection = serde_json::to_string(&components).map_err(|error| GumballRefusal::ComponentSelection(error.to_string()))?;
    let current = crate::gumball_widget_json(editor.host(), target.widget);
    let params = current.as_ref().and_then(|value| value.get("params"));
    let parameter = |name| params.and_then(|value| value.get(name)).and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_str);
    let inputs = editor.snapshot().synapses.iter().filter(|wire| wire.to == target.widget).collect::<Vec<_>>();
    if kind == next_kind && parameter("mode") == Some(target.granularity) && parameter("selection") == Some(selection.as_str()) && (operation == "translate" || parameter("pivot") == Some("selection")) && inputs.len() == 1 && inputs[0].to_port == "mesh" {
        return Ok((target.widget.into(), target.granularity.into(), components));
    }
    let output = infos.get().get(&next_kind).and_then(|info| info.outputs.first()).ok_or_else(|| GumballRefusal::TransformUnavailable(next_kind.clone()))?;
    let base = format!("{}__{operation}Components", target.widget);
    let mut id = base.clone();
    let mut suffix = 2;
    while editor.snapshot().widgets.iter().any(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == id) { id = format!("{base}_{suffix}"); suffix += 1; }
    let (x, y) = editor.snapshot().layout.get(target.widget).map_or((0.0, 0.0), |layout| (layout.x, layout.y));
    editor.add_widget_json(&serde_json::json!({"kind":"neuron","id":id,"neuronKind":next_kind}).to_string(), x + 220.0, y).map_err(GumballRefusal::HostEdit)?;
    editor.insert_between(target.widget, channel.as_ref(), &id, "mesh", &output.name).map_err(GumballRefusal::HostEdit)?;
    editor.set_preview(&id, true);
    editor.set_preview(target.widget, false);
    Ok((id, target.granularity.into(), components))
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔖️GumballTransforms





/// 🚫️ Why a gumball refuses its selection — each a NAMED fault code `generation3d.gumball.*` that a shell localizes; the
/// English [`GumballRefusal::detail`] is only the developer detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GumballRefusal {
    UnknownOperation,
    NoShapeSource,
    KindUnavailable(String),
    NoShapeOutput,
    ListOutput,
    IdentifierOccupied,
    TransformUnavailable(String),
    MeshMissing,
    NotIndexedMesh,
    SelectionChanged,
    ComponentSelection(String),
    HostEdit(String),
}

impl GumballRefusal {
    /// 🏷️ The named fault code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownOperation => "generation3d.gumball.unknown-operation",
            Self::NoShapeSource => "generation3d.gumball.no-shape-source",
            Self::KindUnavailable(_) => "generation3d.gumball.kind-unavailable",
            Self::NoShapeOutput => "generation3d.gumball.no-shape-output",
            Self::ListOutput => "generation3d.gumball.list-output",
            Self::IdentifierOccupied => "generation3d.gumball.identifier-occupied",
            Self::TransformUnavailable(_) => "generation3d.gumball.transform-unavailable",
            Self::MeshMissing => "generation3d.gumball.mesh-missing",
            Self::NotIndexedMesh => "generation3d.gumball.not-indexed-mesh",
            Self::SelectionChanged => "generation3d.gumball.selection-changed",
            Self::ComponentSelection(_) => "generation3d.gumball.component-selection",
            Self::HostEdit(_) => "generation3d.gumball.host-edit",
        }
    }

    /// 🧑‍💻️ The English developer detail of the refusal.
    pub fn detail(&self) -> String {
        match self {
            Self::UnknownOperation => "unknown transform operation".into(),
            Self::NoShapeSource => "select a shape-producing widget".into(),
            Self::KindUnavailable(kind) => format!("widget kind {kind} is unavailable"),
            Self::NoShapeOutput => "the selected output does not contain a shape".into(),
            Self::ListOutput => "extract a single shape from the list before transforming it".into(),
            Self::IdentifierOccupied => "the generated transform identifier is already occupied".into(),
            Self::TransformUnavailable(kind) => format!("transform {kind} is unavailable"),
            Self::MeshMissing => "the selected mesh no longer exists".into(),
            Self::NotIndexedMesh => "select a single indexed mesh output; convert B-Rep geometry to a mesh first".into(),
            Self::SelectionChanged => "the component selection changed during the transform".into(),
            Self::ComponentSelection(detail) | Self::HostEdit(detail) => detail.clone(),
        }
    }
}


/// 🎚️ The literals a gumball composes from on an operator it inserts: a translate's zero offset, a rotate's zero turn about
/// +z, a scale's unit factors — the inserted record holds its kind's declared defaults (design §20.9), which need not be the
/// identity, so the gesture's relative leaf only composes correctly after these land.
pub fn gumball_identity(operation: &str) -> Vec<(&'static str, semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue)> {
    use semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue;
    match operation {
        "translate" => vec![("offset", WidgetInputValue::Vector([0.0; 3]))],
        "rotate" => vec![("axis", WidgetInputValue::Vector([0.0, 0.0, 1.0])), ("angle", WidgetInputValue::Number(0.0))],
        "scale" => vec![("factor", WidgetInputValue::Vector([1.0; 3]))],
        _ => Vec::new(),
    }
}

/// 🧾️ The `change-widget-input` leaves an inserted operator's record needs to hold `wanted` (design §19.4): one per wanted
/// channel the record holds with another literal, typed like the record's own literal (a point stays a point); a channel
/// the record does not hold is not one of its inputs and is skipped.
pub fn record_input_leaves(record: &Widget, wanted: &[(&str, semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue)]) -> Vec<semio_s_artifact_procedural_3d_mutations::Generation3dMutation> {
    use semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::change_widget_input;
    use semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue;
    let Widget::Neuron { id, params, .. } = record else { return Vec::new() };
    wanted
        .iter()
        .filter_map(|(channel, value)| {
            let stored = WidgetInputValue::of_neural_value(params.get(channel)?)?;
            let typed = match (value, &stored) {
                (WidgetInputValue::Point(axes) | WidgetInputValue::Vector(axes), WidgetInputValue::Point(_)) => WidgetInputValue::Point(*axes),
                (WidgetInputValue::Point(axes) | WidgetInputValue::Vector(axes), WidgetInputValue::Vector(_)) => WidgetInputValue::Vector(*axes),
                (value, stored) if value.schema() == stored.schema() => value.clone(),
                _ => return None,
            };
            (typed != stored).then(|| change_widget_input(id.clone(), *channel, typed))
        })
        .collect()
}
//#endregion 🔖️GumballTransforms

/// 🧭️ Maps a gumball drag operation to the flow-graph transform neuron kind that persists it.
pub fn gumball_xform_kind(operation: &str) -> &'static str {
    match operation {
        "rotate" => "brep.xform.rotate",
        "scale" => "brep.xform.scale",
        _ => "brep.xform.translate",
    }
}

/// 🪪️ Deterministic id for the transform neuron generated by dragging `source_id`'s gumball for `operation`.
pub fn gumball_widget_id(source_id: &str, operation: &str) -> String {
    format!("{source_id}__gumball_{operation}")
}

/// 🔀️ Finds (or splices in) the transform neuron that persists `selected_id`'s gumball drag for
/// `operation` into the flow graph, rewiring downstream consumers so the transformed geometry is what
/// actually evaluates and exports.
pub fn ensure_gumball_node(editor: &mut GraphEditor<'_>, selected_id: &str, operation: &str) -> Result<String, GumballRefusal> {
    if !matches!(operation, "translate" | "rotate" | "scale") { return Err(GumballRefusal::UnknownOperation); }
    let address = gumball_output_address(selected_id, || editor.snapshot().widgets.iter().any(|widget| widget_id(widget) == selected_id))?;
    let (selected_id, selected_port) = address.as_ref().map_or((selected_id, None), |port| (port.widget, Some(port.channel.as_ref())));
    let infos = semio_os_flow::flow_neuron_kind_infos_ref();
    let source_kind = source_neuron_kind(editor.snapshot(), selected_id).ok_or(GumballRefusal::NoShapeSource)?;
    let source_info = infos.get().get(source_kind).ok_or_else(|| GumballRefusal::KindUnavailable(source_kind.into()))?;
    let source_port = source_info.outputs.iter().find(|port| selected_port.is_none_or(|selected| port.name == selected) && port.value_types.iter().any(|kind| kind == "mesh" || kind == "geometry")).ok_or(GumballRefusal::NoShapeOutput)?;
    let mesh = source_port.value_types.iter().any(|kind| kind == "mesh");
    let transform_kind = if mesh { format!("brep.mesh.{operation}") } else { gumball_xform_kind(operation).to_string() };
    if source_port.cardinality.is_collection() { return Err(GumballRefusal::ListOutput); }
    let own_suffix = format!("__gumball_{operation}");
    if selected_id.ends_with(&own_suffix) && source_kind == transform_kind { return Ok(selected_id.to_string()); }
    let transform_id = gumball_widget_id(selected_id, operation);
    if let Some(widget) = editor.snapshot().widgets.iter().find(|widget| widget_id(widget) == transform_id) {
        if matches!(widget, Widget::Neuron { neuron_kind, .. } if neuron_kind == &transform_kind) && editor.snapshot().synapses.iter().any(|wire| wire.from == selected_id && wire.from_port == source_port.name && wire.to == transform_id) { return Ok(transform_id); }
        return Err(GumballRefusal::IdentifierOccupied);
    }
    let transform_output = infos.get().get(&transform_kind).and_then(|info| info.outputs.first()).ok_or_else(|| GumballRefusal::TransformUnavailable(transform_kind.clone()))?;
    let (source_x, source_y) = editor.snapshot().layout.get(selected_id).map_or((0.0, 0.0), |layout| (layout.x, layout.y));
    let descriptor = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::object([
        ("kind".to_string(), semio_framework_value::DslValue::String("neuron".into())),
        ("id".to_string(), semio_framework_value::DslValue::String(transform_id.clone())),
        ("neuronKind".to_string(), semio_framework_value::DslValue::String(transform_kind)),
    ]));
    editor.add_widget_json(&descriptor, source_x + 220.0, source_y).map_err(GumballRefusal::HostEdit)?;
    editor.insert_between(selected_id, &source_port.name, &transform_id, if mesh { "mesh" } else { "geometry" }, &transform_output.name).map_err(GumballRefusal::HostEdit)?;
    editor.set_preview(&transform_id, true);
    editor.set_preview(selected_id, false);
    Ok(transform_id)
}

fn gumball_output_address(id: &str, is_bare_widget: impl FnOnce() -> bool) -> Result<Option<semio_s_artifact_procedural_3d_model::GraphPortAddress<'_>>, GumballRefusal> {
    let port = parse_graph_instance_id(id).map(|address| address.port)
        .or_else(|| if is_bare_widget() { None } else { parse_graph_port_id(id) });
    if port.as_ref().is_some_and(|port| port.input) { return Err(GumballRefusal::NoShapeOutput); }
    Ok(port)
}

/// 🔎️ Projects the live widget at the gumball IO boundary.
pub fn gumball_widget_json(host: &semio_os_flow::FlowHost, widget_id_str: &str) -> Option<DslValue> {
    host.host_snapshot.widgets.iter().find(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == widget_id_str).map(semio_framework_value::ToValue::to_value)
}
impl GumballGestures{
 fn live(&self)->&semio_framework_artifact_flow_flow::OrderedMap<GumballGesture>{self.open.as_ref().expect("live gesture map remains owned until explicit closure")}
 fn live_mut(&mut self)->&mut semio_framework_artifact_flow_flow::OrderedMap<GumballGesture>{assert!(!self.closing,"closed gumball authority cannot mutate");self.open.as_mut().expect("live gesture map remains owned until explicit closure")}
 fn replace_gesture(&mut self,window:String,gesture:GumballGesture){if let Some(old)=self.live_mut().insert(window,gesture){old.retire_cold()}}
 fn remove_gesture(&mut self,window:&str)->bool{match self.live_mut().remove(window){None=>false,Some(removed)=>{if let Some(old)=removed.into_owned(){old.retire_cold()}true}}}
 pub fn retirement_demands(&self,copy:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
  if !self.closing{return Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}
  if !self.retirement.is_empty(){return self.retirement.demands(copy)}
  self.retirement.next_owner_demands::<semio_framework_artifact_flow_flow::OrderedMap<GumballGesture>>(self.open.is_some(),&None,copy)
 }
 pub fn close_original(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  let result=self.close_ladder(body,effect);semio_framework_value::RetirementPollExit::settle(effect,result)
 }
 fn close_ladder(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneStep,semio_framework_value::RetirementPollExit>{
  use semio_framework_value::{RetainedCloneStep,RetainedCloneProgress,RetirementPollExit};
  if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
  let d=self.retirement_demands(body)?;
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),d){return Ok(RetainedCloneStep::Progress(Default::default()))}
  if !self.closing{self.closing=true;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if !self.retirement.is_empty(){return RetirementPollExit::resume(self.retirement.step_granted(body,effect))}
  self.retirement.begin_granted(&mut self.open,effect).result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(RetirementPollExit::from)
 }
 pub fn terminal_is_empty(&self)->bool{self.retirement.is_empty()&&self.open.as_ref().is_none_or(|map|map.is_empty())}
 /// 🧊️ Standalone cold callers explicitly dispose their actual live gesture roots.
 pub fn retire_cold(mut self){assert!(self.retirement.is_empty(),"cold gesture retirement cannot adopt a started original close");self.closing=true;if let Some(open)=self.open.take(){open.retire_cold()}}
}
impl GumballGesture{
 fn retire_cold(self){for(_,leaf)in self.entries{leaf.retire_cold()}}
}
impl Drop for GumballGestures{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"live gumball authority requires original map retirement");if self.terminal_is_empty(){unsafe{std::mem::ManuallyDrop::drop(&mut self.open)}}}}
#[path="📥️source/🦀️.rs"]
mod original_gesture_source;
pub use original_gesture_source::{OriginalGumballRead,GumballPreviewRecord};

#[path="📥️source/🎯️selection/🦀️.rs"]
mod original_selection;
pub use original_selection::{GumballSelectionWork,GumballSelectionTextWork,SelectionKind,SelectionRefusal};

#[cfg(test)]
#[path="../../../../../../../../../🫀️foundation/🌊️flow-source/🧪️caller/🦀️.rs"]
mod retained_scratch_testing;

#[path="📥️source/🪪️identity/🦀️.rs"]
mod original_node_identity;
pub use original_node_identity::{GumballOperation,GumballNodeIdentity,GumballNodeIdentityWork};

#[path="📥️source/🏗️birth/🦀️.rs"]
mod source_birth;

#[path="📥️source/🌐️graph/🦀️.rs"]
mod original_graph;
pub use original_graph::{GumballGraphRead,GumballGraphIdentity};
