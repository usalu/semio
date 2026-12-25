//! 📜️ WFC 2D artifact — textual document grammar surface + laws (constitutional: dsl).
//!
//! The `*Dsl` types below are LOCAL structural twins of the schema tree's own records rather than
//! derives on those records directly, for one measured reason: `Wfc2dTile::media` is a
//! data-carrying enum (`Wfc2dTileMedia`), which the record grammar has no field shape for. The twin
//! carries it as `dsl::DslValue` — the engine's own schema-less literal — and bridges at the
//! boundary through `semio_framework_value::ToValue::to_value`/`semio_framework_value::FromValue::from_value`, which are defined for every
//! `ToValue`/`FromValue` type. The remaining records are twinned for symmetry, so ONE file states
//! this subset's whole text grammar instead of scattering `#[dsl]` attributes across a schema file
//! that must stay representation-free (assembly's `params: SemioValue` precedent).

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::schema::snapshot::{Wfc2dBitmapMedia, Wfc2dImageMedia, Wfc2dRestart, Wfc2dRule, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dSnapshot, Wfc2dSolver, Wfc2dTile, Wfc2dTileMedia, Wfc2dVectorMedia, WFC_2D_DOCUMENT_SCHEMA};

//#region 🔖️DslMirror
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned)]
pub struct Wfc2dSlotDsl {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[dsl(key = "pinned")]
    pub pinned_tile_id: Option<String>,
    #[dsl(key = "allowed")]
    pub allowed_tile_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned)]
pub struct Wfc2dSlotEdgeDsl {
    pub id: String,
    pub from_slot_id: String,
    pub to_slot_id: String,
    pub relation: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord)]
pub struct Wfc2dTileDsl {
    pub id: String,
    pub label: Option<String>,
    pub weight: f64,
    pub media: semio_framework_value::DslValue,
}

impl Default for Wfc2dTileDsl {
    fn default() -> Self {
        Self { id: String::new(), label: None, weight: 1.0, media: semio_framework_value::DslValue::Null }
    }
}

#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned)]
pub struct Wfc2dRuleDsl {
    pub id: String,
    pub tile_a_id: String,
    pub tile_b_id: String,
    pub relation: Option<String>,
    pub allowed: bool,
}

pub fn slot_to_dsl(slot: &Wfc2dSlot) -> Wfc2dSlotDsl {
    Wfc2dSlotDsl { id: slot.id.clone(), x: slot.x, y: slot.y, width: slot.width, height: slot.height, pinned_tile_id: slot.pinned_tile_id.clone(), allowed_tile_ids: slot.allowed_tile_ids.clone() }
}

pub fn slot_from_dsl(slot: Wfc2dSlotDsl) -> Wfc2dSlot {
    Wfc2dSlot { id: slot.id, x: slot.x, y: slot.y, width: slot.width, height: slot.height, pinned_tile_id: slot.pinned_tile_id, allowed_tile_ids: slot.allowed_tile_ids }
}

pub fn edge_to_dsl(edge: &Wfc2dSlotEdge) -> Wfc2dSlotEdgeDsl {
    Wfc2dSlotEdgeDsl { id: edge.id.clone(), from_slot_id: edge.from_slot_id.clone(), to_slot_id: edge.to_slot_id.clone(), relation: edge.relation.clone() }
}

pub fn edge_from_dsl(edge: Wfc2dSlotEdgeDsl) -> Wfc2dSlotEdge {
    Wfc2dSlotEdge { id: edge.id, from_slot_id: edge.from_slot_id, to_slot_id: edge.to_slot_id, relation: edge.relation }
}

/// 🖼️ `media` is the one field that cannot be a derive: see this file's own docstring. A value that
/// refuses to project is `Null`, never a silent drop — `Wfc2dTileMedia::Empty` IS this field's
/// default, so the twin says exactly what the record says.
pub fn tile_to_dsl(tile: &Wfc2dTile) -> Wfc2dTileDsl {
    Wfc2dTileDsl { id: tile.id.clone(), label: tile.label.clone(), weight: tile.weight, media: semio_framework_value::ToValue::to_value(&tile.media) }
}

