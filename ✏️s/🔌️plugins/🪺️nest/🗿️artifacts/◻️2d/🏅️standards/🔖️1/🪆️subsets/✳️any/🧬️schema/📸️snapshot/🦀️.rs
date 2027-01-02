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

impl Nest2dPart {
    /// 🎯️ Whether this part allows the specified authored stock ID.
    pub fn allows_stock(&self, stock_id: &str) -> bool {
        self.allowed_stock_ids.is_empty() || self.allowed_stock_ids.iter().any(|id| id == stock_id)
    }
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

/// 📏️ A source segment with a stable copy identity.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dLinearElement {
    pub part_id: String,
    pub copy: u32,
    pub start: Nest2dPoint,
    pub end: Nest2dPoint,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pinned_distance: Option<f64>,
}

/// 🔢️ Stable order in which the Curve solver considers unpinned copies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Nest2dLinearPriority {
    #[default]
    Input,
    LongestFirst,
    ShortestFirst,
}

impl Nest2dLinearPriority {
    /// 🔤️ The canonical token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Input => "Input",
            Self::LongestFirst => "LongestFirst",
            Self::ShortestFirst => "ShortestFirst",
        }
    }

    /// 🛬️ Resolves one canonical token.
    pub fn from_token(value: &str) -> Option<Self> {
        match value {
            "Input" => Some(Self::Input),
            "LongestFirst" => Some(Self::LongestFirst),
            "ShortestFirst" => Some(Self::ShortestFirst),
            _ => None,
        }
    }
}

/// 🧵️ A directed curve, source segments, and the gap between consecutive placements.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dLinearSnapshot {
    pub priority: Nest2dLinearPriority,
    pub curve: Vec<Nest2dPoint>,
    pub elements: Vec<Nest2dLinearElement>,
    pub gap: f64,
}

/// 🧾️ Identifies the surviving inventory row referenced by a restored placement.
pub fn inventory_row_source(row: &impl semio_framework_value::ToValue) -> String {
    use std::fmt::Write;
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"semio.nest.2d.kind.v1\0");
    hash.update(semio_framework_pack_json::to_json_string(row).as_bytes());
    let mut source = String::from("nest2d-kind-v1:");
    for byte in hash.finalize() { write!(&mut source, "{byte:02x}").expect("writing to String"); }
    source
}

#[path = "🔏️packing-source/🦀️.rs"]
mod packing_identity;
pub use packing_identity::PackingSourcePreparation;

/// 🔏️ Identity of the authored inputs used to fill the planar layout.
pub fn packing_source(snapshot: &Nest2dSnapshot) -> String {
    let mut preparation = PackingSourcePreparation::new(snapshot);
    loop {
        if let Some(identity) = preparation.advance(usize::MAX) { return identity; }
    }
}

#[path = "🔏️linear-source/🦀️.rs"]
mod linear_identity;
pub use linear_identity::{linear_curve_identity, linear_group_coordinate_identity, linear_source_identity, LinearSourcePreparation};

/// 🔏️ Incrementally identifies one immutable pair of Curve result spans.
pub struct LinearResultPreparation {
    hash: Option<semio_framework_hash::Sha256>,
    placements: (usize, usize),
    unplaced: (usize, usize),
    missing: bool,
    index: usize,
    id_bytes: usize,
}

impl LinearResultPreparation {
    /// 🌱️ Starts the existing result identity over the selected frozen rows.
    pub fn new(placements: &[Nest2dLinearPlacement], unplaced: &[Nest2dInstanceKey]) -> Self {
        let mut hash = semio_framework_hash::Sha256::new();
        hash.update(b"semio.nest.linear-result.v1\0");
        hash.update(&(placements.len() as u64).to_be_bytes());
        Self { hash: Some(hash), placements: (placements.as_ptr() as usize, placements.len()), unplaced: (unplaced.as_ptr() as usize, unplaced.len()), missing: false, index: 0, id_bytes: 0 }
    }

