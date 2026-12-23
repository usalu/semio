//! ⚡️ Bitmap artifact — the mutation vocabulary's single-line TEXT opcodes + grammar.
//!
//! One keyword per `BitmapMutation` variant, in the `KINDS` order the catalog
//! (`../../../🔮️oracles/🔣️.json`) declares. The operation twin exists for the same reason the
//! snapshot's does: the schema tree states WHAT a mutation is, this facet states how it is spelled.

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::schema::mutations::add_palette_color::AddPaletteColor;
use crate::schema::mutations::change_model::ChangeModel;
use crate::schema::mutations::change_palette_color::ChangePaletteColor;
use crate::schema::mutations::change_seed::ChangeSeed;
use crate::schema::mutations::change_solver::ChangeSolver;
use crate::schema::mutations::paint_input_stroke::{BitmapStrokePoint, PaintInputStroke};
use crate::schema::mutations::pin_pixel::PinPixel;
use crate::schema::mutations::pin_solution::PinSolution;
use crate::schema::mutations::restore_pins::RestorePins;
use crate::schema::mutations::restrict_pixels::RestrictPixels;
use crate::schema::snapshot::{BitmapHeuristic, BitmapPinnedPixel, BitmapPixel, BitmapRestart, BitmapRestartKind, BitmapRestrictedPixel, BitmapSolver};
use crate::schema::mutations::remove_palette_color::RemovePaletteColor;
use crate::schema::mutations::resize_input::ResizeInput;
use crate::schema::mutations::resize_output::ResizeOutput;
use crate::schema::mutations::set_input_pixels::SetInputPixels;
use crate::schema::mutations::unpin_pixel::UnpinPixel;
use crate::schema::mutations::BitmapMutation;
use crate::standards::v1::subsets::any::io::text::snapshot::{color_from_dsl, color_to_dsl, BitmapColorDsl};

//#region 🔖️OpTextMirror
/// 📏️ The most allowed-colour rows one restriction batch may carry: sixteen per cell of the largest output.
pub(crate) const RESTRICTION_ROWS_MAXIMUM: usize = 512 * 512 * 16;

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned)]
pub enum BitmapOperationDsl {
    ChangeSeed {
        seed: u64,
    },
    ResizeInput {
        width: u32,
        height: u32,
    },
    SetInputPixels {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        pixels: String,
    },
    AddPaletteColor {
        index: usize,
        #[dsl(block)]
        color: BitmapColorDsl,
    },
    ChangePaletteColor {
        index: usize,
        #[dsl(block)]
        color: BitmapColorDsl,
    },
    RemovePaletteColor {
        index: usize,
    },
    ResizeOutput {
        width: u32,
        height: u32,
        periodic: bool,
    },
    ChangeModel {
        pattern_size: u32,
        symmetry: u32,
        periodic_input: bool,
        ground: Option<u32>,
    },
    PinPixel {
        x: u32,
        y: u32,
        color: u32,
    },
    UnpinPixel {
        x: u32,
        y: u32,
    },
    PaintInputStroke {
        color: u32,
        xs: Vec<u32>,
        ys: Vec<u32>,
    },
    PinSolution { xs: Vec<u32>, ys: Vec<u32>, colors: Vec<u32> },
    RestorePins { xs: Vec<u32>, ys: Vec<u32>, colors: Vec<u32> },
    ChangeSolver {
        heuristic: BitmapHeuristic,
        max_backtracks: Option<u64>,
        restart: BitmapRestartKind,
        restart_base: Option<u64>,
        restart_factor: Option<f64>,
        max_attempts: u32,
    },
    RestrictPixels { cell_xs: Vec<u32>, cell_ys: Vec<u32>, xs: Vec<u32>, ys: Vec<u32>, colors: Vec<u32> },
}

