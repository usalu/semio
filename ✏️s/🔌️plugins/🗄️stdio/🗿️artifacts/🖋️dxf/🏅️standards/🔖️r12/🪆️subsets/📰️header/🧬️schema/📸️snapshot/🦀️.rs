//! 🧬️ DxfSnapshot schema — complete per DXF R12 ASCII spec, not per codec capability.
//!
//! Ticket `26/08/10/ARTIFACT-SYSTEM-OVERHAUL-REAL-CODECS-RUNTIME-REUSE-EVOLUTION`: replaces the
//! old flat `tags: Vec<DxfTag>` passthrough model with a typed document: `$VAR`-keyed
//! [`DxfHeaderVar`] header, name-keyed [`DxfTables`] (LAYER/STYLE/LTYPE — the three table kinds
//! this codec typed-models; every other R12 table kind (VPORT/VIEW/UCS/APPID/DIMSTYLE/
//! BLOCK_RECORD) is retained verbatim in `other_tables`, never silently dropped), index-keyed
//! `blocks`, and index-keyed top-level `entities`. [`DxfEntity`] types LINE/CIRCLE/ARC/POLYLINE
//! (via the real R12 POLYLINE/VERTEX/SEQEND record group, not the R14+ LWPOLYLINE shape)/TEXT/
//! SOLID/INSERT; every other entity kind (3DFACE, POINT, DIMENSION, …) falls back to
//! `DxfEntity::Other{kind, group_codes}` — raw-retention, per the recipe's honesty rule. Every
//! typed entity/table/header-var additionally carries `unknown_group_codes`/`extra_group_codes`
//! for any group code within its own body this codec doesn't specifically model.
//!
//! [`DxfValue`] is the typed union over DXF group-code value kinds (string/integer/double/
//! point-component — the ticket's own listed kinds); `Point` combines a 10/20/30-style code
//! triplet (or 10/20 2D pair, z=0) into one 3-vector so multi-component header vars like
//! `$INSBASE`/`$EXTMIN`/`$EXTMAX` are captured losslessly under ONE name-keyed entry instead of
//! three same-named ones (a deliberate, documented divergence from a literal single-group-code
//! reading of the spec table — see the diff/mutations files' module docs and this wave's report).
//!
//! Native snapshot DSL/Pack preserve the complete owned model. Ordinary DXF ASCII file parsing
//! and printing retain their group-code representation in the explicit document codec helpers.

use crate::STDIO_DXF_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;


//#region 🔖️RawTag
/// 🏷️ One raw DXF group-code/value pair — used only as the tokenizer's intermediate unit and as
/// the raw-retention payload for whole unmodeled tables (`DxfOtherTable`). The typed model above
/// it (`DxfSnapshot`'s real fields) is the source of truth everywhere else.
#[derive(Clone, Debug, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfTag {
    pub code: i32,
    pub value: String,
}
//#endregion 🔖️RawTag

//#region 🔖️DxfValue
/// 🧮 Typed union over DXF group-code value kinds: string (codes 0-9/100-109/300-309/…),
/// integer (60-79/90-99/160-179/…), double (40-59/110-149/…), and point-component (a combined
/// 10/20/30-style triplet — see module docs). `classify_group_code_value` never produces `Point`
/// for a single raw tag; only header-var parsing manually combines an adjacent triplet into one.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum DxfValue {
    Str { value: String },
    Int { value: i64 },
    Double { value: f64 },
    Point { value: [f64; 3] },
}

impl Default for DxfValue {
    fn default() -> Self {
        DxfValue::Str { value: String::new() }
    }
}








//#endregion 🔖️DxfValue

//#region 🔖️Header
/// 🏷️ One `$VAR` header entry: `9/$NAME` followed by its primary value group code, plus (rare)
/// any additional group codes beyond a plain scalar/point that this codec still retains losslessly.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfHeaderVar {
    pub name: String,
    pub group_code: i32,
    pub value: DxfValue,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_group_codes: Vec<(i32, DxfValue)>,
}
//#endregion 🔖️Header

