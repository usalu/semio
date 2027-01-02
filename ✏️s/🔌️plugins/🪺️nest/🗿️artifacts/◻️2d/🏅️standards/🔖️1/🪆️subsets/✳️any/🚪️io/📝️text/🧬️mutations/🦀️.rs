//! ⚡️ The single-line text opcodes of the mutations: the kebab kind and its payload value.

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
/// 📍️ The grammar's module path.
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::schema::mutations::create_part::CreatePart;
use crate::schema::mutations::delete_part::DeletePart;
use crate::schema::mutations::change_part::ChangePart;
use crate::schema::mutations::set_part_quantity::SetPartQuantity;
use crate::schema::mutations::create_stock::CreateStock;
use crate::schema::mutations::delete_stock::DeleteStock;
use crate::schema::mutations::change_stock::ChangeStock;
use crate::schema::mutations::set_stock_quantity::SetStockQuantity;
use crate::schema::mutations::change_rules::ChangeRules;
use crate::schema::mutations::change_linear::{ChangeLinear, SetLinearPins, SetLinearCurve, SetLinearSettings, SetLinearGroupGeometry};
use crate::schema::mutations::set_linear_group_quantity::SetLinearGroupQuantity;
use crate::schema::mutations::begin_linear_result::BeginLinearResult;
use crate::schema::mutations::append_linear_result::AppendLinearResult;
use crate::schema::mutations::seal_linear_result::SealLinearResult;
use crate::schema::mutations::linear_result::ClearLinearStage;
use crate::schema::mutations::linear_result::TruncateLinearStage;
use crate::schema::mutations::linear_result::UnsealLinearResult;
use crate::schema::mutations::resize_stock::ResizeStock;
use crate::schema::mutations::move_stock_anchor::MoveStockAnchor;
use crate::schema::mutations::change_placement::ChangePlacement;
use crate::schema::mutations::change_placements::ChangePlacements;
use crate::schema::mutations::change_copy_states::ChangeCopyStates;
use crate::schema::mutations::move_placements::MovePlacements;
use crate::schema::mutations::set_placements::SetPlacements;
use crate::schema::mutations::pin_placements::PinPlacements;
use crate::schema::mutations::unpin_placements::UnpinPlacements;
use crate::schema::mutations::unplace_placements::UnplacePlacements;
use crate::schema::mutations::replace_content::ReplaceContent;
use crate::schema::mutations::Nest2dMutation;
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};

/// 🪞️ The text twin of every mutation.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum)]
pub enum Nest2dOperationDsl {
    CreatePart {
        payload: DslValue,
    },
    DeletePart {
        payload: DslValue,
    },
    ChangePart {
        payload: DslValue,
    },
    SetPartQuantity { payload: DslValue },
    CreateStock {
        payload: DslValue,
    },
    DeleteStock {
        payload: DslValue,
    },
    ChangeStock {
        payload: DslValue,
    },
    SetStockQuantity { payload: DslValue },
    ChangeRules {
        payload: DslValue,
    },
    ChangeLinear {
        payload: DslValue,
    },
    SetLinearGroupQuantity { payload: DslValue },
    SetLinearPins { payload: DslValue },
    SetLinearCurve { payload: DslValue },
    SetLinearSettings { payload: DslValue },
    SetLinearGroupGeometry { payload: DslValue },
    BeginLinearResult {
        payload: DslValue,
    },
    AppendLinearResult {
        payload: DslValue,
    },
    SealLinearResult {
        payload: DslValue,
    },
    ClearLinearStage {
        payload: DslValue,
    },
    TruncateLinearStage {
        payload: DslValue,
    },
    UnsealLinearResult {
        payload: DslValue,
    },
    ResizeStock {
        payload: DslValue,
    },
    MoveStockAnchor { payload: DslValue },
    ChangePlacement {
        payload: DslValue,
    },
    ChangePlacements { payload: DslValue },
    ChangeCopyStates { payload: DslValue },
    MovePlacements {
        payload: DslValue,
    },
    SetPlacements {
        payload: DslValue,
    },
    PinPlacements {
        payload: DslValue,
    },
    UnpinPlacements {
        payload: DslValue,
    },
    UnplacePlacements {
        payload: DslValue,
    },
    ReplaceContent {
        payload: DslValue,
    },
}

