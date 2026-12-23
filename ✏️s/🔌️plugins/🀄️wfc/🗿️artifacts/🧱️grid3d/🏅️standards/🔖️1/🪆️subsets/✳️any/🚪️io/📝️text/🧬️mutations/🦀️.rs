//! ⚡️ `s.wfc.grid3d` — the mutation vocabulary's single-line TEXT opcodes + grammar. One keyword per
//! `Grid3dMutation` variant, in the `KINDS` order the oracle catalog declares.
//!
//! The dispatch enum derives `dsl::Mutations` (one unnamed field per variant), which emits no
//! keyworded record, so this leaf carries a flat `Grid3dOperationDsl` mirror converted at the
//! `OpText`/`OpBinary` boundary only — every field is a local type that already binds
//! `dsl::DslField`, so no twin RECORD is needed, only a twin ENUM.

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::schema::mutations::change_cell_sizes::ChangeCellSizes;
use crate::schema::mutations::change_periodicity::ChangePeriodicity;
use crate::schema::mutations::change_rule::ChangeRule;
use crate::schema::mutations::change_seed::ChangeSeed;
use crate::schema::mutations::change_solver::ChangeSolver;
use crate::schema::mutations::change_tile_label::ChangeTileLabel;
use crate::schema::mutations::rename_tile::RenameTile;
use crate::schema::mutations::change_tile_media::ChangeTileMedia;
use crate::schema::mutations::change_tile_weight::ChangeTileWeight;
use crate::schema::mutations::create_rule::CreateRule;
use crate::schema::mutations::create_tile::CreateTile;
use crate::schema::mutations::delete_rule::DeleteRule;
use crate::schema::mutations::delete_tile::DeleteTile;
use crate::schema::mutations::mask_cell::MaskCell;
use crate::schema::mutations::pin_cell::PinCell;
use crate::schema::mutations::resize_grid::ResizeGrid;
use crate::schema::mutations::restrict_cell::RestrictCell;
use crate::schema::mutations::replace_content::{Grid3dContent, ReplaceContent};
use crate::schema::mutations::set_cell_pins::SetCellPins;
use semio_framework_dsl_record::{
    BorrowedDslField, BorrowedShape, DslField, FieldValue, Shape,
    receiving::owned::{DslOwnedReceivingField, NativeSourceOrigin, NativeSourceReceiving, invalid},
};
use semio_framework_value::{
    DslValue, FromValue, ToValue, ValueError,
    native_decoding::{NativeReceive, owned::{NativeMappedReceiver, NativeReceiveMap}},
};
use crate::schema::mutations::unrestrict_cell::UnrestrictCell;
use crate::schema::mutations::unmask_cell::UnmaskCell;
use crate::schema::mutations::unpin_cell::UnpinCell;
use crate::schema::mutations::Grid3dMutation;
use crate::schema::snapshot::{Grid3dAxis, Grid3dCell, Grid3dDirection, Grid3dHeuristic, Grid3dPinnedCell, Grid3dRestart, Grid3dRestrictedCell, Grid3dRule, Grid3dTile, Grid3dTileMedia};

//#region 🔖️WireContent
/// 📦️ The replaced content as one DSL value; a value that is no content decodes to none, which the diff refuses.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct WireContent(Option<Grid3dContent>);

/// 🧾️ Takes the content's DSL value out of a received field.
pub struct ValueOrigin;

impl NativeSourceOrigin<DslValue> for ValueOrigin {
    const RECORD_FIELD: Option<u16> = None;

    fn check(field: &Option<FieldValue>) -> Result<(), ValueError> {
        match field { Some(FieldValue::Value(_)) => Ok(()), _ => Err(invalid()) }
    }

    fn extract(field: &mut Option<FieldValue>) -> Result<DslValue, ValueError> {
        Self::check(field)?;
        let Some(FieldValue::Value(value)) = field.take() else { unreachable!() };
        Ok(value)
    }
}

impl NativeReceiveMap<Option<Grid3dContent>> for WireContent {
    fn from_native(content: Option<Grid3dContent>) -> Self { Self(content) }
}

impl NativeReceive<DslValue> for WireContent {
    type Receiver = NativeMappedReceiver<DslValue, Option<Grid3dContent>, Self>;
    fn receiver() -> Self::Receiver { Self::Receiver::new() }
}

impl DslOwnedReceivingField for WireContent {
    type Cursor = NativeSourceReceiving<DslValue, Self, ValueOrigin>;
    fn receiving_cursor() -> Self::Cursor { Self::Cursor::default() }
}

impl BorrowedDslField for WireContent {
    const SHAPE: BorrowedShape = BorrowedShape::Value;
}

