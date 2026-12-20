//! 🌳️ `tree` — the derivation tree of a process3d document ([`ProcessTree`]): the stock is the root
//! piece, every step consumes exactly one piece (`ProcessStep::input`) and yields its output pieces
//! (`{stepId}#{index}`): a subtractive step one per connected lump of its boolean result, an additive
//! step one fused piece plus its component as an [`AttachmentNode`], a disabled step its input
//! unchanged as `#0`. Every output can be processed again, so the document is a tree, not a timeline.
//! Schema: [`🔣️.json`](./🔣️.json); ticket `26/12/10/PROCESS-ARTIFACT-STEP-TREE`.

use semio_framework_value_derive::{FromValue, ToValue};

pub use super::super::bounds::BoundingBox;

//#region 🔖️Identity
pub use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_id, piece_producer};
//#endregion 🔖️Identity

//#region 🔖️Nodes
/// 🧱️ Whether a piece is shown (a leaf), was processed further (consumed) or sits past the replay cursor (pending).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum PieceState {
    Leaf,
    Consumed,
    Pending,
}

/// 🪜️ How the evaluation treated a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum StepState {
    Evaluated,
    Disabled,
    Pending,
    MissingInput,
    Failed,
}

/// 🪚️ The measure family of a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum TreeMeasureKind {
    Cut,
    Drill,
    Attach,
    WetCure,
    CuringCompoundSpray,
    VibrateConcrete,
    ShearSheet,
    AirBend,
    BandSawCurve,
    AnnularDrill,
    ThroughProfile,
    PlaceMember,
    SpotWeld,
    BlindRivet,
    TwistDrill,
    MoveMember,
    DadoCut,
    PlungeGroove,
    HorizontalBandCrosscut,
    ChainBarCrosscut,
    TableRip,
    ColdSawCrosscut,
    CircularCrosscut,
    OrbitalSand,
    ThicknesserPass,
    JointerPass,
    AngleGrinderParting,
    DiamondPowerCrosscut,
    ForstnerBore,
    BiscuitJoinerSlot,
    HollowChiselMortise,
    WallChaserTwinKerf,
    ScrewGunDrive,
    FloorSawCrosscut,
    RotaryHammerAnchorBore,
    CncRouterSlotRoute,
    PillarCounterbore,
    PocketJigDrill,
    PalletizeLayer,
    SlidingMiter,
    WallSawPanel,
    DiamondWireCrosscut,
    ToolChange,
    NailGunContact,
}

/// 🧱️ One piece: the stock or one output of a step, with the step that processes it further.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct PieceNode {
    pub id: String,
    pub producer: Option<String>,
    pub index: u64,
    pub state: PieceState,
    pub volume: f64,
    pub bounds: BoundingBox,
    pub step: Option<Box<StepNode>>,
}

/// 📎️ The component an attach step fuses on, addressable on its own.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct AttachmentNode {
    pub id: String,
    pub step: String,
    pub volume: f64,
    pub bounds: BoundingBox,
}

/// 🪜️ One step with the pieces it yields.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct StepNode {
    pub id: String,
    pub label: String,
    pub kind: TreeMeasureKind,
    pub input: String,
    pub enabled: bool,
    pub state: StepState,
    pub attachment: Option<AttachmentNode>,
    pub outputs: Vec<PieceNode>,
}

/// 🌳️ The whole derivation tree.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcessTree {
    pub root: PieceNode,
    pub leaves: Vec<String>,
    pub detached: Vec<StepNode>,
}
//#endregion 🔖️Nodes
