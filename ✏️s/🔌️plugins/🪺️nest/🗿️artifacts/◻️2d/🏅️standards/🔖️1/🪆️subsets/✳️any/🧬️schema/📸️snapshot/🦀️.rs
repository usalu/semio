//! 🪺️ `Nest2dSnapshot` — the persisted 2D nesting problem (parts, stock, rules) and its layout (placements).
//! Lengths are millimetres, angles degrees, mass kilograms. Every id-keyed collection is kept in canonical ascending
//! `id` order and placements in `(partId, copy)` order, so a delete followed by its inverse restores a row's position.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Ids
/// 🪪️ The document schema id of a 2D nesting artifact.
pub const NEST_2D_DOCUMENT_SCHEMA: &str = "s.nest.nest2d";
//#endregion 🔖️Ids

/// 📍️ A point in millimetres.
pub type Nest2dPoint = [f64; 2];

//#region 🔖️Contour
/// 📏️ A straight edge to `to`.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dLineSegment {
    pub to: Nest2dPoint,
}

/// 🌙️ A circular arc to `to`; `bulge` is the DXF bulge `tan(sweep / 4)`, positive counter-clockwise.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dArcSegment {
    pub to: Nest2dPoint,
    pub bulge: f64,
}

/// 🌀️ A cubic Bezier edge to `to`.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dCubicSegment {
    pub control1: Nest2dPoint,
    pub control2: Nest2dPoint,
    pub to: Nest2dPoint,
}

/// 〰️ One contour edge, externally tagged (`{"Line":{"to":[1,0]}}`).
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dSegment {
    Line(Nest2dLineSegment),
    Arc(Nest2dArcSegment),
    Cubic(Nest2dCubicSegment),
}

impl Nest2dSegment {
    /// 🎯️ The end point of the edge.
    pub fn to(&self) -> Nest2dPoint {
        match self {
            Self::Line(segment) => segment.to,
            Self::Arc(segment) => segment.to,
            Self::Cubic(segment) => segment.to,
        }
    }

    /// 🔤️ The segment kind token used by the sqlite and text codecs.
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Line(_) => "Line",
            Self::Arc(_) => "Arc",
            Self::Cubic(_) => "Cubic",
        }
    }
}

/// 🔁️ A closed outline: `start` and edges; a straight line back to `start` closes it when the last end differs.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dContour {
    pub start: Nest2dPoint,
    #[value(default)]
    pub segments: Vec<Nest2dSegment>,
}
//#endregion 🔖️Contour

//#region 🔖️Part
/// 🪜️ Rotations in multiples of `degrees`.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dStepOrientation {
    pub degrees: f64,
}

/// 📋️ Rotations from an explicit list of `degrees`.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dListOrientation {
    pub degrees: Vec<f64>,
}

/// 🧭️ The rotations a part may take.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dOrientation {
    #[default]
    Fixed,
    Step(Nest2dStepOrientation),
    List(Nest2dListOrientation),
    Free,
}

/// 🧩️ One part to nest, in its own local frame.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dPart {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub outline: Nest2dContour,
    #[value(default)]
    pub holes: Vec<Nest2dContour>,
    pub quantity: u32,
    #[value(default)]
    pub priority: i32,
    #[value(default)]
    pub value: f64,
    #[value(default)]
    pub orientation: Nest2dOrientation,
    #[value(default)]
    pub mirrorable: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub grain_degrees: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<f64>,
    #[value(default)]
    pub allowed_stock_ids: Vec<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub minimum_grade: Option<u32>,
}
//#endregion 🔖️Part

//#region 🔖️Stock
/// ▭️ A rectangular sheet with its lower left corner at the origin.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dRectangle {
    pub width: f64,
    pub height: f64,
}

/// 🗺️ The outline of a stock piece.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dStockOutline {
    Rectangle(Nest2dRectangle),
    Contour(Nest2dContour),
}

impl Default for Nest2dStockOutline {
    fn default() -> Self {
        Self::Rectangle(Nest2dRectangle::default())
    }
}

/// 🏅️ A quality area of grade `grade`; higher is better.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dQualityZone {
    pub grade: u32,
}

/// 🚧️ What a zone means: a forbidden defect or a lower quality area.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dZoneKind {
    #[default]
    Defect,
    Quality(Nest2dQualityZone),
}

/// 🟥️ One marked area of a stock piece.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dZone {
    pub id: String,
    pub kind: Nest2dZoneKind,
    pub outline: Nest2dContour,
}

/// 📐️ The unusable border of a stock piece per side.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dMargin {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// 🟫️ One kind of stock sheet with its available quantity.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dStock {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub outline: Nest2dStockOutline,
    #[value(default)]
    pub holes: Vec<Nest2dContour>,
    #[value(default)]
    pub zones: Vec<Nest2dZone>,
    pub quantity: u32,
    #[value(default)]
    pub cost: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub grain_degrees: Option<f64>,
    #[value(default)]
    pub remnant: bool,
    pub margin: Nest2dMargin,
}
//#endregion 🔖️Stock