/// 📤️ The twin of one mutation.
pub fn operation_to_dsl(operation: &Nest2dMutation) -> Nest2dOperationDsl {
    match operation {
        Nest2dMutation::CreatePart(payload) => Nest2dOperationDsl::CreatePart { payload: payload.to_value() },
        Nest2dMutation::DeletePart(payload) => Nest2dOperationDsl::DeletePart { payload: payload.to_value() },
        Nest2dMutation::ChangePart(payload) => Nest2dOperationDsl::ChangePart { payload: payload.to_value() },
        Nest2dMutation::SetPartQuantity(payload) => Nest2dOperationDsl::SetPartQuantity { payload: payload.to_value() },
        Nest2dMutation::CreateStock(payload) => Nest2dOperationDsl::CreateStock { payload: payload.to_value() },
        Nest2dMutation::DeleteStock(payload) => Nest2dOperationDsl::DeleteStock { payload: payload.to_value() },
        Nest2dMutation::ChangeStock(payload) => Nest2dOperationDsl::ChangeStock { payload: payload.to_value() },
        Nest2dMutation::SetStockQuantity(payload) => Nest2dOperationDsl::SetStockQuantity { payload: payload.to_value() },
        Nest2dMutation::ChangeRules(payload) => Nest2dOperationDsl::ChangeRules { payload: payload.to_value() },
        Nest2dMutation::ChangeLinear(payload) => Nest2dOperationDsl::ChangeLinear { payload: payload.to_value() },
        Nest2dMutation::SetLinearGroupGeometry(payload) => Nest2dOperationDsl::SetLinearGroupGeometry { payload: payload.to_value() },
        Nest2dMutation::SetLinearSettings(payload) => Nest2dOperationDsl::SetLinearSettings { payload: payload.to_value() },
        Nest2dMutation::SetLinearCurve(payload) => Nest2dOperationDsl::SetLinearCurve { payload: payload.to_value() },
        Nest2dMutation::SetLinearPins(payload) => Nest2dOperationDsl::SetLinearPins { payload: payload.to_value() },
        Nest2dMutation::SetLinearGroupQuantity(payload) => Nest2dOperationDsl::SetLinearGroupQuantity { payload: payload.to_value() },
        Nest2dMutation::BeginLinearResult(payload) => Nest2dOperationDsl::BeginLinearResult { payload: payload.to_value() },
        Nest2dMutation::AppendLinearResult(payload) => Nest2dOperationDsl::AppendLinearResult { payload: payload.to_value() },
        Nest2dMutation::SealLinearResult(payload) => Nest2dOperationDsl::SealLinearResult { payload: payload.to_value() },
        Nest2dMutation::ClearLinearStage(payload) => Nest2dOperationDsl::ClearLinearStage { payload: payload.to_value() },
        Nest2dMutation::TruncateLinearStage(payload) => Nest2dOperationDsl::TruncateLinearStage { payload: payload.to_value() },
        Nest2dMutation::UnsealLinearResult(payload) => Nest2dOperationDsl::UnsealLinearResult { payload: payload.to_value() },
        Nest2dMutation::ResizeStock(payload) => Nest2dOperationDsl::ResizeStock { payload: payload.to_value() },
        Nest2dMutation::MoveStockAnchor(payload) => Nest2dOperationDsl::MoveStockAnchor { payload: payload.to_value() },
        Nest2dMutation::ChangePlacement(payload) => Nest2dOperationDsl::ChangePlacement { payload: payload.to_value() },
        Nest2dMutation::ChangePlacements(payload) => Nest2dOperationDsl::ChangePlacements { payload: payload.to_value() },
        Nest2dMutation::ChangeCopyStates(payload) => Nest2dOperationDsl::ChangeCopyStates { payload: payload.to_value() },
        Nest2dMutation::MovePlacements(payload) => Nest2dOperationDsl::MovePlacements { payload: payload.to_value() },
        Nest2dMutation::SetPlacements(payload) => Nest2dOperationDsl::SetPlacements { payload: payload.to_value() },
        Nest2dMutation::PinPlacements(payload) => Nest2dOperationDsl::PinPlacements { payload: payload.to_value() },
        Nest2dMutation::UnpinPlacements(payload) => Nest2dOperationDsl::UnpinPlacements { payload: payload.to_value() },
        Nest2dMutation::UnplacePlacements(payload) => Nest2dOperationDsl::UnplacePlacements { payload: payload.to_value() },
        Nest2dMutation::ReplaceContent(payload) => Nest2dOperationDsl::ReplaceContent { payload: payload.to_value() },
    }
}

fn refused(error: ValueError) -> semio_framework_diagnostic::TextError {
    semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))
}