    fn check(&self, placements: &[Nest2dLinearPlacement], unplaced: &[Nest2dInstanceKey]) -> Result<(), &'static str> {
        if self.hash.is_none() || self.placements != (placements.as_ptr() as usize, placements.len()) || self.unplaced != (unplaced.as_ptr() as usize, unplaced.len()) { return Err("Curve result digest source changed"); }
        Ok(())
    }

    /// ⏱️ Quotes one bounded ID page or section transition before any hashing work.
    pub fn next_work(&self, placements: &[Nest2dLinearPlacement], unplaced: &[Nest2dInstanceKey]) -> Result<u64, &'static str> {
        self.check(placements, unplaced)?;
        let key = if self.missing { unplaced.get(self.index) } else { placements.get(self.index).map(|row| &row.instance) };
        match key {
            Some(key) => Ok(1 + u64::try_from(key.part_id.len().checked_sub(self.id_bytes).ok_or("Curve result ID cursor changed")?.min(64)).map_err(|_| "Curve result ID work overflow")?),
            None => Ok(1),
        }
    }

    /// ➡️ Advances one ID page or section transition while the original rows remain immutable.
    pub fn advance(&mut self, placements: &[Nest2dLinearPlacement], unplaced: &[Nest2dInstanceKey]) -> Result<Option<[u8; 32]>, &'static str> {
        self.check(placements, unplaced)?;
        let row = if self.missing { None } else { placements.get(self.index) };
        let key = if self.missing { unplaced.get(self.index) } else { row.map(|row| &row.instance) };
        let Some(key) = key else {
            if !self.missing {
                self.hash.as_mut().expect("digest active").update(&(unplaced.len() as u64).to_be_bytes());
                self.missing = true; self.index = 0;
                return Ok(None);
            }
            return Ok(Some(self.hash.take().expect("digest active").finalize()));
        };
        let id = key.part_id.as_bytes();
        let hash = self.hash.as_mut().expect("digest active");
        if self.id_bytes == 0 { hash.update(&(id.len() as u64).to_be_bytes()); }
        let end = id.len().min(self.id_bytes.saturating_add(64));
        hash.update(&id[self.id_bytes..end]); self.id_bytes = end;
        if end < id.len() { return Ok(None); }
        hash.update(&key.copy.to_be_bytes());
        if let Some(row) = row {
            for value in [row.distance, row.translation[0], row.translation[1], row.angle] {
                hash.update(&(if value == 0.0 { 0 } else { value.to_bits() }).to_be_bytes());
            }
        }
        self.id_bytes = 0; self.index += 1;
        Ok(None)
    }
}

/// 🧷️ Identifies the exact ordered rows an undo operation is allowed to replace.
pub fn linear_result_identity(placements: &[Nest2dLinearPlacement], unplaced: &[Nest2dInstanceKey]) -> String {
    use std::fmt::Write;
    let mut preparation = LinearResultPreparation::new(placements, unplaced);
    loop {
        if let Some(digest) = preparation.advance(placements, unplaced).expect("immutable Curve result spans") {
            let mut identity = String::from("linear-result-v1:");
            for byte in digest { write!(identity, "{byte:02x}").expect("writing to String"); }
            return identity;
        }
    }
}

/// ⚙️ The nesting rules of the document.
#[derive(Clone, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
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
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub search_lanes: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub curve_tolerance: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub linear: Option<Nest2dLinearSnapshot>,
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

/// 🧭️ A rigid source-to-target transform and the target arc midpoint.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dLinearPlacement { pub instance: Nest2dInstanceKey, pub distance: f64, pub translation: Nest2dPoint, pub angle: f64 }

/// 🏁️ A complete linear result without synthetic sheet identities.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dLinearResult { pub placements: Vec<Nest2dLinearPlacement>, pub unplaced: Vec<Nest2dInstanceKey> }