pub fn tile_from_dsl(tile: Wfc2dTileDsl) -> Result<Wfc2dTile, semio_framework_diagnostic::TextError> {
    let media: Wfc2dTileMedia = match tile.media {
        semio_framework_value::DslValue::Null => Wfc2dTileMedia::default(),
        other => semio_framework_value::FromValue::from_value(other).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, format!("invalid tile media: {error} / ungültiges Kachelmedium: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?,
    };
    Ok(Wfc2dTile { id: tile.id, label: tile.label, weight: tile.weight, media })
}

pub fn rule_to_dsl(rule: &Wfc2dRule) -> Wfc2dRuleDsl {
    Wfc2dRuleDsl { id: rule.id.clone(), tile_a_id: rule.tile_a_id.clone(), tile_b_id: rule.tile_b_id.clone(), relation: rule.relation.clone(), allowed: rule.allowed }
}

pub fn rule_from_dsl(rule: Wfc2dRuleDsl) -> Wfc2dRule {
    Wfc2dRule { id: rule.id, tile_a_id: rule.tile_a_id, tile_b_id: rule.tile_b_id, relation: rule.relation, allowed: rule.allowed }
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(id = "wfc.wfc2d", layout = "lines")]
pub(crate) struct Wfc2dSnapshotDsl {
    schema: String,
    seed: u64,
    heuristic: String,
    max_backtracks: Option<u64>,
    restart_kind: String,
    restart_base: Option<u64>,
    restart_factor: Option<f64>,
    max_attempts: u64,
    #[dsl(table)]
    slots: Vec<Wfc2dSlotDsl>,
    #[dsl(table)]
    edges: Vec<Wfc2dSlotEdgeDsl>,
    #[dsl(table)]
    tiles: Vec<Wfc2dTileDsl>,
    #[dsl(table)]
    rules: Vec<Wfc2dRuleDsl>,
}

impl Default for Wfc2dSnapshotDsl {
    fn default() -> Self {
        Self { schema: WFC_2D_DOCUMENT_SCHEMA.into(), seed: 0, heuristic: "weighted-entropy".into(), max_backtracks: None, restart_kind: "never".into(), restart_base: None, restart_factor: None, max_attempts: 1, slots: Vec::new(), edges: Vec::new(), tiles: Vec::new(), rules: Vec::new() }
    }
}
//#endregion 🔖️DslMirror

//#region 🔖️HandcraftedArtifactCodecs
/// ✉️ Handcrafted `ArtifactDsl`/`ArtifactPack` — the derive stopped emitting these traits, so every
/// artifact states its own envelope discipline.
impl pack::snapshot::ArtifactDsl for Wfc2dSnapshotDsl {
    const EXTENSION: &'static str = "wfc2d";
    fn envelope_id() -> &'static str {
        "wfc.wfc2d"
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}



pub(crate) fn wfc2d_document_to_dsl(document: &Wfc2dSnapshot) -> Wfc2dSnapshotDsl {
    Wfc2dSnapshotDsl {
        schema: document.schema.clone(),
        seed: document.seed,
        heuristic: document.solver.heuristic.as_str().into(),
        max_backtracks: document.solver.max_backtracks,
        restart_kind: document.solver.restart.kind.as_str().into(),
        restart_base: document.solver.restart.base,
        restart_factor: document.solver.restart.factor,
        max_attempts: u64::from(document.solver.max_attempts),
        slots: document.slots.iter().map(slot_to_dsl).collect(),
        edges: document.edges.iter().map(edge_to_dsl).collect(),
        tiles: document.tiles.iter().map(tile_to_dsl).collect(),
        rules: document.rules.iter().map(rule_to_dsl).collect(),
    }
}

/// ⚙️ The validated solver settings the flat snapshot twin carries.
pub(crate) fn solver_from_dsl(parsed: &Wfc2dSnapshotDsl) -> Result<Wfc2dSolver, semio_framework_diagnostic::TextError> {
    Wfc2dSolver::from_parts(&parsed.heuristic, parsed.max_backtracks, &parsed.restart_kind, parsed.restart_base, parsed.restart_factor, parsed.max_attempts)
        .map_err(|reason| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, reason.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub(crate) fn wfc2d_document_from_dsl(parsed: Wfc2dSnapshotDsl) -> Result<Wfc2dSnapshot, semio_framework_diagnostic::TextError> {
    let solver = solver_from_dsl(&parsed)?;
    Ok(Wfc2dSnapshot {
        schema: parsed.schema,
        seed: parsed.seed,
        solver,
        slots: parsed.slots.into_iter().map(slot_from_dsl).collect(),
        edges: parsed.edges.into_iter().map(edge_from_dsl).collect(),
        tiles: parsed.tiles.into_iter().map(tile_from_dsl).collect::<Result<Vec<_>, _>>()?,
        rules: parsed.rules.into_iter().map(rule_from_dsl).collect(),
    })
}

impl pack::snapshot::ArtifactDsl for Wfc2dSnapshot {
    const EXTENSION: &'static str = "wfc2d";
    fn envelope_id() -> &'static str {
        "wfc.wfc2d"
    }

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        wfc2d_document_from_dsl(<Wfc2dSnapshotDsl as pack::snapshot::ArtifactDsl>::parse_dsl(text)?)
    }

    fn print_dsl(&self) -> String {
        <Wfc2dSnapshotDsl as pack::snapshot::ArtifactDsl>::print_dsl(&wfc2d_document_to_dsl(self))
    }
}


//#endregion 🔖️HandcraftedArtifactCodecs

/// 📖️ Parses `.wfc2d` DSL text into a `Wfc2dSnapshot`.
pub fn parse_dsl(text: &str) -> Result<Wfc2dSnapshot, semio_framework_diagnostic::TextError> {
    <Wfc2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

/// 🖨️ Prints a `Wfc2dSnapshot` back to `.wfc2d` DSL text.
pub fn print_dsl(document: &Wfc2dSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(document)
}

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type Wfc2dSnapshotText = String;
//#endregion 🚚️Carrier

#[path="🛬️native/🦀️.rs"]
pub(crate) mod controlled_native;
pub(crate)use controlled_native::{decode_sqlite_snapshot_native,encode_sqlite_snapshot_native};
