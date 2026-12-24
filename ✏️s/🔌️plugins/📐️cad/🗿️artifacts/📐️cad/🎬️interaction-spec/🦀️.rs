//! 🎬️ `spatial://schema/json/interaction` — the declarative construction-interaction spec types and
//! their little expression interpreter, as authored in `🖼️assets/🏗️modelDefinitions/*/🕹️interactions/*.json`.
//! Sibling topic file of the cad artifact's `🦀️.rs`; the statechart that RUNS these specs
//! lives in the artifact engine (`⚙️engine/🕹️interaction/🦀️.rs`).


use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};
use semio_ui_locale::LocalizedLabel;

#[path = "🧮️evaluate/🦀️.rs"]
mod evaluate;
pub use evaluate::{as_point, definition_evaluations, evaluate_expr, truthy, DefinitionPass, ExprEnv, SEQUENCE_LIMIT};

#[path = "🔖️definitions/🦀️.rs"]
mod definitions;
pub use definitions::DefinitionSpec;

//#region 🔖️InteractionSpec
/// ➗️ A path root within an expression/effect target — `context` (session context), `event` (the
/// event payload being handled), or `params` (an enclosing action's parameters; unused by the
/// interaction machine interpreter itself, only by `spatial.action` step specs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum ExprPathRoot {
    Context,
    Event,
    Params,
    /// 🔮️ The live result of the tool's commit: its `status`, its measures or the `reason` it is refused.
    Result,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum ExprPathSegment {
    Field { name: String },
    Index { index: usize },
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ExprPathTarget {
    pub root: ExprPathRoot,
    #[value(default)]
    pub segments: Vec<ExprPathSegment>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ExprBinding {
    pub name: String,
    pub value: Box<Expr>,
}

/// 🧮️ `spatial://schema/json/expression` — a small declarative expression AST. Only the kinds
/// actually used by the interaction machine specs' guards/effects/display are interpreted here
/// (`kernel.call`/`distance`/`fold` appear only in `spatial.action` step specs, which are not
/// executed generically — see the commit-action runner in `cad/plugin/rs/interaction.rs`).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Expr {
    Path {
        root: ExprPathRoot,
        #[value(default)]
        segments: Vec<ExprPathSegment>,
    },
    Const {
        value: DslValue,
    },
    Var {
        name: String,
    },
    Let {
        bindings: Vec<ExprBinding>,
        #[value(rename = "in")]
        body: Box<Expr>,
    },
    Exists {
        target: ExprPathTarget,
    },
    NotEmpty {
        target: ExprPathTarget,
    },
    All {
        args: Vec<Expr>,
    },
    Any {
        args: Vec<Expr>,
    },
    Not {
        arg: Box<Expr>,
    },
    Abs {
        arg: Box<Expr>,
    },
    Distance {
        a: Box<Expr>,
        b: Box<Expr>,
    },
    #[value(rename = "kernel.call")]
    KernelCall {
        function: String,
        #[value(default)]
        args: std::collections::HashMap<String, Expr>,
    },
    Binop {
        operation: ExprBinop,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Fold {
        operation: ExprFold,
        args: Vec<Expr>,
    },
    Vector {
        x: Box<Expr>,
        y: Box<Expr>,
        z: Box<Expr>,
    },
    If {
        condition: Box<Expr>,
        then: Box<Expr>,
        #[value(rename = "else")]
        otherwise: Box<Expr>,
    },
    List {
        items: Vec<Expr>,
    },
    Object {
        fields: std::collections::HashMap<String, Expr>,
    },
    Sequence {
        count: Box<Expr>,
        index: String,
        item: Box<Expr>,
    },
    Call {
        function: ExprFunction,
        #[value(default)]
        args: Vec<Expr>,
    },
    /// 🔖️ A reference to one of [`InteractionSpec::definitions`]; decoding the spec resolves `name` to `index`.
    Definition {
        name: String,
        #[value(default, skip_serializing_if = "definitions::derived")]
        index: u32,
    },
}

/// 🧰️ The closed function set of `call`; any other name fails to decode with a typed value error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum ExprFunction {
    #[value(rename = "sqrt")]
    Sqrt,
    #[value(rename = "sin")]
    Sin,
    #[value(rename = "cos")]
    Cos,
    #[value(rename = "tan")]
    Tan,
    #[value(rename = "atan2")]
    Atan2,
    #[value(rename = "round")]
    Round,
    #[value(rename = "floor")]
    Floor,
    #[value(rename = "ceil")]
    Ceil,
    #[value(rename = "sign")]
    Sign,
    #[value(rename = "min")]
    Min,
    #[value(rename = "max")]
    Max,
    #[value(rename = "clamp")]
    Clamp,
    #[value(rename = "radians")]
    Radians,
    #[value(rename = "degrees")]
    Degrees,
    #[value(rename = "snapTo")]
    SnapTo,
    #[value(rename = "add")]
    Add,
    #[value(rename = "sub")]
    Sub,
    #[value(rename = "scale")]
    Scale,
    #[value(rename = "dot")]
    Dot,
    #[value(rename = "cross")]
    Cross,
    #[value(rename = "length")]
    Length,
    #[value(rename = "normalize")]
    Normalize,
    #[value(rename = "distance")]
    Distance,
    #[value(rename = "midpoint")]
    Midpoint,
    #[value(rename = "lerp")]
    Lerp,
    #[value(rename = "component")]
    Component,
    #[value(rename = "rotateZ")]
    RotateZ,
    #[value(rename = "perpendicular2d")]
    Perpendicular2d,
    #[value(rename = "projectOnSegment")]
    ProjectOnSegment,
    #[value(rename = "parameterOnSegment")]
    ParameterOnSegment,
    #[value(rename = "angle2d")]
    Angle2d,
    #[value(rename = "count")]
    Count,
    #[value(rename = "item")]
    Item,
    #[value(rename = "last")]
    Last,
    #[value(rename = "flatten")]
    Flatten,
    #[value(rename = "polygonArea")]
    PolygonArea,
    #[value(rename = "polygonPerimeter")]
    PolygonPerimeter,
    #[value(rename = "polygonCentroid")]
    PolygonCentroid,
    /// 🕳️ Whether the rectangle `from..to` by `sill..head` overlaps one of the `openings`; touching is not overlapping.
    #[value(rename = "overlaps")]
    Overlaps,
    /// ➕️ The sum of a list of numbers, 0 when empty; null for no list or any other member.
    #[value(rename = "sum")]
    Sum,
    /// 🚪️ The ascending intervals of run starts at which a run of a width fits a host between its `openings`.
    #[value(rename = "freeIntervals")]
    FreeIntervals,
    /// 🧲️ The interval closest to a value, the lower one on a tie.
    #[value(rename = "nearestInterval")]
    NearestInterval,
    #[value(rename = "polygonDefect")]
    PolygonDefect,
    #[value(rename = "field")]
    Field,
    /// 🎛️ `count` points (2..=256) of the B-spline `curve.controlPoint` builds over control points with a degree, open or closed.
    #[value(rename = "bsplinePoints")]
    BsplinePoints,
    /// 🌊️ `count` points (2..=256) of the curve `curve.interpolate` builds through points, open or closed.
    #[value(rename = "interpolatedPoints")]
    InterpolatedPoints,
}

/// 🔣️ The closed set of `binop` operators; any other operator text fails to decode with a typed value error instead of evaluating to `Null`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum ExprBinop {
    #[value(rename = "==")]
    Equal,
    #[value(rename = "!=")]
    NotEqual,
    #[value(rename = ">")]
    Greater,
    #[value(rename = "<")]
    Less,
    #[value(rename = ">=")]
    GreaterEqual,
    #[value(rename = "<=")]
    LessEqual,
    #[value(rename = "+")]
    Add,
    #[value(rename = "-")]
    Subtract,
    #[value(rename = "*")]
    Multiply,
    #[value(rename = "/")]
    Divide,
}