/// ✅️ Checks a complete displayed result against the current geometry and pins without solving again.
pub fn linear_result_parts_match<'a>(snapshot: &Nest2dLinearSnapshot, placements: impl Iterator<Item = &'a Nest2dLinearPlacement>, unplaced: impl Iterator<Item = &'a Nest2dInstanceKey>) -> bool {
    use semio_s_plugin_nest_engine::linear::{Element, Point, PreparedCurve};
    use semio_s_plugin_nest_engine::foundation::InstanceId;
    use std::collections::BTreeMap;
    fn point(p: Nest2dPoint) -> Point { Point { x: p[0], y: p[1] } }
    if !snapshot.gap.is_finite() || snapshot.gap < 0.0 { return false; }
    let Ok(curve) = PreparedCurve::new(snapshot.curve.iter().copied().map(point).collect()) else { return false };
    let mut remaining = BTreeMap::new();
    for element in &snapshot.elements {
        let size = (element.end[0] - element.start[0]).hypot(element.end[1] - element.start[1]);
        if element.part_id.is_empty() || !size.is_finite() || size <= 0.0 || element.start.iter().chain(element.end.iter()).any(|v| !v.is_finite()) || remaining.insert((element.part_id.as_str(), element.copy), element).is_some() { return false; }
    }
    let near = |a: f64, b: f64| a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
    let mut intervals = Vec::new();
    for placement in placements {
        let Some(element) = remaining.remove(&(placement.instance.part_id.as_str(), placement.instance.copy)) else { return false };
        if element.pinned_distance.is_some_and(|pin| !near(pin, placement.distance)) { return false; }
        let source = Element { instance: InstanceId::new(0, 0), start: point(element.start), end: point(element.end) };
        let Ok(pose) = curve.placement(source, placement.distance) else { return false };
        if !near(pose.angle, placement.angle) || !near(pose.translation.x, placement.translation[0]) || !near(pose.translation.y, placement.translation[1]) { return false; }
        let half = (element.end[0] - element.start[0]).hypot(element.end[1] - element.start[1]) / 2.0;
        intervals.push((placement.distance - half, placement.distance + half));
    }
    for key in unplaced {
        let Some(element) = remaining.remove(&(key.part_id.as_str(), key.copy)) else { return false };
        if element.pinned_distance.is_some() { return false; }
    }
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    remaining.is_empty() && intervals.windows(2).all(|pair| pair[0].1 + snapshot.gap <= pair[1].0)
}

/// ✅️ Checks an owned result against the current linear plan.
pub fn linear_result_matches(snapshot: &Nest2dLinearSnapshot, result: &Nest2dLinearResult) -> bool {
    linear_result_parts_match(snapshot, result.placements.iter(), result.unplaced.iter())
}

/// 📦️ Checks that both result subsequences partition the next authored source segment.
pub fn linear_batch_matches(plan: &Nest2dLinearSnapshot, offset: usize, placements: &[Nest2dLinearPlacement], unplaced: &[Nest2dInstanceKey]) -> bool {
    let Some(end) = offset.checked_add(placements.len()).and_then(|value| value.checked_add(unplaced.len())) else { return false };
    let Some(elements) = plan.elements.get(offset..end) else { return false };
    let mut placed = placements.iter();
    let mut missing = unplaced.iter();
    let mut next_placed = placed.next();
    let mut next_missing = missing.next();
    for element in elements {
        let same = |key: &Nest2dInstanceKey| key.part_id == element.part_id && key.copy == element.copy;
        if next_placed.is_some_and(|row| same(&row.instance)) {
            let row = next_placed.expect("placement matched");
            if !row.distance.is_finite() || !row.angle.is_finite() || row.translation.iter().any(|value| !value.is_finite()) { return false; }
            next_placed = placed.next();
        } else if next_missing.is_some_and(same) {
            next_missing = missing.next();
        } else { return false; }
    }
    next_placed.is_none() && next_missing.is_none()
}

/// 🏁️ A complete accepted result and its authored source identity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dStoredLinearResult { pub run_id: String, pub source: String, pub result: Nest2dLinearResult }

/// 📦️ A bounded publication in progress, distinct from the accepted result.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest2dLinearResultStage { pub run_id: String, pub source: String, pub placement_total: u32, pub unplaced_total: u32, pub result: Nest2dLinearResult }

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
    #[state(artifact)]
    #[value(default)]
    pub waiting_reservations: Vec<Nest2dInstanceKey>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub linear_result: Option<Nest2dStoredLinearResult>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub linear_stage: Option<Nest2dLinearResultStage>,
}
//#endregion 🔖️Snapshot