impl DslField for WireContent {
    fn shape() -> Shape { Shape::Value }

    fn to_value(&self) -> FieldValue { FieldValue::Value(self.0.to_value()) }

    fn from_value(field: &FieldValue) -> Result<Self, String> {
        let FieldValue::Value(value) = field else { return Err("expected grid 3D document content / Inhalt eines 3D-Raster-Dokuments erwartet".into()); };
        Option::<Grid3dContent>::from_value(value.clone()).map(Self).map_err(ValueError::into_message)
    }
}
//#endregion 🔖️WireContent

//#region 🔖️OpTextMirror
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned)]
pub enum Grid3dOperationDsl {
    ChangeSeed {
        seed: u64,
    },
    ResizeGrid {
        width: u32,
        height: u32,
        depth: u32,
    },
    ChangeCellSizes {
        axis: Grid3dAxis,
        sizes: Vec<f64>,
    },
    ChangePeriodicity {
        periodic_x: bool,
        periodic_y: bool,
        periodic_z: bool,
    },
    CreateTile {
        #[dsl(block)]
        tile: Grid3dTile,
    },
    DeleteTile {
        id: String,
    },
    ChangeTileWeight {
        tile_id: String,
        weight: f64,
    },
    ChangeTileMedia {
        tile_id: String,
        #[dsl(statements, block)]
        media: Grid3dTileMedia,
    },
    CreateRule {
        #[dsl(block)]
        rule: Grid3dRule,
    },
    DeleteRule {
        id: String,
    },
    PinCell {
        #[dsl(block)]
        pinned: Grid3dPinnedCell,
    },
    UnpinCell {
        x: u32,
        y: u32,
        z: u32,
    },
    MaskCell {
        #[dsl(block)]
        cell: Grid3dCell,
    },
    UnmaskCell {
        x: u32,
        y: u32,
        z: u32,
    },
    ChangeRule {
        id: String,
        tile_a_id: String,
        tile_b_id: String,
        direction: Grid3dDirection,
        allowed: bool,
    },
    ChangeTileLabel {
        id: String,
        label: Option<String>,
    },
    RenameTile {
        id: String,
        new_id: String,
    },
    ChangeSolver {
        heuristic: Grid3dHeuristic,
        max_backtracks: Option<u64>,
        restart: Grid3dRestart,
        max_attempts: u32,
    },
    RestrictCell {
        #[dsl(block)]
        restricted: Grid3dRestrictedCell,
    },
    UnrestrictCell {
        x: u32,
        y: u32,
        z: u32,
    },
    SetCellPins {
        layout: String,
        first: u32,
        pins: String,
    },
    ReplaceContent {
        content: WireContent,
    },
}

