//! 🎮️ Revision-bound command wire and original-source custody for the Base XLSX editor.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

/// ✏️ Native worksheet grid actions and workbook commands.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum XlsxEditorCommand {
    SetCell { sheet_name: String, row: u32, column: u32, revision: String, value: String },
    SetArrayFormula { sheet_name: String, row: u32, column: u32, revision: String, value: String, range: String },
    CreateArrayFormula { sheet_name: String, range: String, value: String },
    AddWorksheet { sheet_name: String },
    RenameWorksheet { sheet_name: String, new_name: String },
    MoveWorksheet { sheet_name: String, position: u32 },
    RemoveWorksheet { sheet_name: String },
    SetWorksheetPane { sheet_name: String, freeze: bool },
    SetWorksheetPin { relationship_id: Option<String> },
    Find { sheet_name: String, sheet_id: String, query: String },
    GoTo { sheet_name: String, sheet_id: String, row: u32, column: u32 },
}

#[path = "../📨️array-input/🦀️.rs"]
pub mod array_input;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_source as retained_source;
#[path = "🔎️lookup/🦀️.rs"]
pub mod lookup;
#[path = "array-preview.rs"]
pub mod array_preview;
#[path = "worksheet-work.rs"]
pub mod worksheet_work;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_source::array_publication;

impl XlsxEditorCommand {
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetCell { .. } => "set-cell",
            Self::SetArrayFormula { .. } => "set-array-formula",
            Self::CreateArrayFormula { .. } => "create-array-formula",
            Self::AddWorksheet { .. } => "add-worksheet",
            Self::RenameWorksheet { .. } => "rename-worksheet",
            Self::MoveWorksheet { .. } => "move-worksheet",
            Self::RemoveWorksheet { .. } => "remove-worksheet",
            Self::SetWorksheetPane { freeze: true, .. } => "freeze-top-row",
            Self::SetWorksheetPane { freeze: false, .. } => "unfreeze-panes",
            Self::SetWorksheetPin { .. } => "set-worksheet-pin",
            Self::Find { .. } => "find-cells",
            Self::GoTo { .. } => "go-to-cell",
        }
    }
}


/// 📏 Returns the exact native command wire length from its existing field headers.
pub fn xlsx_native_edit_encoded_size(command: &semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<XlsxEditorCommand>) -> Option<usize> {
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    fn varint(value: u64) -> usize { ((u64::BITS - value.leading_zeros()) as usize).div_ceil(7).max(1) }
    fn text_bytes(size: usize, text: &str) -> Option<usize> {
        size.checked_add(varint(text.len() as u64))?.checked_add(text.len())
    }
    let SnapshotEditingCommand::Native(command) = command else { return None };
    let header = 3;
    match command {
        XlsxEditorCommand::SetCell { sheet_name, row, column, revision, value }
        | XlsxEditorCommand::SetArrayFormula { sheet_name, row, column, revision, value, .. } => {
            let size = [sheet_name, revision, value].into_iter()
                .try_fold(header + varint(u64::from(*row)) + varint(u64::from(*column)), |size, text| text_bytes(size, text))?;
            if let XlsxEditorCommand::SetArrayFormula { range, .. } = command { text_bytes(size, range) } else { Some(size) }
        }
        XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value } =>
            [sheet_name, range, value].into_iter().try_fold(header, |size, text| text_bytes(size, text)),
        XlsxEditorCommand::AddWorksheet { sheet_name } | XlsxEditorCommand::RemoveWorksheet { sheet_name } | XlsxEditorCommand::SetWorksheetPane { sheet_name, .. } =>
            text_bytes(header, sheet_name),
        XlsxEditorCommand::RenameWorksheet { sheet_name, new_name } =>
            text_bytes(text_bytes(header, sheet_name)?, new_name),
        XlsxEditorCommand::MoveWorksheet { sheet_name, position } =>
            text_bytes(header + varint(u64::from(*position)), sheet_name),
        XlsxEditorCommand::SetWorksheetPin { relationship_id } => text_bytes(header, relationship_id.as_deref().unwrap_or_default()),
        XlsxEditorCommand::Find { sheet_name, sheet_id, query } => [sheet_name, sheet_id, query].into_iter().try_fold(header, |size, text| text_bytes(size, text)),
        XlsxEditorCommand::GoTo { sheet_name, sheet_id, row, column } =>
            [sheet_name, sheet_id].into_iter().try_fold(header + varint(u64::from(*row)) + varint(u64::from(*column)), |size, text| text_bytes(size, text)),
    }
}

/// 🧺 Quotes maximum Store rows before a native XLSX edit can discover affected Store rows.
pub fn xlsx_native_edit_work_items(tool_id: &str) -> usize {
    use store::os_store::one_item::{ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS, ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS};
    if matches!(tool_id, "set-cell" | "create-array-formula" | "rename-worksheet" | "move-worksheet" | "remove-worksheet") {
        ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS
    } else {
        ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS
    }
}