//#region 🔖️Addressing
/// 🔎️ The part with `id`.
pub fn part<'a>(snapshot: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dPart> {
    snapshot.parts.iter().find(|part| part.id == id)
}

/// 📌️ Whether the given waiting copy is reserved.
pub fn is_waiting_reserved(snapshot: &Nest2dSnapshot, key: &Nest2dInstanceKey) -> bool { snapshot.waiting_reservations.binary_search(key).is_ok() }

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
/// 🔑️ The identity of a reserved waiting copy.
impl semio_os_kernel::list_delta::Keyed for Nest2dInstanceKey {
    type Key = String;
    fn key(&self) -> String { self.to_string() }
}
//#endregion 🔑️Keys

/// 🖨️ The text form of a copy key, `partId#copy`.
impl std::fmt::Display for Nest2dInstanceKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}#{}", self.part_id, self.copy)
    }
}

#[cfg(test)]
mod linear_source_tests {
    use super::*;

    #[test]
    fn batches_cover_contiguous_source_copies_in_order() {
        let element = |copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None };
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0]], elements: vec![element(0), element(1), element(2)], gap: 0.0 };
        let placement = |copy| Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy }, distance: 0.5, translation: [0.0, 0.0], angle: 0.0 };
        let missing = Nest2dInstanceKey { part_id: "beam".into(), copy: 1 };
        assert!(linear_batch_matches(&plan, 0, &[placement(0), placement(2)], &[missing.clone()]));
        assert!(linear_batch_matches(&plan, 1, &[], &[missing]));
        assert!(!linear_batch_matches(&plan, 0, &[placement(0), placement(2)], &[]));
        assert!(!linear_batch_matches(&plan, 0, &[placement(0), placement(0)], &[]));
        assert!(!linear_batch_matches(&plan, 2, &[placement(2), placement(2)], &[]));
    }

    #[test]
    fn identity_matches_independent_sha256_vectors() {
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0]], elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 1, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: None }], gap: 0.0 };
        assert_eq!(linear_source_identity(&plan), "linear-v2:19c5955ee84b590501882528739676ee11feea565e88d563e5b4784e61aa492d");
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[-0.0, 1.25], [3.5, -2.0]], elements: vec![Nest2dLinearElement { part_id: "λ".into(), copy: 9, start: [-1.0, 2.0], end: [3.0, 4.0], pinned_distance: Some(0.0) }], gap: 0.5 };
        assert_eq!(linear_source_identity(&plan), "linear-v2:36bc211219c1006675badff46d279fdd699d3cbc674af17df537e37f8cee5bef");
        let mut positive_zero = plan.clone();
        positive_zero.curve[0][0] = 0.0;
        assert_eq!(linear_source_identity(&plan), linear_source_identity(&positive_zero));
        let identity = linear_source_identity(&plan);
        let mut changed = plan.clone(); changed.curve.reverse(); assert_ne!(identity, linear_source_identity(&changed));
        let mut changed = plan.clone(); changed.elements[0].part_id.push('x'); assert_ne!(identity, linear_source_identity(&changed));
        let mut changed = plan.clone(); changed.elements[0].copy += 1; assert_ne!(identity, linear_source_identity(&changed));
        let mut changed = plan.clone(); changed.elements[0].start[0] += 1.0; assert_ne!(identity, linear_source_identity(&changed));
        let mut changed = plan.clone(); changed.elements[0].end[0] += 1.0; assert_ne!(identity, linear_source_identity(&changed));
        let mut changed = plan.clone(); changed.elements[0].pinned_distance = None; assert_ne!(identity, linear_source_identity(&changed));
        let mut changed = plan.clone(); changed.gap += 1.0; assert_ne!(identity, linear_source_identity(&changed));
        for priority in [Nest2dLinearPriority::LongestFirst, Nest2dLinearPriority::ShortestFirst] {
            let changed = Nest2dLinearSnapshot { priority, ..plan.clone() };
            assert_ne!(identity, linear_source_identity(&changed));
        }
    }
}