pub fn operation_to_dsl(operation: &BitmapMutation) -> BitmapOperationDsl {
    match operation {
        BitmapMutation::ChangeSeed(ChangeSeed { seed }) => BitmapOperationDsl::ChangeSeed { seed: *seed },
        BitmapMutation::ResizeInput(ResizeInput { width, height }) => BitmapOperationDsl::ResizeInput { width: *width, height: *height },
        BitmapMutation::SetInputPixels(SetInputPixels { x, y, width, height, pixels }) => BitmapOperationDsl::SetInputPixels { x: *x, y: *y, width: *width, height: *height, pixels: super::snapshot::encode_base64(pixels) },
        BitmapMutation::AddPaletteColor(AddPaletteColor { index, color }) => BitmapOperationDsl::AddPaletteColor { index: *index, color: color_to_dsl(color) },
        BitmapMutation::ChangePaletteColor(ChangePaletteColor { index, color }) => BitmapOperationDsl::ChangePaletteColor { index: *index, color: color_to_dsl(color) },
        BitmapMutation::RemovePaletteColor(RemovePaletteColor { index }) => BitmapOperationDsl::RemovePaletteColor { index: *index },
        BitmapMutation::ResizeOutput(ResizeOutput { width, height, periodic }) => BitmapOperationDsl::ResizeOutput { width: *width, height: *height, periodic: *periodic },
        BitmapMutation::ChangeModel(ChangeModel { pattern_size, symmetry, periodic_input, ground }) => BitmapOperationDsl::ChangeModel { pattern_size: *pattern_size, symmetry: *symmetry, periodic_input: *periodic_input, ground: *ground },
        BitmapMutation::PinPixel(PinPixel { x, y, color }) => BitmapOperationDsl::PinPixel { x: *x, y: *y, color: *color },
        BitmapMutation::UnpinPixel(UnpinPixel { x, y }) => BitmapOperationDsl::UnpinPixel { x: *x, y: *y },
        BitmapMutation::PaintInputStroke(PaintInputStroke { points, color }) => BitmapOperationDsl::PaintInputStroke { color: *color, xs: points.iter().map(|point| point.x).collect(), ys: points.iter().map(|point| point.y).collect() },
        BitmapMutation::PinSolution(PinSolution { pins }) => BitmapOperationDsl::PinSolution { xs: pins.iter().map(|pin| pin.x).collect(), ys: pins.iter().map(|pin| pin.y).collect(), colors: pins.iter().map(|pin| pin.color).collect() },
        BitmapMutation::RestorePins(RestorePins { pins }) => BitmapOperationDsl::RestorePins { xs: pins.iter().map(|pin| pin.x).collect(), ys: pins.iter().map(|pin| pin.y).collect(), colors: pins.iter().map(|pin| pin.color).collect() },
        BitmapMutation::ChangeSolver(ChangeSolver { solver }) => BitmapOperationDsl::ChangeSolver { heuristic: solver.heuristic, max_backtracks: solver.max_backtracks, restart: solver.restart.kind, restart_base: solver.restart.base, restart_factor: solver.restart.factor, max_attempts: solver.max_attempts },
        BitmapMutation::RestrictPixels(RestrictPixels { cells, allowed }) => BitmapOperationDsl::RestrictPixels { cell_xs: cells.iter().map(|cell| cell.x).collect(), cell_ys: cells.iter().map(|cell| cell.y).collect(), xs: allowed.iter().map(|row| row.x).collect(), ys: allowed.iter().map(|row| row.y).collect(), colors: allowed.iter().map(|row| row.color).collect() },
    }
}

pub fn operation_from_dsl(operation: BitmapOperationDsl) -> Result<BitmapMutation,semio_framework_value::ValueError> {
    Ok(match operation {
        BitmapOperationDsl::ChangeSeed { seed } => BitmapMutation::ChangeSeed(ChangeSeed { seed }),
        BitmapOperationDsl::ResizeInput { width, height } => BitmapMutation::ResizeInput(ResizeInput { width, height }),
        BitmapOperationDsl::SetInputPixels { x, y, width, height, pixels } => BitmapMutation::SetInputPixels(SetInputPixels { x, y, width, height, pixels: super::snapshot::decode_pixel_text(&pixels)? }),
        BitmapOperationDsl::AddPaletteColor { index, color } => BitmapMutation::AddPaletteColor(AddPaletteColor { index, color: color_from_dsl(&color) }),
        BitmapOperationDsl::ChangePaletteColor { index, color } => BitmapMutation::ChangePaletteColor(ChangePaletteColor { index, color: color_from_dsl(&color) }),
        BitmapOperationDsl::RemovePaletteColor { index } => BitmapMutation::RemovePaletteColor(RemovePaletteColor { index }),
        BitmapOperationDsl::ResizeOutput { width, height, periodic } => BitmapMutation::ResizeOutput(ResizeOutput { width, height, periodic }),
        BitmapOperationDsl::ChangeModel { pattern_size, symmetry, periodic_input, ground } => BitmapMutation::ChangeModel(ChangeModel { pattern_size, symmetry, periodic_input, ground }),
        BitmapOperationDsl::PinPixel { x, y, color } => BitmapMutation::PinPixel(PinPixel { x, y, color }),
        BitmapOperationDsl::UnpinPixel { x, y } => BitmapMutation::UnpinPixel(UnpinPixel { x, y }),
        BitmapOperationDsl::PaintInputStroke { color, xs, ys } => BitmapMutation::PaintInputStroke(PaintInputStroke { points: xs.into_iter().zip(ys).map(|(x, y)| BitmapStrokePoint { x, y }).collect(), color }),
        BitmapOperationDsl::PinSolution { xs, ys, colors } => BitmapMutation::PinSolution(PinSolution { pins: pin_rows_from_dsl(xs, ys, colors, 512 * 512)? }),
        BitmapOperationDsl::RestorePins { xs, ys, colors } => BitmapMutation::RestorePins(RestorePins { pins: pin_rows_from_dsl(xs, ys, colors, 512 * 512)? }),
        BitmapOperationDsl::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => BitmapMutation::ChangeSolver(ChangeSolver { solver: BitmapSolver { heuristic, max_backtracks, restart: BitmapRestart { kind: restart, base: restart_base, factor: restart_factor }, max_attempts } }),
        BitmapOperationDsl::RestrictPixels { cell_xs, cell_ys, xs, ys, colors } => {
            if cell_xs.len() != cell_ys.len() || cell_xs.len() > 512 * 512 {
                return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "cell columns differ or exceed the schema capacity"));
            }
            let allowed = pin_rows_from_dsl(xs, ys, colors, RESTRICTION_ROWS_MAXIMUM)?.into_iter().map(|row| BitmapRestrictedPixel { x: row.x, y: row.y, color: row.color }).collect();
            BitmapMutation::RestrictPixels(RestrictPixels { cells: cell_xs.into_iter().zip(cell_ys).map(|(x, y)| BitmapPixel { x, y }).collect(), allowed })
        }
    })
}
/// 📏️ Parallel wire columns describe exactly one complete list, never a truncated zip.
fn pin_rows_from_dsl(xs: Vec<u32>, ys: Vec<u32>, colors: Vec<u32>, limit: usize) -> Result<Vec<BitmapPinnedPixel>, semio_framework_value::ValueError> {
    if xs.len() != ys.len() || xs.len() != colors.len() || xs.len() > limit {
        return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "pin batch columns differ or exceed the schema capacity"));
    }
    Ok(xs.into_iter().zip(ys).zip(colors).map(|((x, y), color)| BitmapPinnedPixel { x, y, color }).collect())
}
//#endregion 🔖️OpTextMirror