//#region 🔖️OpBinaryCodec
/// 🎯️ Encodes the shared bounded edit payload with distinct cell and array command kinds.
impl protocol::OpBinary for XlsxEditorCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        fn write_text(out: &mut Vec<u8>, value: &str) {
            store::pack_rt::write_varint_u64(out, value.len() as u64);
            out.extend_from_slice(value.as_bytes());
        }
        let mut out = vec![store::pack_rt::OP_BINARY_FORMAT];
        match self {
            Self::SetCell { sheet_name, row, column, revision, value } | Self::SetArrayFormula { sheet_name, row, column, revision, value, .. } => {
                let range = match self { Self::SetArrayFormula { range, .. } => Some(range), _ => None };
                out.push(u8::from(range.is_some()));
                write_text(&mut out, sheet_name);
                store::pack_rt::write_varint_u64(&mut out, *row as u64);
                store::pack_rt::write_varint_u64(&mut out, *column as u64);
                write_text(&mut out, revision);
                write_text(&mut out, value);
                if let Some(range) = range { write_text(&mut out, range); }
            }
            Self::CreateArrayFormula { sheet_name, range, value } => {
                out.push(2);
                for text in [sheet_name, range, value] { write_text(&mut out, text); }
            }
            Self::AddWorksheet { sheet_name } => {
                out.push(3);
                write_text(&mut out, sheet_name);
            }
            Self::RenameWorksheet { sheet_name, new_name } => {
                out.push(4);
                write_text(&mut out, sheet_name);
                write_text(&mut out, new_name);
            }
            Self::MoveWorksheet { sheet_name, position } => {
                out.push(5);
                write_text(&mut out, sheet_name);
                store::pack_rt::write_varint_u64(&mut out, u64::from(*position));
            }
            Self::RemoveWorksheet { sheet_name } => {
                out.push(6);
                write_text(&mut out, sheet_name);
            }
            Self::SetWorksheetPane { sheet_name, freeze } => {
                out.push(if *freeze { 10 } else { 11 });
                write_text(&mut out, sheet_name);
            }
            Self::SetWorksheetPin { relationship_id } => {
                out.push(7);
                write_text(&mut out, relationship_id.as_deref().unwrap_or_default());
            }
            Self::Find { sheet_name, sheet_id, query } => {
                out.push(8);
                for text in [sheet_name, sheet_id, query] { write_text(&mut out, text); }
            }
            Self::GoTo { sheet_name, sheet_id, row, column } => {
                out.push(9);
                for text in [sheet_name, sheet_id] { write_text(&mut out, text); }
                store::pack_rt::write_varint_u64(&mut out, u64::from(*row));
                store::pack_rt::write_varint_u64(&mut out, u64::from(*column));
            }
        }
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let mut reader = store::ByteReader::new(bytes);
        let malformed = |what: &'static str, offset: usize, detail: String| protocol::ProtocolError::Malformed { what, offset: offset as u64, detail };
        let format = reader.read_u8().map_err(|e| malformed("op format", 0, e.to_string()))?;
        if format != store::pack_rt::OP_BINARY_FORMAT {
            return Err(malformed("op format", 0, format!("unsupported format {format}")));
        }
        let read_number = |reader: &mut store::ByteReader<'_>, what| {
            let value = reader.read_varint_u64().map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            u32::try_from(value).map_err(|error| malformed(what, reader.position(), error.to_string()))
        };
        let read_text = |reader: &mut store::ByteReader<'_>, what| {
            let size = reader.read_varint_u64().map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            let size = usize::try_from(size).map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            let bytes = reader.read_bytes(size).map_err(|error| malformed(what, reader.position(), error.to_string()))?;
            String::from_utf8(bytes.to_vec()).map_err(|error| malformed(what, reader.position(), error.to_string()))
        };
        let kind = reader.read_u8().map_err(|error| malformed("command kind", reader.position(), error.to_string()))?;
        if kind > 11 { return Err(malformed("command kind", 1, format!("unsupported kind {kind}"))); }
        let sheet_name = read_text(&mut reader, "op worksheet")?;
        let command = match kind {
            2 => Self::CreateArrayFormula { sheet_name, range: read_text(&mut reader, "op array range")?, value: read_text(&mut reader, "op value")? },
            3 => Self::AddWorksheet { sheet_name },
            4 => Self::RenameWorksheet { sheet_name, new_name: read_text(&mut reader, "op new worksheet name")? },
            5 => Self::MoveWorksheet { sheet_name, position: read_number(&mut reader, "op worksheet position")? },
            6 => Self::RemoveWorksheet { sheet_name },
            7 => Self::SetWorksheetPin { relationship_id: (!sheet_name.is_empty()).then_some(sheet_name) },
            10 | 11 => Self::SetWorksheetPane { sheet_name, freeze: kind == 10 },
            8 => Self::Find { sheet_name, sheet_id: read_text(&mut reader, "op worksheet id")?, query: read_text(&mut reader, "op query")? },
            9 => {
                let sheet_id = read_text(&mut reader, "op worksheet id")?;
                let row = read_number(&mut reader, "op row")?;
                let column = read_number(&mut reader, "op column")?;
                Self::GoTo { sheet_name, sheet_id, row, column }
            },
            _ => {
                let row = read_number(&mut reader, "op row")?;
                let column = read_number(&mut reader, "op column")?;
                let revision = read_text(&mut reader, "op revision")?;
                let value = read_text(&mut reader, "op value")?;
                if kind == 0 { Self::SetCell { sheet_name, row, column, revision, value } }
                else { Self::SetArrayFormula { sheet_name, row, column, revision, value, range: read_text(&mut reader, "op array range")? } }
            }
        };
        if reader.position() != bytes.len() { return Err(malformed("op payload", reader.position(), "trailing data".into())); }
        Ok(command)
    }
}
semio_s_artifact_stdio_contract::snapshot_editing_command_roster!(XlsxEditorCommand, ["set-cell", "set-array-formula", "create-array-formula", "add-worksheet", "rename-worksheet", "move-worksheet", "remove-worksheet", "set-worksheet-pin", "find-cells", "go-to-cell", "freeze-top-row", "unfreeze-panes"]);
//#endregion 🔖️OpBinaryCodec

#[path = "📨️wire/🦀️.rs"]
pub mod array_creation_wire;