/// 📥️ The mutation of one twin.
pub fn operation_from_dsl(operation: Nest2dOperationDsl) -> Result<Nest2dMutation, semio_framework_diagnostic::TextError> {
    Ok(match operation {
        Nest2dOperationDsl::CreatePart { payload } => Nest2dMutation::CreatePart(CreatePart::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::DeletePart { payload } => Nest2dMutation::DeletePart(DeletePart::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangePart { payload } => Nest2dMutation::ChangePart(ChangePart::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetPartQuantity { payload } => Nest2dMutation::SetPartQuantity(SetPartQuantity::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::CreateStock { payload } => Nest2dMutation::CreateStock(CreateStock::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::DeleteStock { payload } => Nest2dMutation::DeleteStock(DeleteStock::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangeStock { payload } => Nest2dMutation::ChangeStock(ChangeStock::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetStockQuantity { payload } => Nest2dMutation::SetStockQuantity(SetStockQuantity::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangeRules { payload } => Nest2dMutation::ChangeRules(ChangeRules::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangeLinear { payload } => Nest2dMutation::ChangeLinear(ChangeLinear::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetLinearGroupGeometry { payload } => Nest2dMutation::SetLinearGroupGeometry(SetLinearGroupGeometry::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetLinearSettings { payload } => Nest2dMutation::SetLinearSettings(SetLinearSettings::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetLinearCurve { payload } => Nest2dMutation::SetLinearCurve(SetLinearCurve::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetLinearPins { payload } => Nest2dMutation::SetLinearPins(SetLinearPins::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetLinearGroupQuantity { payload } => Nest2dMutation::SetLinearGroupQuantity(SetLinearGroupQuantity::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::BeginLinearResult { payload } => Nest2dMutation::BeginLinearResult(BeginLinearResult::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::AppendLinearResult { payload } => Nest2dMutation::AppendLinearResult(AppendLinearResult::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SealLinearResult { payload } => Nest2dMutation::SealLinearResult(SealLinearResult::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ClearLinearStage { payload } => Nest2dMutation::ClearLinearStage(ClearLinearStage::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::TruncateLinearStage { payload } => Nest2dMutation::TruncateLinearStage(TruncateLinearStage::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::UnsealLinearResult { payload } => Nest2dMutation::UnsealLinearResult(UnsealLinearResult::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ResizeStock { payload } => Nest2dMutation::ResizeStock(ResizeStock::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::MoveStockAnchor { payload } => Nest2dMutation::MoveStockAnchor(MoveStockAnchor::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangePlacement { payload } => Nest2dMutation::ChangePlacement(ChangePlacement::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangePlacements { payload } => Nest2dMutation::ChangePlacements(ChangePlacements::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ChangeCopyStates { payload } => Nest2dMutation::ChangeCopyStates(ChangeCopyStates::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::MovePlacements { payload } => Nest2dMutation::MovePlacements(MovePlacements::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::SetPlacements { payload } => Nest2dMutation::SetPlacements(SetPlacements::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::PinPlacements { payload } => Nest2dMutation::PinPlacements(PinPlacements::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::UnpinPlacements { payload } => Nest2dMutation::UnpinPlacements(UnpinPlacements::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::UnplacePlacements { payload } => Nest2dMutation::UnplacePlacements(UnplacePlacements::from_value(payload).map_err(refused)?),
        Nest2dOperationDsl::ReplaceContent { payload } => Nest2dMutation::ReplaceContent(ReplaceContent::from_value(payload).map_err(refused)?),
    })
}

//#region 🔖️HandcraftedOpCodecs
impl protocol::OpText for Nest2dOperationDsl {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown nest2d mutation line '{line}' / unbekannte nest2d-Mutationszeile '{line}'"), semio_framework_diagnostic::TextSpan::at(1, 1)))
    }

    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(key, _)| key == &keyword).map(|(_, spec)| *spec).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

impl protocol::OpText for Nest2dMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        operation_from_dsl(<Nest2dOperationDsl as protocol::OpText>::parse_op(line)?)
    }

    fn print_op(&self) -> String {
        <Nest2dOperationDsl as protocol::OpText>::print_op(&operation_to_dsl(self))
    }
}
//#endregion 🔖️HandcraftedOpCodecs

/// 📖️ Parses one mutation line.
pub fn parse_op(line: &str) -> Result<Nest2dMutation, semio_framework_diagnostic::TextError> {
    <Nest2dMutation as protocol::OpText>::parse_op(line)
}

/// 🖨️ Prints one mutation as a single line.
pub fn print_op(operation: &Nest2dMutation) -> String {
    protocol::OpText::print_op(operation)
}

/// 🌉️ Decodes, diffs, applies and inverts one vector through the production codecs and reports it as JSON.
/// @see semio_os_store_mutation_report::mutation_report_json
pub fn nest2d_mutation_report_json(base_json: &str, mutation_json: &str, after_json: &str) -> Result<String, String> {
    semio_os_store_mutation_report::mutation_report_json::<crate::schema::snapshot::Nest2dSnapshot, Nest2dMutation>(base_json, mutation_json, after_json)
}
