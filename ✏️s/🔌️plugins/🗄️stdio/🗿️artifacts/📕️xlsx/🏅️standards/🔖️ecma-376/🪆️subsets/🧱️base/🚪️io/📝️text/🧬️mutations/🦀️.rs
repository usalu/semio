//! 📝️ Text representation codec surface for `stdio.xlsx` (mutations).

/// 📖️ Grammar include.
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::standards::v_ecma_376::subsets::base::schema::mutations::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxDiff;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::dec_cell_value_bin;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::dec_sheet_bin;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::enc_cell_value_bin;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::enc_sheet_bin;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::read_str_lp;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::binary::diff::write_str_lp;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::dec_cell_value;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::dec_sheet;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::dec_str;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::enc_cell_value;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::enc_sheet;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::io::text::diff::enc_str;
#[cfg(test)]
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
#[cfg(test)]
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use protocol::OpBinary;
use protocol::{Mutation, OpText};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
#[cfg(test)]
use semio_s_artifact_stdio_zip::opc::OpcRelationship;
#[cfg(test)]
use semio_s_artifact_stdio_zip::opc::OpcTargetMode;

pub(crate) fn enc_optional_json<T: semio_framework_value::ToValue>(name: &str, value: &Option<T>) -> String {
    value.as_ref().map_or_else(String::new, |value| format!(" {name}={}", enc_str(&semio_framework_pack_json::to_json_string(value))))
}

pub(crate) fn dec_optional_json<T: semio_framework_value::FromValue>(args: &std::collections::BTreeMap<&str, &str>, name: &str) -> Result<Option<T>, String> {
    args.get(name).map(|value| semio_framework_pack_json::from_json_str(&dec_str(value)?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())).transpose()
}

pub(crate) fn enc_json<T: semio_framework_value::ToValue>(value: &T) -> String {
    enc_str(&semio_framework_pack_json::to_json_string(value))
}