//#region 🔖️Tables
/// 🗂️ `LAYER` table entry — group codes 2 (name), 70 (flags), 62 (color), 6 (linetype).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfLayer {
    pub name: String,
    pub color: i32,
    pub linetype: String,
    pub flags: i32,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🗂️ `STYLE` table entry — group codes 2 (name), 70 (flags), 3 (primary font file).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfStyle {
    pub name: String,
    pub flags: i32,
    pub font_name: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🗂️ `LTYPE` table entry — group codes 2 (name), 70 (flags), 3 (description).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfLinetype {
    pub name: String,
    pub flags: i32,
    pub description: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🗂️ The three name-keyed table kinds this codec typed-models.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct DxfTables {
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<DxfLayer>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<DxfStyle>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub linetypes: Vec<DxfLinetype>,
}

/// 🕳️ Raw retention for any R12 `TABLE` kind other than LAYER/STYLE/LTYPE (VPORT, VIEW, UCS,
/// APPID, DIMSTYLE, BLOCK_RECORD, …) — this codec has no typed view for these, but every tag is
/// preserved verbatim, per the recipe's raw-retention rule.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfOtherTable {
    pub name: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<DxfTag>,
}
//#endregion 🔖️Tables

//#region 🔖️Entities
/// 📍 One `POLYLINE` vertex record — group codes 10/20/30 (point), 42 (bulge).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfVertex {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub bulge: f64,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// ✏️ `LINE` — 10/20/30 (start), 11/21/31 (end), 8 (layer).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfLine {
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🗜️ `CIRCLE` — 10/20/30 (center), 40 (radius), 8 (layer).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfCircle {
    pub center: [f64; 3],
    pub radius: f64,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🏗️ `ARC` — 10/20/30 (center), 40 (radius), 50/51 (start/end angle), 8 (layer).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfArc {
    pub center: [f64; 3],
    pub radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 📏️ `POLYLINE`/`VERTEX`.../`SEQEND` (the real R12 polyline record group — NOT the R14+
/// `LWPOLYLINE` entity, which does not exist in R12) — 70 bit 0 (closed), 8 (layer), each
/// vertex its own `DxfVertex`.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfPolyline {
    pub vertices: Vec<DxfVertex>,
    pub closed: bool,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🧭️ `TEXT` — 10/20/30 (position), 40 (height), 1 (value), 8 (layer).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfText {
    pub position: [f64; 3],
    pub height: f64,
    pub value: String,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🧊️ `SOLID` — 10/20/30, 11/21/31, 12/22/32, 13/23/33 (4 corner points), 8 (layer).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfSolid {
    pub points: [[f64; 3]; 4],
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// ➕️ `INSERT` — 2 (block name), 10/20/30 (position), 41/42/43 (scale, default 1/1/1), 50
/// (rotation), 8 (layer).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfInsert {
    pub block_name: String,
    pub position: [f64; 3],
    pub scale: [f64; 3],
    pub rotation: f64,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 📍 One `LWPOLYLINE` vertex — 10/20 (point), 42 (bulge); widths (40/41) stay in the retained codes.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfLwVertex {
    pub x: f64,
    pub y: f64,
    pub bulge: f64,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🧵️ `LWPOLYLINE` — 70 bit 0 (closed), 38 (elevation), one vertex per 10/20 pair.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfLwPolyline {
    pub vertices: Vec<DxfLwVertex>,
    pub closed: bool,
    pub elevation: f64,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🥚️ `ELLIPSE` — centre, major axis relative to the centre, axis ratio, parameter range in radians, extrusion normal.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfEllipse {
    pub center: [f64; 3],
    pub major_axis: [f64; 3],
    pub ratio: f64,
    pub start_param: f64,
    pub end_param: f64,
    pub normal: [f64; 3],
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 〰️ `SPLINE` — 70 flags (1 closed, 2 periodic, 4 rational), 71 degree, 40 knots, 10 control points, 41 weights, 11 fit points.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfSpline {
    pub degree: i64,
    pub flags: i64,
    pub knots: Vec<f64>,
    pub control_points: Vec<[f64; 3]>,
    pub weights: Vec<f64>,
    pub fit_points: Vec<[f64; 3]>,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 📃️ `MTEXT` — insertion point, 40 height, 41 box width, 50 rotation in degrees, 1/3 text with its inline formatting codes.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfMText {
    pub position: [f64; 3],
    pub height: f64,
    pub width: f64,
    pub rotation: f64,
    pub value: String,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🔺️ `3DFACE` — four corners in drawing order (the fourth repeats the third for a triangle), 70 invisible edge bits.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfFace3d {
    pub points: [[f64; 3]; 4],
    pub invisible_edges: i64,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 📌️ `POINT` — 10/20/30.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfPoint {
    pub position: [f64; 3],
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🕸️ `MESH` (subdivision mesh) — vertices, faces as zero-based vertex indices, edges with their creases, subdivision level.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfMesh {
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub edges: Vec<[usize; 2]>,
    pub creases: Vec<f64>,
    pub subdivision_level: i64,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🪩️ Polyface `POLYLINE` (70 bit 64) — vertices, faces as zero-based vertex indices and per face a bit mask of its invisible edges (empty when all are visible).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfPolyfaceMesh {
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub hidden_edges: Vec<u32>,
    pub layer: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}

/// 🕳️ Any other entity kind — raw-retained verbatim.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfOther {
    pub kind: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub group_codes: Vec<(i32, DxfValue)>,
}

/// 📐️ The entity set this codec types directly (R12 to R2018). `Other` retains any entity kind this codec
/// has no typed view for (`DIMENSION`, `HATCH`, `SHAPE`, `ATTRIB`, …) — its whole
/// group-code body verbatim, never silently dropped.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum DxfEntity {

    /// 🔤️ `LINE` — 10/20/30 (start), 11/21/31 (end), 8 (layer).
    Line(DxfLine),

    /// 〰️ `CIRCLE` — 10/20/30 (center), 40 (radius), 8 (layer).
    Circle(DxfCircle),

    /// 🌀️ `ARC` — 10/20/30 (center), 40 (radius), 50/51 (start/end angle), 8 (layer).
    Arc(DxfArc),

    /// 📈️ `POLYLINE`/`VERTEX`.../`SEQEND` (the real R12 polyline record group — NOT the R14+
    /// `LWPOLYLINE` entity, which does not exist in R12) — 70 bit 0 (closed), 8 (layer), each
    /// vertex its own `DxfVertex`.
    Polyline(DxfPolyline),

    /// 🗺️ `TEXT` — 10/20/30 (position), 40 (height), 1 (value), 8 (layer).
    Text(DxfText),

    /// 🔷️ `SOLID` — 10/20/30, 11/21/31, 12/22/32, 13/23/33 (4 corner points), 8 (layer).
    Solid(DxfSolid),

    /// 🆕️ `INSERT` — 2 (block name), 10/20/30 (position), 41/42/43 (scale, default 1/1/1), 50
    /// (rotation), 8 (layer).
    Insert(DxfInsert),

    /// 🧵️ `LWPOLYLINE`.
    LwPolyline(DxfLwPolyline),

    /// 🥚️ `ELLIPSE`.
    Ellipse(DxfEllipse),

    /// 〰️ `SPLINE`.
    Spline(DxfSpline),

    /// 📃️ `MTEXT`.
    MText(DxfMText),

    /// 🔺️ `3DFACE`.
    Face3d(DxfFace3d),

    /// 📌️ `POINT`.
    Point(DxfPoint),

    /// 🕸️ `MESH`.
    Mesh(DxfMesh),

    /// 🪩️ Polyface mesh.
    PolyfaceMesh(DxfPolyfaceMesh),

    /// 🕳️ Any other entity kind — raw-retained verbatim.
    Other(DxfOther),
}

impl DxfEntity {
    /// 🏷️ The DXF record name of this entity; a polyface mesh is a `POLYLINE`.
    pub fn kind_name(&self) -> &str {
        match self {
            Self::Line(_) => "LINE",
            Self::Circle(_) => "CIRCLE",
            Self::Arc(_) => "ARC",
            Self::Polyline(_) | Self::PolyfaceMesh(_) => "POLYLINE",
            Self::Text(_) => "TEXT",
            Self::Solid(_) => "SOLID",
            Self::Insert(_) => "INSERT",
            Self::LwPolyline(_) => "LWPOLYLINE",
            Self::Ellipse(_) => "ELLIPSE",
            Self::Spline(_) => "SPLINE",
            Self::MText(_) => "MTEXT",
            Self::Face3d(_) => "3DFACE",
            Self::Point(_) => "POINT",
            Self::Mesh(_) => "MESH",
            Self::Other(other) => &other.kind,
        }
    }

    /// 🗂️ The layer this entity lies on; empty when the file states none.
    pub fn layer(&self) -> &str {
        match self {
            Self::Line(e) => &e.layer,
            Self::Circle(e) => &e.layer,
            Self::Arc(e) => &e.layer,
            Self::Polyline(e) => &e.layer,
            Self::Text(e) => &e.layer,
            Self::Solid(e) => &e.layer,
            Self::Insert(e) => &e.layer,
            Self::LwPolyline(e) => &e.layer,
            Self::Ellipse(e) => &e.layer,
            Self::Spline(e) => &e.layer,
            Self::MText(e) => &e.layer,
            Self::Face3d(e) => &e.layer,
            Self::Point(e) => &e.layer,
            Self::Mesh(e) => &e.layer,
            Self::PolyfaceMesh(e) => &e.layer,
            Self::Other(e) => e.group_codes.iter().find_map(|(code, value)| match value { DxfValue::Str { value } if *code == 8 => Some(value.as_str()), _ => None }).unwrap_or(""),
        }
    }
}

impl DxfSpline {
    /// 〰️ Points along the curve: `steps` per knot span from degree, knots, control points and weights, else the fit points.
    /// [de Boor's algorithm](https://en.wikipedia.org/wiki/De_Boor%27s_algorithm)
    pub fn sample(&self, steps: usize) -> Vec<[f64; 3]> {
        let (degree, count) = (self.degree.clamp(0, 25) as usize, self.control_points.len());
        let knots = &self.knots;
        if degree == 0 || count <= degree || knots.len() != count + degree + 1 || knots.windows(2).any(|pair| !(pair[0] <= pair[1])) {
            return self.fit_points.clone();
        }
        let weight = |at: usize| if self.weights.len() == count { self.weights[at] } else { 1.0 };
        let homogeneous: Vec<[f64; 4]> = self.control_points.iter().enumerate().map(|(at, p)| [p[0] * weight(at), p[1] * weight(at), p[2] * weight(at), weight(at)]).collect();
        let at = |span: usize, u: f64| {
            let mut d = homogeneous[span - degree..=span].to_vec();
            for r in 1..=degree {
                for j in (r..=degree).rev() {
                    let (low, high) = (knots[j + span - degree], knots[j + 1 + span - r]);
                    let alpha = if high > low { (u - low) / (high - low) } else { 0.0 };
                    d[j] = std::array::from_fn(|k| (1.0 - alpha) * d[j - 1][k] + alpha * d[j][k]);
                }
            }
            let [x, y, z, w] = d[degree];
            [x / w, y / w, z / w]
        };
        let mut points = Vec::new();
        for span in degree..count {
            let (low, high) = (knots[span], knots[span + 1]);
            if low < high {
                let first = usize::from(!points.is_empty());
                points.extend((first..=steps.max(1)).map(|step| at(span, low + (high - low) * step as f64 / steps.max(1) as f64)));
            }
        }
        points
    }
}

impl DxfMText {
    /// 🔤️ The text without its inline formatting codes: paragraphs become line breaks, stacked fractions `a/b`, `%%c %%d %%p` their signs.
    /// [MTEXT codes](https://help.autodesk.com/view/OARX/2024/ENU/?guid=GUID-7D8BB40F-5C4E-4AE5-BD75-9ED7112E5967)
    pub fn plain_text(&self) -> String {
        let mut out = String::with_capacity(self.value.len());
        let mut chars = self.value.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' | '}' => {}
                '\\' => match chars.next() {
                    Some('P') => out.push('\n'),
                    Some('~') => out.push('\u{a0}'),
                    Some('L' | 'l' | 'O' | 'o' | 'K' | 'k' | 'N') => {}
                    Some('S') => {
                        for part in chars.by_ref().take_while(|c| *c != ';') {
                            out.push(if matches!(part, '^' | '#') { '/' } else { part });
                        }
                    }
                    Some('A' | 'C' | 'c' | 'F' | 'f' | 'H' | 'Q' | 'T' | 'W' | 'p') => {
                        chars.by_ref().find(|c| *c == ';');
                    }
                    Some(literal) => out.push(literal),
                    None => {}
                },
                '^' => match chars.next() {
                    Some('I') => out.push('\t'),
                    Some('J') => out.push('\n'),
                    Some(' ') => out.push('^'),
                    Some(other) => out.extend(['^', other]),
                    None => out.push('^'),
                },
                '%' if chars.peek() == Some(&'%') => {
                    chars.next();
                    match chars.next() {
                        Some('c' | 'C') => out.push('Ø'),
                        Some('d' | 'D') => out.push('°'),
                        Some('p' | 'P') => out.push('±'),
                        Some('%') => out.push('%'),
                        other => out.extend(['%', '%'].into_iter().chain(other)),
                    }
                }
                other => out.push(other),
            }
        }
        out
    }
}
//#endregion 🔖️Entities

//#region 🔖️Blocks
/// 🧱 One `BLOCK` — 2 (name), 10/20/30 (base point), followed by its own nested entity list up
/// to `ENDBLK`.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DxfBlock {
    pub name: String,
    pub base_point: [f64; 3],
    pub entities: Vec<DxfEntity>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_group_codes: Vec<(i32, DxfValue)>,
}
//#endregion 🔖️Blocks

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.stdio.dxf")]
pub struct DxfSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🏷️ `HEADER` section — every `$VAR`, name-keyed.
    #[state(artifact)]
    #[value(default)]
    pub header_vars: Vec<DxfHeaderVar>,
    /// 🗂️ `TABLES` section — the three typed table kinds.
    #[state(artifact)]
    #[value(default)]
    pub tables: DxfTables,
    /// 🕳️ `TABLES` section — every other table kind, raw-retained.
    #[state(artifact)]
    #[value(default)]
    pub other_tables: Vec<DxfOtherTable>,
    /// 🧱 `BLOCKS` section.
    #[state(artifact)]
    #[value(default)]
    pub blocks: Vec<DxfBlock>,
    /// 📐️ `ENTITIES` section.
    #[state(artifact)]
    #[value(default)]
    pub entities: Vec<DxfEntity>,
}

impl Default for DxfSnapshot {
    fn default() -> Self {
        Self { schema: STDIO_DXF_DOCUMENT_SCHEMA.into(), header_vars: Vec::new(), tables: DxfTables::default(), other_tables: Vec::new(), blocks: Vec::new(), entities: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Tokenizer



//#endregion 🔖️Tokenizer

//#region 🔖️HeaderCodec







//#endregion 🔖️HeaderCodec

//#region 🔖️TablesCodec















//#endregion 🔖️TablesCodec

//#region 🔖️EntityCodec













//#endregion 🔖️EntityCodec

//#region 🔖️BlocksCodec



//#endregion 🔖️BlocksCodec

//#region 🔖️DocumentCodec



//#endregion 🔖️DocumentCodec

//#region 🔖️HandcraftedArtifactCodecs



//#endregion 🔖️HandcraftedArtifactCodecs

//#region 🧪️Tests

//#endregion 🧪️Tests