pub fn operation_to_dsl(operation: &Grid3dMutation) -> Grid3dOperationDsl {
    match operation {
        Grid3dMutation::ChangeSeed(ChangeSeed { seed }) => Grid3dOperationDsl::ChangeSeed { seed: *seed },
        Grid3dMutation::ResizeGrid(ResizeGrid { width, height, depth }) => Grid3dOperationDsl::ResizeGrid { width: *width, height: *height, depth: *depth },
        Grid3dMutation::ChangeCellSizes(ChangeCellSizes { axis, sizes }) => Grid3dOperationDsl::ChangeCellSizes { axis: *axis, sizes: sizes.clone() },
        Grid3dMutation::ChangePeriodicity(ChangePeriodicity { periodic_x, periodic_y, periodic_z }) => Grid3dOperationDsl::ChangePeriodicity { periodic_x: *periodic_x, periodic_y: *periodic_y, periodic_z: *periodic_z },
        Grid3dMutation::CreateTile(CreateTile { tile }) => Grid3dOperationDsl::CreateTile { tile: tile.clone() },
        Grid3dMutation::DeleteTile(DeleteTile { id }) => Grid3dOperationDsl::DeleteTile { id: id.clone() },
        Grid3dMutation::ChangeTileWeight(ChangeTileWeight { tile_id, weight }) => Grid3dOperationDsl::ChangeTileWeight { tile_id: tile_id.clone(), weight: *weight },
        Grid3dMutation::ChangeTileMedia(ChangeTileMedia { tile_id, media }) => Grid3dOperationDsl::ChangeTileMedia { tile_id: tile_id.clone(), media: media.clone() },
        Grid3dMutation::CreateRule(CreateRule { rule }) => Grid3dOperationDsl::CreateRule { rule: rule.clone() },
        Grid3dMutation::DeleteRule(DeleteRule { id }) => Grid3dOperationDsl::DeleteRule { id: id.clone() },
        Grid3dMutation::PinCell(PinCell { pinned }) => Grid3dOperationDsl::PinCell { pinned: pinned.clone() },
        Grid3dMutation::UnpinCell(UnpinCell { x, y, z }) => Grid3dOperationDsl::UnpinCell { x: *x, y: *y, z: *z },
        Grid3dMutation::MaskCell(MaskCell { cell }) => Grid3dOperationDsl::MaskCell { cell: *cell },
        Grid3dMutation::UnmaskCell(UnmaskCell { x, y, z }) => Grid3dOperationDsl::UnmaskCell { x: *x, y: *y, z: *z },
        Grid3dMutation::ChangeRule(ChangeRule { id, tile_a_id, tile_b_id, direction, allowed }) => Grid3dOperationDsl::ChangeRule { id: id.clone(), tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone(), direction: *direction, allowed: *allowed },
        Grid3dMutation::ChangeTileLabel(ChangeTileLabel { id, label }) => Grid3dOperationDsl::ChangeTileLabel { id: id.clone(), label: label.clone() },
        Grid3dMutation::RenameTile(RenameTile { id, new_id }) => Grid3dOperationDsl::RenameTile { id: id.clone(), new_id: new_id.clone() },
        Grid3dMutation::ChangeSolver(ChangeSolver { heuristic, max_backtracks, restart, max_attempts }) => Grid3dOperationDsl::ChangeSolver { heuristic: *heuristic, max_backtracks: *max_backtracks, restart: restart.clone(), max_attempts: *max_attempts },
        Grid3dMutation::RestrictCell(RestrictCell { restricted }) => Grid3dOperationDsl::RestrictCell { restricted: restricted.clone() },
        Grid3dMutation::SetCellPins(SetCellPins { layout, first, pins }) => Grid3dOperationDsl::SetCellPins { layout: layout.clone(), first: *first, pins: pins.clone() },
        Grid3dMutation::ReplaceContent(ReplaceContent { content }) => Grid3dOperationDsl::ReplaceContent { content: WireContent(Some(content.clone())) },
        Grid3dMutation::UnrestrictCell(UnrestrictCell { x, y, z }) => Grid3dOperationDsl::UnrestrictCell { x: *x, y: *y, z: *z },
    }
}

pub fn operation_from_dsl(operation: Grid3dOperationDsl) -> Grid3dMutation {
    match operation {
        Grid3dOperationDsl::ChangeSeed { seed } => Grid3dMutation::ChangeSeed(ChangeSeed { seed }),
        Grid3dOperationDsl::ResizeGrid { width, height, depth } => Grid3dMutation::ResizeGrid(ResizeGrid { width, height, depth }),
        Grid3dOperationDsl::ChangeCellSizes { axis, sizes } => Grid3dMutation::ChangeCellSizes(ChangeCellSizes { axis, sizes }),
        Grid3dOperationDsl::ChangePeriodicity { periodic_x, periodic_y, periodic_z } => Grid3dMutation::ChangePeriodicity(ChangePeriodicity { periodic_x, periodic_y, periodic_z }),
        Grid3dOperationDsl::CreateTile { tile } => Grid3dMutation::CreateTile(CreateTile { tile }),
        Grid3dOperationDsl::DeleteTile { id } => Grid3dMutation::DeleteTile(DeleteTile { id }),
        Grid3dOperationDsl::ChangeTileWeight { tile_id, weight } => Grid3dMutation::ChangeTileWeight(ChangeTileWeight { tile_id, weight }),
        Grid3dOperationDsl::ChangeTileMedia { tile_id, media } => Grid3dMutation::ChangeTileMedia(ChangeTileMedia { tile_id, media }),
        Grid3dOperationDsl::CreateRule { rule } => Grid3dMutation::CreateRule(CreateRule { rule }),
        Grid3dOperationDsl::DeleteRule { id } => Grid3dMutation::DeleteRule(DeleteRule { id }),
        Grid3dOperationDsl::PinCell { pinned } => Grid3dMutation::PinCell(PinCell { pinned }),
        Grid3dOperationDsl::UnpinCell { x, y, z } => Grid3dMutation::UnpinCell(UnpinCell { x, y, z }),
        Grid3dOperationDsl::MaskCell { cell } => Grid3dMutation::MaskCell(MaskCell { cell }),
        Grid3dOperationDsl::UnmaskCell { x, y, z } => Grid3dMutation::UnmaskCell(UnmaskCell { x, y, z }),
        Grid3dOperationDsl::ChangeRule { id, tile_a_id, tile_b_id, direction, allowed } => Grid3dMutation::ChangeRule(ChangeRule { id, tile_a_id, tile_b_id, direction, allowed }),
        Grid3dOperationDsl::ChangeTileLabel { id, label } => Grid3dMutation::ChangeTileLabel(ChangeTileLabel { id, label }),
        Grid3dOperationDsl::RenameTile { id, new_id } => Grid3dMutation::RenameTile(RenameTile { id, new_id }),
        Grid3dOperationDsl::ChangeSolver { heuristic, max_backtracks, restart, max_attempts } => Grid3dMutation::ChangeSolver(ChangeSolver { heuristic, max_backtracks, restart, max_attempts }),
        Grid3dOperationDsl::RestrictCell { restricted } => Grid3dMutation::RestrictCell(RestrictCell { restricted }),
        Grid3dOperationDsl::SetCellPins { layout, first, pins } => Grid3dMutation::SetCellPins(SetCellPins { layout, first, pins }),
        Grid3dOperationDsl::ReplaceContent { content } => Grid3dMutation::ReplaceContent(ReplaceContent { content: content.0.unwrap_or_default() }),
        Grid3dOperationDsl::UnrestrictCell { x, y, z } => Grid3dMutation::UnrestrictCell(UnrestrictCell { x, y, z }),
    }
}
//#endregion 🔖️OpTextMirror