/// 🔣️ The closed set of `fold` operators; any other operator text fails to decode with a typed value error instead of evaluating to `Null`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum ExprFold {
    #[value(rename = "min")]
    Min,
    #[value(rename = "max")]
    Max,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(tag = "mutation", rename_all = "camelCase")]
pub enum Effect {
    Assign {
        target: ExprPathTarget,
        value: Expr,
    },
    Clear {
        target: ExprPathTarget,
    },
    Append {
        target: ExprPathTarget,
        value: Expr,
    },
    Emit {
        event: DslValue,
    },
    Raise {
        event: String,
    },
    OpenTransaction,
    CommitTransaction,
    RollbackTransaction,
    RequestPreview,
    /// 🧲️ Snaps `point` to the session's scene index and assigns `{ point, kind, id }`.
    #[value(rename = "scene.snap")]
    SceneSnap {
        point: Expr,
        #[value(default)]
        tolerance: Option<Expr>,
        #[value(rename = "assignTo")]
        assign_to: ExprPathTarget,
    },
    /// 🧱️ Assigns the nearest host of one of `typologies` under `point`, or `null`.
    #[value(rename = "scene.host")]
    SceneHost {
        point: Expr,
        #[value(default)]
        typologies: Vec<String>,
        #[value(default)]
        tolerance: Option<Expr>,
        #[value(default)]
        by: Option<String>,
        #[value(default)]
        below: Option<Expr>,
        #[value(default)]
        above: Option<Expr>,
        #[value(rename = "assignTo")]
        assign_to: ExprPathTarget,
    },
    /// 〰️ Assigns the distinct connected wires of the selected curves, or `null` without a selection list.
    #[value(rename = "scene.wires")]
    SceneWires {
        selection: Expr,
        #[value(rename = "assignTo")]
        assign_to: ExprPathTarget,
    },
    /// 🎨️ Assigns what a fillet or chamfer of the picked solid edges allows, or why they cannot be blended; `null` without picks.
    #[value(rename = "scene.edgeBlend")]
    SceneEdgeBlend {
        selection: Expr,
        shape: EdgeBlendShape,
        #[value(rename = "assignTo")]
        assign_to: ExprPathTarget,
    },
    #[value(rename = "kernel.query")]
    KernelQuery {
        #[value(default)]
        query: Option<String>,
        #[value(default, rename = "assignTo")]
        assign_to: Option<ExprPathTarget>,
        #[value(default)]
        params: std::collections::HashMap<String, DslValue>,
    },
    ResolveEditable,
    SetDiagnostic {
        severity: String,
        code: String,
        message: String,
    },
    ClearDiagnostic {
        code: String,
    },
    Action {
        action: String,
        #[value(default)]
        params: std::collections::HashMap<String, Expr>,
        #[value(default, rename = "assignTo")]
        assign_to: Option<ExprPathTarget>,
    },
    /// 🤝️ Asset-only extension (not in the formal schema): delegates to a nested sub-interaction
    /// (`interaction`), then maps each of its `outputs[].value` expressions (evaluated against
    /// the sub-interaction's context) onto `outputs[].target` in the parent context. Used only by
    /// the curve-drawing sub-flow (`mode.curve` in the wall/slab/column specs) — not yet
    /// interpreted (sub-interaction composition is a follow-up; the primary `mode.2points` flow
    /// does not depend on it).
    #[value(rename = "interaction.call")]
    InteractionCall {
        interaction: String,
        #[value(default)]
        outputs: Vec<InteractionCallOutput>,
    },
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct InteractionCallOutput {
    pub target: ExprPathTarget,
    pub value: Expr,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct TransitionSpec {
    #[value(default)]
    pub target: Option<String>,
    #[value(default)]
    pub guard: Option<String>,
    #[value(default)]
    pub transient: bool,
    #[value(default)]
    pub key: Option<String>,
    #[value(default)]
    pub label: Option<LocalizedLabel>,
    #[value(default)]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct EventHandlerSpec {
    pub event: String,
    #[value(default)]
    pub transitions: Vec<TransitionSpec>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct SelectionSpec {
    #[value(default)]
    pub accept: Vec<String>,
    #[value(default)]
    pub multiple: bool,
    #[value(default)]
    pub prompt: Option<LocalizedLabel>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct StateDefSpec {
    pub name: String,
    /// 🏁️ `"final": true` on the wire — the raw identifier alone would look for a `r#final` key.
    #[value(default, rename = "final")]
    pub r#final: bool,
    #[value(default)]
    pub selection: Option<SelectionSpec>,
    #[value(default)]
    pub on: Vec<EventHandlerSpec>,
    #[value(default)]
    pub pointer_axis: Option<PointerAxisSpec>,
    /// 🤏️ What letting go after a press and a drag means in this state; without it the release means nothing.
    #[value(default)]
    pub release: Option<ReleaseSpec>,
}

/// 🤏️ The end of a press, drag and release gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum ReleaseSpec {
    /// 👆️ The release is the next click, at the point where the pointer let go.
    #[value(rename = "click")]
    Click,
}

/// 📍️ The line a state's pointer runs along while it drags a height or a distance: the viewport projects the mouse ray
/// onto it, and snaps keep to it.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct PointerAxisSpec {
    pub origin: Expr,
    pub direction: Expr,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct MachineSpec {
    pub initial: String,
    pub states: Vec<StateDefSpec>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct GuardSpec {
    pub name: String,
    pub expr: Expr,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct LengthEntrySpec {
    pub state: String,
    pub anchor: String,
    pub field: String,
    /// 🚪️ The guard the row is offered under; without one it always is.
    #[value(default)]
    pub when: Option<String>,
    #[value(default)]
    pub commit: Option<String>,
    #[value(default)]
    pub control: Option<String>,
    #[value(default)]
    pub min: Option<f64>,
    #[value(default)]
    pub max: Option<f64>,
    #[value(default)]
    pub step: Option<f64>,
    #[value(default)]
    pub unit: Option<String>,
    #[value(default)]
    pub default: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct ScalarEntrySpec {
    pub state: String,
    pub event: String,
    pub field: String,
    /// 🚪️ The guard the row is offered under; without one it always is.
    #[value(default)]
    pub when: Option<String>,
    #[value(default)]
    pub commit: Option<String>,
    #[value(default)]
    pub axis_anchor: Option<String>,
    #[value(default)]
    pub axis_floor: Option<String>,
    #[value(default)]
    pub axis: Option<[f64; 3]>,
    #[value(default)]
    pub control: Option<String>,
    #[value(default)]
    pub min: Option<f64>,
    #[value(default)]
    pub max: Option<f64>,
    #[value(default)]
    pub step: Option<f64>,
    #[value(default)]
    pub unit: Option<String>,
    #[value(default)]
    pub default: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct SpatialInteractionConfig {
    #[value(default)]
    pub spatial_ground_pick: bool,
    #[value(default)]
    pub pick_disabled_states: Vec<String>,
    #[value(default)]
    pub ground_pointer_move_states: Vec<String>,
    #[value(default)]
    pub height_drag_states: Vec<String>,
    #[value(default)]
    pub vertical_rod_states: Vec<String>,
    #[value(default)]
    pub height_confirm_state: Option<String>,
    #[value(default)]
    pub length_entry: Vec<LengthEntrySpec>,
    #[value(default)]
    pub scalar_entry: Vec<ScalarEntrySpec>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum DisplayItemSpec {
    Point {
        id: String,
        #[value(default)]
        role: Option<String>,
        position: Expr,
    },
    Label {
        id: String,
        #[value(default)]
        role: Option<String>,
        text: LocalizedLabel,
        position: Expr,
        /// 🚪️ The guard a `prompt` label is shown under; without one it always is.
        #[value(default)]
        when: Option<String>,
        #[value(default)]
        values: std::collections::HashMap<String, LabelValueSpec>,
        #[value(default)]
        tone: Option<Expr>,
    },
    Segment {
        id: String,
        #[value(default)]
        role: Option<String>,
        from: Expr,
        to: Expr,
    },
    #[value(rename = "linear-handle")]
    LinearHandle {
        id: String,
        #[value(default)]
        role: Option<String>,
        axis: [f64; 3],
        origin: Expr,
    },
    #[value(rename = "box-preview")]
    BoxPreview {
        id: String,
        #[value(default)]
        role: Option<String>,
        #[value(rename = "cornerA")]
        corner_a: Expr,
        #[value(rename = "cornerB")]
        corner_b: Expr,
        height: Expr,
        #[value(default)]
        yaw: Option<Expr>,
    },
    #[value(rename = "entity-highlight")]
    EntityHighlight {
        id: String,
        #[value(default)]
        role: Option<String>,
        #[value(rename = "geometryEntityKind")]
        geometry_entity_kind: String,
        #[value(rename = "entityId")]
        entity_id: Expr,
    },
    Curve {
        id: String,
        #[value(default)]
        role: Option<String>,
    },
    Mesh {
        id: String,
        #[value(default)]
        role: Option<String>,
    },
    /// 👻️ Asset-only extension kind (`"preview"`) not in the formal schema: a generic wireframe
    /// preview keyed by `previewKind`, evaluated params passed through verbatim to the renderer.
    Preview {
        id: String,
        #[value(default)]
        role: Option<String>,
        #[value(default, rename = "previewKind")]
        preview_kind: Option<String>,
        #[value(default)]
        params: std::collections::HashMap<String, Expr>,
    },
    /// 🔢️ Numbered tags from a list of `{ position, value }`: the order of sections, picks or copies.
    Markers {
        id: String,
        #[value(default)]
        role: Option<String>,
        items: Expr,
    },
    /// 🔮️ The edges of what the tool's commit would build now, computed while the tool runs.
    Result {
        id: String,
        #[value(default)]
        role: Option<String>,
    },
    /// 🎨️ The new edges a fillet or chamfer of `size` on the picked solid edges creates.
    #[value(rename = "blend-outline")]
    BlendOutline {
        id: String,
        #[value(default)]
        role: Option<String>,
        selection: Expr,
        shape: EdgeBlendShape,
        size: Expr,
        #[value(default)]
        tone: Option<Expr>,
    },
    Dimension {
        id: String,
        #[value(default)]
        role: Option<String>,
        from: Expr,
        to: Expr,
        offset: Expr,
        #[value(default)]
        value: Option<Expr>,
        #[value(default)]
        quantity: Option<DisplayQuantity>,
        #[value(default)]
        precision: Option<u32>,
    },
    Angle {
        id: String,
        #[value(default)]
        role: Option<String>,
        center: Expr,
        from: Expr,
        to: Expr,
        #[value(default)]
        sweep: Option<Expr>,
    },
    Polyline {
        id: String,
        #[value(default)]
        role: Option<String>,
        points: Expr,
        #[value(default)]
        closed: bool,
        #[value(default)]
        filled: bool,
        #[value(default)]
        tone: Option<Expr>,
    },
    Parts {
        id: String,
        #[value(default)]
        role: Option<String>,
        parts: Expr,
        /// 📏️ One height in metres that replaces the third extent of every part.
        #[value(default)]
        height: Option<Expr>,
        #[value(default)]
        tone: Option<Expr>,
    },
    Readout {
        id: String,
        #[value(default)]
        role: Option<String>,
        rows: Vec<ReadoutRowSpec>,
    },
    Snap {
        id: String,
        #[value(default)]
        role: Option<String>,
        position: Expr,
        #[value(rename = "snapKind")]
        snap_kind: Expr,
    },
}

/// 🎨️ What replaces an edge: a rolling ball sized by its radius, or a flat cut sized by its distance from the edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum EdgeBlendShape {
    #[value(rename = "fillet")]
    Fillet,
    #[value(rename = "chamfer")]
    Chamfer,
}

/// 📐️ What a displayed number measures; it decides the unit and the default precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum DisplayQuantity {
    #[value(rename = "length")]
    Length,
    #[value(rename = "angle")]
    Angle,
    #[value(rename = "area")]
    Area,
    #[value(rename = "volume")]
    Volume,
    #[value(rename = "count")]
    Count,
    #[value(rename = "slope")]
    Slope,
    #[value(rename = "ratio")]
    Ratio,
    #[value(rename = "energy")]
    Energy,
    #[value(rename = "plain")]
    Plain,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LabelValueSpec {
    pub value: Expr,
    pub quantity: DisplayQuantity,
    #[value(default)]
    pub precision: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ReadoutRowSpec {
    pub id: String,
    pub label: LocalizedLabel,
    pub value: Expr,
    pub quantity: DisplayQuantity,
    #[value(default)]
    pub precision: Option<u32>,
    #[value(default)]
    pub tone: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct DisplayStateSpec {
    pub state: String,
    pub items: Vec<DisplayItemSpec>,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct DisplaySpec {
    #[value(default)]
    pub states: Vec<DisplayStateSpec>,
}

/// ♻️ `commit.repeat` on the wire: `true`, `false` or an expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Repeat(pub Expr);

impl FromValue for Repeat {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        match value {
            DslValue::Bool(flag) => Ok(Self(Expr::Const { value: DslValue::Bool(flag) })),
            other => Expr::from_value(other).map(Self),
        }
    }
}

impl ToValue for Repeat {
    fn to_value(&self) -> DslValue {
        match &self.0 {
            Expr::Const { value: DslValue::Bool(flag) } => DslValue::Bool(*flag),
            expr => expr.to_value(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct CommitSpec {
    #[value(default)]
    pub when: Option<String>,
    #[value(default)]
    pub from_states: Vec<String>,
    /// 🔁️ Whether the tool restarts after its commit, asked of the committed context.
    #[value(default)]
    pub repeat: Option<Repeat>,
    /// 🎒️ The context fields a restart keeps.
    #[value(default)]
    pub carry: Vec<String>,
    pub operation: CommitOperationSpec,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct CommitOperationSpec {
    pub action: String,
    #[value(default)]
    pub params: std::collections::HashMap<String, Expr>,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct InteractionProducesSpec {
    #[value(default)]
    pub typology: Option<String>,
}

/// 🕹️ `spatial://schema/json/interaction` — the full declarative construction-interaction spec, as
/// authored in `cad/asset/modelDefinition/*/interaction/*.json`.
#[derive(Clone, Debug, PartialEq, ToValue)]
#[value(rename_all = "camelCase")]
pub struct InteractionSpec {
    pub id: String,
    pub version: String,
    #[value(default)]
    pub label: Option<LocalizedLabel>,
    #[value(default)]
    pub key: Option<String>,
    #[value(default)]
    pub produces: InteractionProducesSpec,
    #[value(default)]
    pub definitions: Vec<DefinitionSpec>,
    #[value(default)]
    pub guards: Vec<GuardSpec>,
    pub machine: MachineSpec,
    #[value(default)]
    pub display: DisplaySpec,
    #[value(default)]
    pub interaction: SpatialInteractionConfig,
    pub commit: CommitSpec,
}

impl InteractionSpec {
    /// 🌐️ Every text the viewer reads in this spec (its label, transition labels, selection prompts display label texts and readout row labels), each a complete locale matrix; see [`LocalizedLabel`].
    pub fn localized_labels(&self) -> Vec<&LocalizedLabel> {
        let transitions = self.machine.states.iter().flat_map(|state| state.on.iter()).flat_map(|handler| handler.transitions.iter()).filter_map(|transition| transition.label.as_ref());
        let prompts = self.machine.states.iter().filter_map(|state| state.selection.as_ref()).filter_map(|selection| selection.prompt.as_ref());
        let texts = self.display.states.iter().flat_map(|state| state.items.iter()).filter_map(|item| match item {
            DisplayItemSpec::Label { text, .. } => Some(text),
            _ => None,
        });
        let rows = self.display.states.iter().flat_map(|state| state.items.iter()).flat_map(|item| match item {
            DisplayItemSpec::Readout { rows, .. } => rows.as_slice(),
            _ => &[],
        });
        self.label.iter().chain(transitions).chain(prompts).chain(texts).chain(rows.map(|row| &row.label)).collect()
    }

    pub fn state<'a>(&'a self, name: &str) -> Option<&'a StateDefSpec> {
        self.machine.states.iter().find(|state| state.name == name)
    }

    pub fn guard(&self, name: &str, env: &ExprEnv<'_>) -> bool {
        let pass = DefinitionPass::new(&self.definitions);
        let env = ExprEnv { context: env.context, event: env.event, definitions: Some(&pass), result: env.result };
        self.guards.iter().find(|guard| guard.name == name).is_some_and(|guard| truthy(&evaluate_expr(&guard.expr, &env, &std::collections::HashMap::new())))
    }
}
//#endregion 🔖️InteractionSpec

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