//#region 🔖️Rules
/// 🎯️ What a solve optimises.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dObjective {
    #[default]
    MinimiseExtent,
    MinimiseCount,
    MinimiseCost,
    MaximiseValue,
}

impl Nest2dObjective {
    /// 🔤️ The canonical token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MinimiseExtent => "MinimiseExtent",
            Self::MinimiseCount => "MinimiseCount",
            Self::MinimiseCost => "MinimiseCost",
            Self::MaximiseValue => "MaximiseValue",
        }
    }

    /// 🛬️ Resolves one canonical token.
    pub fn from_token(value: &str) -> Option<Self> {
        match value {
            "MinimiseExtent" => Some(Self::MinimiseExtent),
            "MinimiseCount" => Some(Self::MinimiseCount),
            "MinimiseCost" => Some(Self::MinimiseCost),
            "MaximiseValue" => Some(Self::MaximiseValue),
            _ => None,
        }
    }
}

/// 📐️ The corner a layout grows from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dCorner {
    #[default]
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

impl Nest2dCorner {
    /// 🔤️ The canonical token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BottomLeft => "BottomLeft",
            Self::BottomRight => "BottomRight",
            Self::TopLeft => "TopLeft",
            Self::TopRight => "TopRight",
        }
    }

    /// 🛬️ Resolves one canonical token.
    pub fn from_token(value: &str) -> Option<Self> {
        match value {
            "BottomLeft" => Some(Self::BottomLeft),
            "BottomRight" => Some(Self::BottomRight),
            "TopLeft" => Some(Self::TopLeft),
            "TopRight" => Some(Self::TopRight),
            _ => None,
        }
    }
}

/// ⚙️ The nesting rules of the document.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dRules {
    pub spacing: f64,
    pub kerf: f64,
    pub objective: Nest2dObjective,
    pub part_in_hole: bool,
    pub common_line: bool,
    pub guillotine: bool,
    pub start_corner: Nest2dCorner,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub work_limit: Option<u64>,
    pub seed: u64,
}
//#endregion 🔖️Rules

//#region 🔖️Placement
/// 🧭️ Where a copy lies: `world = rotate(angle, mirror?(p)) + (x, y)`; mirroring negates x before the rotation.
#[derive(Clone, Debug, PartialEq, Copy, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dPose {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub mirrored: bool,
}

/// 📌️ One placed copy of a part on one copy of a stock piece.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dPlacement {
    pub part_id: String,
    pub copy: u32,
    pub stock_id: String,
    pub stock_copy: u32,
    pub pose: Nest2dPose,
    #[value(default)]
    pub pinned: bool,
}

/// 🔑️ Identifies one copy of one part.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dInstanceKey {
    pub part_id: String,
    pub copy: u32,
}

impl Nest2dPlacement {
    /// 🔑️ The instance this placement places.
    pub fn key(&self) -> Nest2dInstanceKey {
        Nest2dInstanceKey { part_id: self.part_id.clone(), copy: self.copy }
    }
}
//#endregion 🔖️Placement

//#region 🔖️Snapshot
/// 🪺️ The whole persisted 2D nesting document.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact_schema(id = "s.nest.nest2d")]
pub struct Nest2dSnapshot {
    #[state(artifact)]
    #[value(default)]
    pub parts: Vec<Nest2dPart>,
    #[state(artifact)]
    #[value(default)]
    pub stock: Vec<Nest2dStock>,
    #[state(artifact)]
    pub rules: Nest2dRules,
    #[state(artifact)]
    #[value(default)]
    pub placements: Vec<Nest2dPlacement>,
}
//#endregion 🔖️Snapshot

//#region 🔖️Addressing
/// 🔎️ The part with `id`.
pub fn part<'a>(snapshot: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dPart> {
    snapshot.parts.iter().find(|part| part.id == id)
}

/// 🔎️ The stock piece with `id`.
pub fn stock<'a>(snapshot: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dStock> {
    snapshot.stock.iter().find(|stock| stock.id == id)
}

/// 🔎️ The placement of one copy.
pub fn placement<'a>(snapshot: &'a Nest2dSnapshot, part_id: &str, copy: u32) -> Option<&'a Nest2dPlacement> {
    snapshot.placements.iter().find(|placement| placement.part_id == part_id && placement.copy == copy)
}
//#endregion 🔖️Addressing

#[path = "🧾️validation/🦀️.rs"]
mod validation;
pub use validation::*;

//#region 🔑️Keys

/// 🔑️ The identity of a `Nest2dPart` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Nest2dPart {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Nest2dStock` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Nest2dStock {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Nest2dPlacement` inside its list delta: `partId#copy`.
impl semio_os_kernel::list_delta::Keyed for Nest2dPlacement {
    type Key = String;
    fn key(&self) -> String {
        format!("{}#{}", self.part_id, self.copy)
    }
}
//#endregion 🔑️Keys

/// 🖨️ The text form of a copy key, `partId#copy`.
impl std::fmt::Display for Nest2dInstanceKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}#{}", self.part_id, self.copy)
    }
}