pub(crate) fn dec_json<T: semio_framework_value::FromValue>(value: &str) -> Result<T, String> {
    semio_framework_pack_json::from_json_str(&dec_str(value)?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}

pub(crate) fn enc_cell_address(address: &cell_address::XlsxCellAddress) -> String {
    enc_str(&semio_framework_pack_json::to_json_string(address))
}

pub(crate) fn dec_cell_address(value: &str) -> Result<cell_address::XlsxCellAddress, String> {
    semio_framework_pack_json::from_json_str(&dec_str(value)?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}

pub(crate) fn enc_cell_vacancy_address(address: &cell_address::XlsxCellVacancyAddress) -> String {
    enc_str(&semio_framework_pack_json::to_json_string(address))
}

pub(crate) fn dec_cell_vacancy_address(value: &str) -> Result<cell_address::XlsxCellVacancyAddress, String> {
    semio_framework_pack_json::from_json_str(&dec_str(value)?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn print_xlsx_mutation(m: &XlsxMutation) -> String {
    match m {
        XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet, index, slot }) => format!("insert-sheet sheet={}{}{}", enc_sheet(sheet), index.map_or_else(String::new, |index| format!(" index={index}")), enc_optional_json("slot", slot)),
        XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name }) => format!("remove-sheet name={}", enc_str(name)),
        XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name, new_name }) => format!("rename-sheet name={} new-name={}", enc_str(name), enc_str(new_name)),
        XlsxMutation::MoveSheet(move_sheet::MoveSheet { name, index }) => format!("move-sheet name={} index={index}", enc_str(name)),
        XlsxMutation::SetCell(set_cell::SetCell { address, value, node }) => format!("set-cell address={} value={}{}", enc_cell_address(address), enc_cell_value(value), enc_optional_json("node", node)),
        XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet, cells }) => format!("set-numeric-cells worksheet={} cells={}", enc_json(worksheet), enc_json(cells)),
        XlsxMutation::SetWorksheetPane(set_worksheet_pane::SetWorksheetPane { worksheet, workbook_view_id, revision, freeze, restore }) => format!(
            "set-worksheet-pane worksheet={} workbook-view-id={workbook_view_id} revision={} freeze={}{}",
            enc_json(worksheet), enc_str(revision), u8::from(*freeze), enc_optional_json("restore", restore),
        ),
        XlsxMutation::InsertCell(insert_cell::InsertCell { address, value, node }) => format!("insert-cell address={} value={}{}", enc_cell_vacancy_address(address), enc_cell_value(value), enc_optional_json("node", node)),
        XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row }) => format!("remove-cell address={}{}", enc_cell_address(address), if *keep_row { " keep-row=1" } else { "" }),
        XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value, index, node }) => format!("insert-shared-string value={}{}{}", enc_str(value), index.map_or_else(String::new, |index| format!(" index={index}")), enc_optional_json("node", node)),
        XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index }) => format!("remove-shared-string index={index}"),
        XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index, value, node }) => format!("set-shared-string index={index} value={}{}", enc_str(value), enc_optional_json("node", node)),
        XlsxMutation::SetRelationship(set_relationship::SetRelationship { owner, id, rel_type, target, external, index }) => format!("set-relationship owner={} id={} rel-type={} target={} external={}{}", enc_str(owner), enc_str(id), enc_str(rel_type), enc_str(target), u8::from(*external), index.map_or_else(String::new, |index| format!(" index={index}"))),
        XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner, id }) => format!("remove-relationship owner={} id={}", enc_str(owner), enc_str(id)),
        XlsxMutation::SetContentType(set_content_type::SetContentType { is_override, name, content_type, index }) => format!("set-content-type override={} name={} content-type={}{}", u8::from(*is_override), enc_str(name), enc_str(content_type), index.map_or_else(String::new, |index| format!(" index={index}"))),
        XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override, name }) => format!("remove-content-type override={} name={}", u8::from(*is_override), enc_str(name)),
        XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties { part_path, node, index }) => format!("set-calculation-properties part-path={}{}{}", enc_str(part_path), enc_optional_json("node", node), index.map_or_else(String::new, |index| format!(" index={index}"))),
        XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet, first_row, first_col, last_row, last_col, cells, restore }) => format!("replace-array-cells worksheet={} first-row={first_row} first-col={first_col} last-row={last_row} last-col={last_col} cells={}{}", enc_json(worksheet), enc_json(cells), enc_optional_json("restore", restore)),
        XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula, cache, restore }) => format!("update-array-formula address={}{}{}{}", enc_cell_address(address), formula.as_ref().map_or_else(String::new, |value| format!(" formula={}", enc_str(value))), enc_optional_json("cache", cache), enc_optional_json("restore", restore)),
        XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { worksheet, first_row, first_col, last_row, last_col, dynamic, formula }) => format!("create-array-formula worksheet={} first-row={first_row} first-col={first_col} last-row={last_row} last-col={last_col} dynamic={} formula={}", enc_json(worksheet), u8::from(*dynamic), enc_str(formula)),
        XlsxMutation::SetArrayAnchor(set_array_anchor::SetArrayAnchor { worksheet, first_row, first_col, last_row, last_col, row_index, child_index, result_revision, formula, metadata_cell, metadata_edit }) => format!(
            "set-array-anchor worksheet={} first-row={first_row} first-col={first_col} last-row={last_row} last-col={last_col} child-index={child_index} result-revision={}{}{}{}{}",
            enc_json(worksheet), enc_str(result_revision), row_index.map_or_else(String::new, |index| format!(" row-index={index}")),
            formula.as_ref().map_or_else(String::new, |value| format!(" formula={}", enc_str(value))),
            metadata_cell.map_or_else(String::new, |index| format!(" metadata-cell={index}")),
            enc_optional_json("metadata-edit", metadata_edit),
        ),
        XlsxMutation::RestoreSharedFormula(restore_shared_formula::RestoreSharedFormula { set_anchor, insert_anchor, followers, members }) => format!("restore-shared-formula followers={} members={}{}{}", enc_json(followers), enc_json(members), enc_optional_json("set-anchor", set_anchor), enc_optional_json("insert-anchor", insert_anchor)),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn parse_xlsx_mutation(line: &str) -> Result<XlsxMutation, String> {
    let (keyword, rest) = line.split_once(' ').unwrap_or((line, ""));
    let args: std::collections::BTreeMap<&str, &str> = rest.split(' ').map(|tok| tok.split_once('=').ok_or_else(|| format!("xlsx mutation: bad arg token {tok:?}"))).collect::<Result<Vec<_>, String>>()?.into_iter().collect();
    let arg = |k: &str| args.get(k).copied().ok_or_else(|| format!("xlsx mutation: missing arg '{k}' for '{keyword}'"));
    let usize_arg = |k: &str| -> Result<usize, String> { arg(k)?.parse().map_err(|e: std::num::ParseIntError| e.to_string()) };
    let u32_arg = |k: &str| -> Result<u32, String> { arg(k)?.parse().map_err(|e: std::num::ParseIntError| e.to_string()) };
    let optional_index = || -> Result<Option<usize>, String> { args.get("index").map(|value| value.parse().map_err(|e: std::num::ParseIntError| e.to_string())).transpose() };
    match keyword {
        "insert-sheet" => Ok(XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet: dec_sheet(arg("sheet")?)?, index: optional_index()?, slot: dec_optional_json(&args, "slot")? })),
        "remove-sheet" => Ok(XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: dec_str(arg("name")?)? })),
        "rename-sheet" => Ok(XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: dec_str(arg("name")?)?, new_name: dec_str(arg("new-name")?)? })),
        "move-sheet" => Ok(XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: dec_str(arg("name")?)?, index: usize_arg("index")? })),
        "set-cell" => Ok(XlsxMutation::SetCell(set_cell::SetCell { address: dec_cell_address(arg("address")?)?, value: dec_cell_value(arg("value")?)?, node: dec_optional_json(&args, "node")? })),
        "set-numeric-cells" => Ok(XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: dec_json(arg("worksheet")?)?, cells: dec_json(arg("cells")?)? })),
        "set-worksheet-pane" => {
            if args.len() != 4 + args.contains_key("restore") as usize || args.len() != rest.split(' ').count() {
                return Err("xlsx mutation: unexpected or duplicate worksheet pane arguments".into());
            }
            let freeze = match arg("freeze")? {
                "1" => true,
                "0" => false,
                other => return Err(format!("xlsx mutation: bad freeze flag {other:?}")),
            };
            Ok(XlsxMutation::SetWorksheetPane(set_worksheet_pane::SetWorksheetPane {
                worksheet: dec_json(arg("worksheet")?)?,
                workbook_view_id: u32_arg("workbook-view-id")?,
                revision: dec_str(arg("revision")?)?,
                freeze,
                restore: dec_optional_json(&args, "restore")?,
            }))
        }
        "insert-cell" => Ok(XlsxMutation::InsertCell(insert_cell::InsertCell { address: dec_cell_vacancy_address(arg("address")?)?, value: dec_cell_value(arg("value")?)?, node: dec_optional_json(&args, "node")? })),
        "remove-cell" => {
            let keep_row = match args.get("keep-row").copied() {
                None => false,
                Some("1") => true,
                Some(other) => return Err(format!("xlsx mutation: bad keep-row flag {other:?}")),
            };
            Ok(XlsxMutation::RemoveCell(remove_cell::RemoveCell { address: dec_cell_address(arg("address")?)?, keep_row }))
        }
        "insert-shared-string" => Ok(XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: dec_str(arg("value")?)?, index: optional_index()?, node: dec_optional_json(&args, "node")? })),
        "remove-shared-string" => Ok(XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: usize_arg("index")? })),
        "set-shared-string" => Ok(XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: usize_arg("index")?, value: dec_str(arg("value")?)?, node: dec_optional_json(&args, "node")? })),
        "set-relationship" => {
            let external = match arg("external")? { "1" => true, "0" => false, other => return Err(format!("xlsx mutation: bad flag {other:?}")) };
            Ok(XlsxMutation::SetRelationship(set_relationship::SetRelationship { owner: dec_str(arg("owner")?)?, id: dec_str(arg("id")?)?, rel_type: dec_str(arg("rel-type")?)?, target: dec_str(arg("target")?)?, external, index: args.get("index").map(|value| value.parse::<usize>().map_err(|error| error.to_string())).transpose()? }))
        }
        "remove-relationship" => Ok(XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner: dec_str(arg("owner")?)?, id: dec_str(arg("id")?)? })),
        "set-content-type" => {
            let is_override = match arg("override")? { "1" => true, "0" => false, other => return Err(format!("xlsx mutation: bad flag {other:?}")) };
            Ok(XlsxMutation::SetContentType(set_content_type::SetContentType { is_override, name: dec_str(arg("name")?)?, content_type: dec_str(arg("content-type")?)?, index: args.get("index").map(|value| value.parse::<usize>().map_err(|error| error.to_string())).transpose()? }))
        }
        "remove-content-type" => {
            let is_override = match arg("override")? { "1" => true, "0" => false, other => return Err(format!("xlsx mutation: bad flag {other:?}")) };
            Ok(XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override, name: dec_str(arg("name")?)? }))
        }
        "set-calculation-properties" => Ok(XlsxMutation::SetCalculationProperties(calculation_properties::SetCalculationProperties { part_path: dec_str(arg("part-path")?)?, node: dec_optional_json(&args, "node")?, index: optional_index()? })),
        "replace-array-cells" => Ok(XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet: dec_json(arg("worksheet")?)?, first_row: u32_arg("first-row")?, first_col: u32_arg("first-col")?, last_row: u32_arg("last-row")?, last_col: u32_arg("last-col")?, cells: dec_json(arg("cells")?)?, restore: dec_optional_json(&args, "restore")? })),
        "update-array-formula" => Ok(XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address: dec_cell_address(arg("address")?)?, formula: args.get("formula").map(|value| dec_str(value)).transpose()?, cache: dec_optional_json(&args, "cache")?, restore: dec_optional_json(&args, "restore")? })),
        "create-array-formula" => {
            let dynamic = match arg("dynamic")? { "1" => true, "0" => false, other => return Err(format!("xlsx mutation: bad flag {other:?}")) };
            Ok(XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { worksheet: dec_json(arg("worksheet")?)?, first_row: u32_arg("first-row")?, first_col: u32_arg("first-col")?, last_row: u32_arg("last-row")?, last_col: u32_arg("last-col")?, dynamic, formula: dec_str(arg("formula")?)? }))
        }
        "set-array-anchor" => Ok(XlsxMutation::SetArrayAnchor(set_array_anchor::SetArrayAnchor {
            worksheet: dec_json(arg("worksheet")?)?, first_row: u32_arg("first-row")?, first_col: u32_arg("first-col")?,
            last_row: u32_arg("last-row")?, last_col: u32_arg("last-col")?, child_index: usize_arg("child-index")?, result_revision: dec_str(arg("result-revision")?)?,
            row_index: args.get("row-index").map(|_| usize_arg("row-index")).transpose()?,
            formula: args.get("formula").map(|value| dec_str(value)).transpose()?,
            metadata_cell: args.get("metadata-cell").map(|_| usize_arg("metadata-cell")).transpose()?,
            metadata_edit: dec_optional_json(&args, "metadata-edit")?,
        })),
        "restore-shared-formula" => {
            let followers: Vec<set_cell::SetCell> = dec_json(arg("followers")?)?;
            let set_anchor: Option<set_cell::SetCell> = dec_optional_json(&args, "set-anchor")?;
            let insert_anchor: Option<insert_cell::InsertCell> = dec_optional_json(&args, "insert-anchor")?;
            let members: Vec<restore_shared_formula::SharedFormulaMember> = dec_json(arg("members")?)?;
            if args.len() != 3 || set_anchor.is_some() == insert_anchor.is_some() || followers.is_empty() || members.is_empty() {
                return Err("xlsx mutation: shared-formula restore requires one anchor and at least one follower".into());
            }
            if set_anchor.as_ref().is_some_and(|anchor| anchor.node.is_none()) || insert_anchor.as_ref().is_some_and(|anchor| anchor.node.is_none()) || followers.iter().any(|follower| follower.node.is_none()) {
                return Err("xlsx mutation: shared-formula restore requires exact cell nodes".into());
            }
            Ok(XlsxMutation::RestoreSharedFormula(restore_shared_formula::RestoreSharedFormula { set_anchor, insert_anchor, followers, members }))

        }
        other => Err(format!("xlsx mutation: unknown keyword {other:?}")),

    }
}

impl OpText for XlsxMutation {
    fn print_op(&self) -> String {
        print_xlsx_mutation(self)
    }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        parse_xlsx_mutation(line).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}
}
#[cfg(test)] pub use mutations_codec::*;