//#region 🔖️HandcraftedOpCodecs
/// ⚡️ Handcrafted `OpText` — `dsl::DslOps`/`dsl::DslEnum` emit `DslVariants` only.
impl protocol::OpText for BitmapOperationDsl {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown bitmap mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

/// ⚡️ `BitmapMutation`'s compact single-line op encoding, bridged through the twin above.
impl protocol::OpText for BitmapMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        operation_from_dsl(<BitmapOperationDsl as protocol::OpText>::parse_op(line)?).map_err(|e|semio_framework_diagnostic::TextError::new(e.kind,e.to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }

    fn print_op(&self) -> String {
        <BitmapOperationDsl as protocol::OpText>::print_op(&operation_to_dsl(self))
    }
}
//#endregion 🔖️HandcraftedOpCodecs

/// 📖️ Parses one `.wfcbitmap` mutation line.
pub fn parse_op(line: &str) -> Result<BitmapMutation, semio_framework_diagnostic::TextError> {
    <BitmapMutation as protocol::OpText>::parse_op(line)
}

/// 🖨️ Prints one `BitmapMutation` back to its single-line form.
pub fn print_op(operation: &BitmapMutation) -> String {
    protocol::OpText::print_op(operation)
}

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse_op`/`print_op` speak.
pub type BitmapMutationText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::diff::BitmapDiff;
use crate::schema::snapshot::BitmapSnapshot;
use protocol::Mutation;
use semio_framework_value_derive::{FromValue, ToValue};
use crate::standards::v1::subsets::any::schema::mutations::add_palette_color::add_palette_color;
use crate::standards::v1::subsets::any::schema::mutations::change_model::change_model;
use crate::standards::v1::subsets::any::schema::mutations::change_palette_color::change_palette_color;
use crate::standards::v1::subsets::any::schema::mutations::change_seed::change_seed;
use crate::standards::v1::subsets::any::schema::mutations::paint_input_stroke::{paint_input_stroke, stroke_cells, stroke_extent, BitmapStrokePoint, BITMAP_STROKE_MAXIMUM_POINTS};
use crate::standards::v1::subsets::any::schema::mutations::pin_pixel::pin_pixel;
use crate::standards::v1::subsets::any::schema::mutations::remove_palette_color::remove_palette_color;
use crate::standards::v1::subsets::any::schema::mutations::resize_input::resize_input;
use crate::standards::v1::subsets::any::schema::mutations::resize_output::resize_output;
use crate::standards::v1::subsets::any::schema::mutations::set_input_pixels::set_input_pixels;
use crate::standards::v1::subsets::any::schema::mutations::unpin_pixel::unpin_pixel;

/// 🌉️ The language-neutral report of one committed specification vector — decoded, diffed, applied and inverted
/// through this subset's production JSON codec and `Mutation` implementation — that the `mutate-bitmap` case's
/// subject half judges with `law::vector`. Its signature names only `str`, so a generated test host reaches it.
/// @see semio_os_store_mutation_report::mutation_report_json
pub fn bitmap_mutation_report_json(base_json: &str, mutation_json: &str, after_json: &str) -> Result<String, String> {
    semio_os_store_mutation_report::mutation_report_json::<BitmapSnapshot, BitmapMutation>(base_json, mutation_json, after_json)
}
}
pub use mutations_codec::*;