//#region 🔖️HandcraftedOpCodecs
/// ⚡️ Handcrafted `OpText` — `dsl::DslEnum` emits `DslVariants` only (P6).
impl protocol::OpText for Grid3dOperationDsl {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown wfc grid3d mutation line '{line}' / unbekannte wfc-grid3d-Mutationszeile '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(candidate, _)| candidate == &keyword).map(|(_, spec)| *spec).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

/// ⚡️ `Grid3dMutation`'s compact single-line op encoding, bridged through the twin above.
impl protocol::OpText for Grid3dMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        Ok(operation_from_dsl(<Grid3dOperationDsl as protocol::OpText>::parse_op(line)?))
    }

    fn print_op(&self) -> String {
        <Grid3dOperationDsl as protocol::OpText>::print_op(&operation_to_dsl(self))
    }
}
//#endregion 🔖️HandcraftedOpCodecs

/// 📖️ Parses one `.wfcgrid3d` mutation line.
pub fn parse_op(line: &str) -> Result<Grid3dMutation, semio_framework_diagnostic::TextError> {
    <Grid3dMutation as protocol::OpText>::parse_op(line)
}

/// 🖨️ Prints one `Grid3dMutation` back to its single-line form.
pub fn print_op(operation: &Grid3dMutation) -> String {
    protocol::OpText::print_op(operation)
}

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse_op`/`print_op` speak.
pub type Grid3dMutationText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::diff::Grid3dDiff;
use crate::schema::snapshot::Grid3dSnapshot;
use protocol::Mutation;
use semio_framework_value_derive::{FromValue, ToValue};
use crate::standards::v1::subsets::any::schema::mutations::change_cell_sizes::change_cell_sizes;
use crate::standards::v1::subsets::any::schema::mutations::change_periodicity::change_periodicity;
use crate::standards::v1::subsets::any::schema::mutations::change_seed::change_seed;
use crate::standards::v1::subsets::any::schema::mutations::change_tile_media::change_tile_media;
use crate::standards::v1::subsets::any::schema::mutations::change_tile_weight::change_tile_weight;
use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::delete_rule::delete_rule;
use crate::standards::v1::subsets::any::schema::mutations::delete_tile::delete_tile;
use crate::standards::v1::subsets::any::schema::mutations::mask_cell::mask_cell;
use crate::standards::v1::subsets::any::schema::mutations::pin_cell::pin_cell;
use crate::standards::v1::subsets::any::schema::mutations::resize_grid::resize_grid;
use crate::standards::v1::subsets::any::schema::mutations::unmask_cell::unmask_cell;
use crate::standards::v1::subsets::any::schema::mutations::unpin_cell::unpin_cell;

/// 🌉️ The language-neutral report of one committed specification vector — decoded, diffed, applied and inverted
/// through this subset's production JSON codec and `Mutation` implementation — that the `mutate-grid3d` case's
/// subject half judges with `law::vector`. Its signature names only `str`, so a generated test host reaches it.
/// @see semio_os_store_mutation_report::mutation_report_json
pub fn grid3d_mutation_report_json(base_json: &str, mutation_json: &str, after_json: &str) -> Result<String, String> {
    semio_os_store_mutation_report::mutation_report_json::<Grid3dSnapshot, Grid3dMutation>(base_json, mutation_json, after_json)
}
}
pub use mutations_codec::*;
