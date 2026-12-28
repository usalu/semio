//! 🧭️ The details-pane vocabulary of the XLSX editor: which JSON-pointer edit raises which concrete kind.
//!
//! The table [`EDIT_RULES`] is empty: a workbook is edited through the nodes of its XML parts, and [`special`] reads what the addressed part is.
//! - In a worksheet, an edit at or below a `<c>` element raises `set-cell` carrying the edited element verbatim; inserting or removing a `<c>` child of a
//!   `<row>` raises `insert-cell` / `remove-cell` at the cell's reference.
//! - In the shared strings, an edit at or below an `<si>` raises `set-shared-string`; inserting or removing an `<si>` child raises
//!   `insert-shared-string` / `remove-shared-string` at its table position.
//! - In the workbook, changing the `name` of a `<sheet>` raises `rename-sheet`, inserting a named `<sheet>` raises `insert-sheet` (an empty sheet at that position)
//!   and removing a `<sheet>` raises `remove-sheet`.
//! - In the workbook, moving a `<sheet>` child within `<sheets>` raises `move-sheet`: the sheets are reordered and every positional reference follows its sheet.
//!
//! Every other node (rows, columns, styles, merged ranges, the other parts, the OPC layer) has no kind and is refused. A move of anything but a sheet and every key rename is refused with a
//! reason of its own ([`xlsx_edit_fault_notices`] localizes it): a shared string is addressed by its position, a cell by its address, a package entry has no order, and the keys of the
//! workbook tree are fixed by the file format (a sheet's name is an attribute VALUE, edited through `setSnapshotValue`, never a key).

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::inventory::sheet_relationship_attribute_index;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address, insert_cell, insert_shared_string, insert_sheet, move_sheet, opc_layer, remove_cell, remove_content_type, remove_relationship, remove_shared_string, set_cell, set_content_type, set_relationship, set_shared_string, XlsxMutation};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{xlsx_remove_sheet_mutations, xlsx_rename_sheet_mutations, xlsx_with_recalculated_caches};

#[path = "projections.rs"]
mod projections;
use projections::{inserted_cell_coordinates, node_cell_value, part_role, shared_string_position, shared_string_text, sheet_element_name, PartRole};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_stdio_zip::opc::OpcRelationship;
use semio_s_artifact_stdio_contract::editing::{edited_subtree, EditRules, SnapshotEditError, SnapshotEditEvent};

/// 🪪️ Gives each authored worksheet an operation-scoped relationship identity carried by its mutation.
pub fn finalize_sheet_identities(mut emit: semio_plugin::Emit<XlsxMutation>, snapshot: &XlsxSnapshot, operation: &semio_plugin::AppOperationContext) -> Result<semio_plugin::Emit<XlsxMutation>, semio_plugin::Fault> {
    let mut ids = Vec::new();
    for (ordinal, mutation) in emit.artifact_mutations.iter_mut().enumerate() {
        let XlsxMutation::InsertSheet(insert) = mutation else { continue };
        let slot = insert.slot.as_mut().ok_or_else(|| semio_plugin::Fault::from("worksheet insertion has no minted slot"))?;
        let id = operation.entity_id("rId", &format!("worksheet-{ordinal}"))?;
        let workbook = snapshot.workbook_part_path().ok_or_else(|| semio_plugin::Fault::from("workbook relationship is missing"))?;
        if snapshot.opc.relationships_for(&workbook).iter().any(|relationship| relationship.id == id) || ids.contains(&id) {
            return Err(semio_plugin::Fault::from("worksheet relationship identity is already in use"));
        }
        let old = &slot.relationship.id;
        let index = sheet_relationship_attribute_index(snapshot, &workbook, &slot.entry)
            .map_err(semio_plugin::Fault::from)?
            .ok_or_else(|| semio_plugin::Fault::from("worksheet relationship attribute is missing"))?;
        let XmlNode::Element { attrs, .. } = &mut slot.entry else { return Err(semio_plugin::Fault::from("worksheet entry is missing")) };
        let attribute = attrs.get_mut(index).filter(|attribute| &attribute.value == old)
            .ok_or_else(|| semio_plugin::Fault::from("worksheet relationship attribute no longer matches the slot"))?;
        attribute.value = id.clone();
        for write in &mut emit.interaction_writes {
            if write.domain != crate::worksheet_pin::SHEETS_DOMAIN { continue; }
            for target in &mut write.targets {
                if target.granularity == crate::worksheet_pin::windows::SHEET_GRANULARITY && &target.id == old {
                    target.id = id.clone();
                }
            }
        }
        slot.relationship.id = id.clone();
        ids.push(id);
    }
    Ok(emit)
}

/// 📚 No document field has a kind of its own: parts and nodes are resolved by [`special`].
pub const EDIT_RULES: EditRules = EditRules { entities: &[], inserts: &[], removes: &[] };

fn refusal(pointer: &str, message: impl Into<String>) -> SnapshotEditError {
    SnapshotEditError::new("stdio.snapshot-edit.schema-invalid", pointer, message)
}

fn unsupported(pointer: &str, message: impl Into<String>) -> SnapshotEditError {
    SnapshotEditError::new("stdio.snapshot-edit.unsupported-path", pointer, message)
}

const SHARED_STRING_UNMOVABLE: &str = "stdio.xlsx.snapshot-edit.shared-string-unmovable";
const CELL_UNMOVABLE: &str = "stdio.xlsx.snapshot-edit.cell-unmovable";
const WORKBOOK_NODE_UNMOVABLE: &str = "stdio.xlsx.snapshot-edit.workbook-node-unmovable";
const SHEET_MOVE_TARGET: &str = "stdio.xlsx.snapshot-edit.sheet-move-target";
const PACKAGE_ENTRY_UNMOVABLE: &str = "stdio.xlsx.snapshot-edit.package-entry-unmovable";
const PART_UNMOVABLE: &str = "stdio.xlsx.snapshot-edit.part-unmovable";
const KEY_UNRENAMABLE: &str = "stdio.xlsx.snapshot-edit.key-unrenamable";
pub const ARRAY_RANGE_REQUIRED: &str = "stdio.xlsx.array-partial";
pub const ARRAY_RANGE_REQUIRED_EN: &str = "Select the whole range and edit its first cell to change the array formula.";
pub const ARRAY_RANGE_REQUIRED_DE: &str = "Wählen Sie den ganzen Bereich aus und bearbeiten Sie seine erste Zelle, um die Matrixformel zu ändern.";
pub(super) const ARRAY_CREATE_RANGE: (&str, &str, &str) = ("stdio.xlsx.array-create-range", "Enter a valid array range such as B2:B4.", "Geben Sie einen gültigen Matrixbereich wie B2:B4 ein.");
pub(super) const ARRAY_CREATE_FORMULA: (&str, &str, &str) = ("stdio.xlsx.array-create-formula", "Enter a formula beginning with =.", "Geben Sie eine Formel ein, die mit = beginnt.");
pub(super) const ARRAY_CREATE_UNAVAILABLE: (&str, &str, &str) = ("stdio.xlsx.array-create-unavailable", "Choose a range of vacant, unmerged cells outside any existing array.", "Wählen Sie freie, nicht verbundene Zellen außerhalb vorhandener Matrixbereiche.");
pub(super) const ARRAY_CREATE_SHEET: (&str, &str, &str) = ("stdio.xlsx.array-create-sheet", "Enter the name of an existing worksheet.", "Geben Sie den Namen eines vorhandenen Arbeitsblatts ein.");
pub const ARRAY_COPY_RANGE_REQUIRED: &str = "stdio.xlsx.clipboard.array-partial";
pub const ARRAY_COPY_RANGE_REQUIRED_EN: &str = "Select the whole array formula range to copy it.";
pub(super) const CLIPBOARD_DISJOINT_SELECTION: &str = "stdio.xlsx.clipboard.disjoint-selection";
pub(super) const CLIPBOARD_DISJOINT_SELECTION_EN: &str = "Select one continuous block of cells to copy or cut.";
pub(super) const LOCKED_WORKSHEET_CELL: (&str, &str, &str) = ("stdio.xlsx.worksheet-cell-protected", "The selected worksheet cells are protected.", "Die ausgewählten Arbeitsblattzellen sind geschützt.");
pub(super) const MERGED_CELL_ANCHOR: (&str, &str, &str) = ("stdio.xlsx.merged-cell-anchor", "Edit the first cell of the merged range.", "Bearbeiten Sie die erste Zelle des verbundenen Bereichs.");

/// 📢️ Returns localized XLSX fault notices alongside the shared stdio notices.
pub fn xlsx_edit_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        let own = [
            (ARRAY_RANGE_REQUIRED, ARRAY_RANGE_REQUIRED_EN, ARRAY_RANGE_REQUIRED_DE),
            ARRAY_CREATE_RANGE,
            ARRAY_CREATE_FORMULA,
            ARRAY_CREATE_UNAVAILABLE,
            ARRAY_CREATE_SHEET,
            MERGED_CELL_ANCHOR,
            LOCKED_WORKSHEET_CELL,
            (ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN, "Wählen Sie zum Kopieren den ganzen Matrixformelbereich aus."),
            (CLIPBOARD_DISJOINT_SELECTION, CLIPBOARD_DISJOINT_SELECTION_EN, "Wählen Sie zum Kopieren oder Ausschneiden einen zusammenhängenden Zellbereich aus."),
            (SHARED_STRING_UNMOVABLE, "A shared string cannot be moved: cells refer to it by its position in the table.", "Eine gemeinsame Zeichenfolge kann nicht verschoben werden: Zellen verweisen über ihre Position in der Tabelle darauf."),
            (CELL_UNMOVABLE, "Rows and cells cannot be moved here: a worksheet places them by their address, such as B7, not by their order.", "Zeilen und Zellen können hier nicht verschoben werden: Ein Arbeitsblatt platziert sie über ihre Adresse, etwa B7, nicht über ihre Reihenfolge."),
            (WORKBOOK_NODE_UNMOVABLE, "Only worksheets can be reordered in a workbook.", "In einer Arbeitsmappe lassen sich nur Arbeitsblätter umordnen."),
            (SHEET_MOVE_TARGET, "A worksheet can only be moved to another position among the worksheets.", "Ein Arbeitsblatt lässt sich nur an eine andere Position unter den Arbeitsblättern verschieben."),
            (PACKAGE_ENTRY_UNMOVABLE, "The order of package relationships and content types has no meaning, so they cannot be moved.", "Die Reihenfolge von Paketbeziehungen und Inhaltstypen hat keine Bedeutung, daher können sie nicht verschoben werden."),
            (PART_UNMOVABLE, "This part has a fixed structure; its entries cannot be moved.", "Dieser Teil hat eine feste Struktur; seine Einträge können nicht verschoben werden."),
            (KEY_UNRENAMABLE, "The names inside a workbook are fixed by the file format. To rename a worksheet, change its name value.", "Die Namen innerhalb einer Arbeitsmappe legt das Dateiformat fest. Um ein Arbeitsblatt umzubenennen, ändere seinen Namenswert."),
        ];
        semio_s_artifact_stdio_contract::editing::snapshot_edit_fault_notices().iter().cloned().chain(own.into_iter().chain(super::workbook_commands::FAULT_NOTICES).map(|(code, en, de)| (code, LocalizedLabel::native(en, de)))).collect()
    });
    NOTICES.as_slice()
}

fn event_path(event: &SnapshotEditEvent) -> Option<&str> {
    match event {
        SnapshotEditEvent::SetValue { path, .. } | SnapshotEditEvent::InsertValue { path, .. } | SnapshotEditEvent::RemoveValue { path } | SnapshotEditEvent::MoveValue { path, .. } | SnapshotEditEvent::RenameKey { path, .. } => Some(path),
        SnapshotEditEvent::ReplaceSource { .. } => None,
    }
}

fn node_at<'a>(root: &'a XmlNode, path: &[usize], pointer: &str) -> Result<&'a XmlNode, SnapshotEditError> {
    path.iter().try_fold(root, |node, index| match node {
        XmlNode::Element { children, .. } => children.get(*index).ok_or_else(|| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("child {index} is outside the {} children", children.len()))),
        _ => Err(refusal(pointer, "the pointer descends through a node that is not an element")),
    })
}

fn locate<'a>(tail: &'a [&'a str], pointer: &str) -> Result<(Vec<usize>, &'a [&'a str]), SnapshotEditError> {
    let mut node = Vec::new();
    let mut rest = tail;
    while rest.len() >= 3 && rest[0] == "children" {
        node.push(rest[1].parse().map_err(|_| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("'{}' is no child position", rest[1])))?);
        rest = &rest[2..];
    }
    Ok((node, rest))
}

fn child_position(segment: &str, length: usize, pointer: &str, insert: bool) -> Result<usize, SnapshotEditError> {
    let at = if insert && segment == "-" { length } else { segment.parse().map_err(|_| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("'{segment}' is no child position")))? };
    if at > length || (!insert && at == length) {
        return Err(SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("position {at} is outside the {length} children")));
    }
    Ok(at)
}

fn decode_node(value: &DslValue, pointer: &str) -> Result<XmlNode, SnapshotEditError> {
    XmlNode::from_value(value.clone()).map_err(|error| refusal(pointer, error.to_string()))
}

fn edited_node(node: &XmlNode, prefix: &str, event: &SnapshotEditEvent, pointer: &str) -> Result<XmlNode, SnapshotEditError> {
    decode_node(&edited_subtree(&node.to_value(), prefix, event)?, pointer)
}

struct Located<'a> {
    event: &'a SnapshotEditEvent,
    pointer: &'a str,
    snapshot: &'a XlsxSnapshot,
    part_row: usize,
    part_path: &'a str,
    root: &'a XmlNode,
    path: Vec<usize>,
    rest: &'a [&'a str],
}

impl Located<'_> {
    fn prefix(&self, path: &[usize]) -> String {
        format!("/xmlParts/{}/document/root{}", self.part_row, path.iter().map(|index| format!("/children/{index}")).collect::<String>())
    }

    fn list_row(&self) -> Option<&str> {
        match self.rest {
            ["children", position] => Some(position),
            _ => None,
        }
    }
}

fn worksheet_edit(at: &Located<'_>, sheet: &str) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let pointer = at.pointer;
    let map = |message: String| refusal(pointer, message);
    if at.path.len() >= 3 {
        let cell_path = &at.path[..3];
        let cell = node_at(at.root, cell_path, pointer)?;
        let address = cell_address::xlsx_cell_address_at_path(at.snapshot, at.part_path, cell_path.to_vec()).map_err(map)?;
        if address.local_name != "c" {
            return Ok(None);
        }
        let patched = edited_node(cell, &at.prefix(cell_path), at.event, pointer)?;
        if patched == *cell {
            return Ok(Some(Vec::new()));
        }
        let value = node_cell_value(at.snapshot, at.part_path, &cell_path[..2], &patched).map_err(|message| refusal(pointer, message))?;
        return Ok(Some(vec![XlsxMutation::SetCell(set_cell::SetCell { address, value, node: Some(patched) })]));
    }
    let (Some(position), 2) = (at.list_row(), at.path.len()) else { return Ok(None) };
    let row = node_at(at.root, &at.path, pointer)?;
    let XmlNode::Element { children, .. } = row else { return Err(refusal(pointer, "the addressed row is not an element")) };
    let cell_path = |index: usize| [at.path.as_slice(), &[index]].concat();
    match at.event {
        SnapshotEditEvent::InsertValue { value, .. } => {
            let index = child_position(position, children.len(), pointer, true)?;
            let node = decode_node(value, pointer)?;
            let worksheet = cell_address::xlsx_worksheet_address(at.snapshot, sheet).map_err(map)?;
            let Some((&row_index, sheet_data)) = at.path.split_last() else { unreachable!() };
            if worksheet.part_path != at.part_path || worksheet.node_path.as_slice() != sheet_data {
                return Ok(None);
            }
            let (row, column) = inserted_cell_coordinates(at.root, &worksheet, row_index, index, &node).map_err(map)?;
            let placement = Some(cell_address::XlsxCellPlacement { index, unanchor_next: false });
            let address = cell_address::XlsxCellVacancyAddress { worksheet, row, column, placement };
            let value = node_cell_value(at.snapshot, at.part_path, &at.path, &node).map_err(|message| refusal(pointer, message))?;
            Ok(Some(vec![XlsxMutation::InsertCell(insert_cell::InsertCell { address, value, node: Some(node) })]))
        }
        SnapshotEditEvent::RemoveValue { .. } => {
            let index = child_position(position, children.len(), pointer, false)?;
            let address = cell_address::xlsx_cell_address_at_path(at.snapshot, at.part_path, cell_path(index)).map_err(map)?;
            if address.local_name != "c" {
                return Ok(None);
            }
            Ok(Some(vec![XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row: false })]))
        }
        SnapshotEditEvent::SetValue { value, .. } => {
            let index = child_position(position, children.len(), pointer, false)?;
            let node = decode_node(value, pointer)?;
            if children[index] == node {
                return Ok(Some(Vec::new()));
            }
            let address = cell_address::xlsx_cell_address_at_path(at.snapshot, at.part_path, cell_path(index)).map_err(map)?;
            if address.local_name != "c" {
                return Ok(None);
            }
            let value = node_cell_value(at.snapshot, at.part_path, &at.path, &node).map_err(|message| refusal(pointer, message))?;
            Ok(Some(vec![XlsxMutation::SetCell(set_cell::SetCell { address, value, node: Some(node) })]))
        }
        SnapshotEditEvent::MoveValue { .. } | SnapshotEditEvent::RenameKey { .. } | SnapshotEditEvent::ReplaceSource { .. } => Ok(None),
    }
}

fn shared_strings_edit(at: &Located<'_>) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let pointer = at.pointer;
    let map = |message: String| refusal(pointer, message);
    let XmlNode::Element { children: entries, .. } = at.root else { return Err(refusal(pointer, "the shared strings part has no element root")) };
    if let (Some(position), true) = (at.list_row(), at.path.is_empty()) {
        return match at.event {
            SnapshotEditEvent::InsertValue { value, .. } => {
                let physical = child_position(position, entries.len(), pointer, true)?;
                let node = decode_node(value, pointer)?;
                let (index, _) = shared_string_position(at.snapshot, physical).map_err(map)?;
                let text = shared_string_text(at.snapshot, &node).map_err(|message| refusal(pointer, message))?;
                Ok(Some(vec![XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: text, index: Some(index), node: Some(node) })]))
            }
            SnapshotEditEvent::RemoveValue { .. } => {
                let physical = child_position(position, entries.len(), pointer, false)?;
                let (index, is_entry) = shared_string_position(at.snapshot, physical).map_err(map)?;
                if !is_entry {
                    return Err(unsupported(pointer, "only a shared string entry is removed"));
                }
                Ok(Some(vec![XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index })]))
            }
            SnapshotEditEvent::SetValue { value, .. } => {
                let physical = child_position(position, entries.len(), pointer, false)?;
                set_entry(at, physical, decode_node(value, pointer)?)
            }
            SnapshotEditEvent::MoveValue { .. } | SnapshotEditEvent::RenameKey { .. } | SnapshotEditEvent::ReplaceSource { .. } => Ok(None),
        };
    }
    let Some(&physical) = at.path.first() else { return Ok(None) };
    let entry = node_at(at.root, &at.path[..1], pointer)?;
    let patched = edited_node(entry, &at.prefix(&at.path[..1]), at.event, pointer)?;
    set_entry(at, physical, patched)
}

fn set_entry(at: &Located<'_>, physical: usize, patched: XmlNode) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let pointer = at.pointer;
    let XmlNode::Element { children, .. } = at.root else { return Err(refusal(pointer, "the shared strings part has no element root")) };
    if children[physical] == patched {
        return Ok(Some(Vec::new()));
    }
    let (index, is_entry) = shared_string_position(at.snapshot, physical).map_err(|message| refusal(pointer, message))?;
    if !is_entry {
        return Err(unsupported(pointer, "only a shared string entry is edited"));
    }
    let text = shared_string_text(at.snapshot, &patched).map_err(|message| refusal(pointer, message))?;
    Ok(Some(vec![XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index, value: text, node: Some(patched) })]))
}

fn workbook_edit(at: &Located<'_>) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let pointer = at.pointer;
    let sheet_row = |segment: &str| -> Result<usize, SnapshotEditError> { segment.parse().map_err(|_| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("'{segment}' is no child position"))) };
    if let (Some(position), 1) = (at.list_row(), at.path.len()) {
        let sheets = node_at(at.root, &at.path, pointer)?;
        let XmlNode::Element { children, .. } = sheets else { return Err(refusal(pointer, "the addressed node is not an element")) };
        return match at.event {
            SnapshotEditEvent::RemoveValue { .. } => {
                let name = children.get(sheet_row(position)?).and_then(sheet_element_name).ok_or_else(|| unsupported(pointer, "only a sheet is removed"))?;
                xlsx_remove_sheet_mutations(at.snapshot, name).map(Some).map_err(|message| refusal(pointer, message))
            }
            SnapshotEditEvent::InsertValue { value, .. } => {
                let physical = child_position(position, children.len(), pointer, true)?;
                let node = decode_node(value, pointer)?;
                let name = sheet_element_name(&node).ok_or_else(|| unsupported(pointer, "only a sheet with a name is inserted"))?;
                let index = children[..physical].iter().filter(|child| sheet_element_name(child).is_some()).count();
                let insert = insert_sheet::InsertSheet::minted(at.snapshot, XlsxSheet { name: name.to_string(), cells: Vec::new() }, Some(index)).map_err(|message| refusal(pointer, message))?;
                Ok(Some(vec![XlsxMutation::InsertSheet(insert)]))
            }
            _ => Ok(None),
        };
    }
    if at.path.len() != 2 {
        return Ok(None);
    }
    let sheet = node_at(at.root, &at.path, pointer)?;
    let Some(old) = sheet_element_name(sheet) else { return Ok(None) };
    let patched = edited_node(sheet, &at.prefix(&at.path), at.event, pointer)?;
    if patched == *sheet {
        return Ok(Some(Vec::new()));
    }
    let (XmlNode::Element { attrs: before, children: before_children, name: before_name }, XmlNode::Element { attrs: after, children: after_children, name: after_name }) = (sheet, &patched) else { return Ok(None) };
    let unchanged_apart_from_name = before_name == after_name && before_children == after_children && before.len() == after.len() && before.iter().zip(after).all(|(left, right)| left.name == right.name && (left.name == "name" || left.value == right.value));
    match (sheet_element_name(&patched), unchanged_apart_from_name) {
        (Some(new_name), true) => xlsx_rename_sheet_mutations(at.snapshot, old, new_name).map(Some).map_err(|message| refusal(pointer, message)),
        _ => Err(unsupported(pointer, "a sheet entry is edited through its name only")),
    }
}

/// 📍️ Where a pointer lands in the workbook part: its part row, the child path to the addressed node and the pointer rest below it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn part_pointer<'a>(segments: &'a [&'a str], pointer: &str) -> Result<Option<(usize, Vec<usize>, &'a [&'a str])>, SnapshotEditError> {
    let ["xmlParts", row, "document", "root", tail @ ..] = segments else { return Ok(None) };
    let part_row = row.parse().map_err(|_| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("'{row}' is no part position")))?;
    let (path, rest) = locate(tail, pointer)?;
    Ok(Some((part_row, path, rest)))
}

/// ↕️ The kinds of moving the value at `from` to `path`: a `<sheet>` of the workbook moves to another position among the sheets (`move-sheet`); every other move is refused with the reason its target kind has.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn move_edit(from: &str, path: &str, snapshot: &XlsxSnapshot) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let source: Vec<&str> = from.split('/').skip(1).collect();
    let target: Vec<&str> = path.split('/').skip(1).collect();
    if matches!(source.as_slice(), ["opc", ..]) {
        return Err(SnapshotEditError::new(PACKAGE_ENTRY_UNMOVABLE, from, "package relationships and content types have no order"));
    }
    let Some((part_row, node, rest)) = part_pointer(&source, from)? else { return Ok(None) };
    let part = snapshot.xml_parts.get(part_row).ok_or_else(|| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", from, format!("there is no part {part_row}")))?;
    match part_role(snapshot, &part.path).map_err(|message| refusal(from, message))? {
        PartRole::SharedStrings => Err(SnapshotEditError::new(SHARED_STRING_UNMOVABLE, from, "a shared string is addressed by its table position")),
        PartRole::Worksheet(_) => Err(SnapshotEditError::new(CELL_UNMOVABLE, from, "rows and cells are placed by their address")),
        PartRole::Other => Err(SnapshotEditError::new(PART_UNMOVABLE, from, "the part has a fixed structure")),
        PartRole::Workbook => {
            let root = part.document.root.as_ref().ok_or_else(|| refusal(from, "the part has no root element"))?;
            let ([sheets_index], ["children", position]) = (node.as_slice(), rest) else { return Err(SnapshotEditError::new(WORKBOOK_NODE_UNMOVABLE, from, "only a sheet entry is moved")) };
            let XmlNode::Element { children, .. } = node_at(root, &[*sheets_index], from)? else { return Err(refusal(from, "the addressed node is not an element")) };
            let origin = child_position(position, children.len(), from, false)?;
            let name = children.get(origin).and_then(sheet_element_name).ok_or_else(|| SnapshotEditError::new(WORKBOOK_NODE_UNMOVABLE, from, "only a sheet entry is moved"))?;
            let landing = match part_pointer(&target, path)? {
                Some((row, node, ["children", position])) if row == part_row && node.as_slice() == [*sheets_index] => child_position(position, children.len() - 1, path, true)?,
                _ => return Err(SnapshotEditError::new(SHEET_MOVE_TARGET, path, "a sheet moves within the sheets only")),
            };
            let mut others = children.clone();
            others.remove(origin);
            let index = others[..landing].iter().filter(|child| sheet_element_name(child).is_some()).count();
            let current = children[..origin].iter().filter(|child| sheet_element_name(child).is_some()).count();
            if index == current {
                return Ok(Some(Vec::new()));
            }
            Ok(Some(vec![XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: name.to_string(), index })]))
        }
    }
}

/// 🔢️ The list position `segment` names in a list of `length` rows (`-` appends when `insert`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn opc_position(segment: &str, length: usize, pointer: &str, insert: bool) -> Result<usize, SnapshotEditError> {
    let at = if insert && segment == "-" { length } else { segment.parse().map_err(|_| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("'{segment}' is no list position")))? };
    if at > length || (!insert && at == length) {
        return Err(SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("position {at} is outside the {length} rows")));
    }
    Ok(at)
}

/// 🔗️ The kinds of an edit below `/opc/relationships/<owner>/<i>`: inserting or removing a row writes or removes that relationship, and changing a field of a row writes
/// the changed relationship in place (a changed id removes the old relationship and writes the new one at the same position).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn relationship_edit(event: &SnapshotEditEvent, pointer: &str, snapshot: &XlsxSnapshot, tail: &[&str]) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let [raw_owner, position, below @ ..] = tail else { return Ok(None) };
    let owner = raw_owner.replace("~1", "/").replace("~0", "~");
    let list = opc_layer::with_package(snapshot, |opc| opc.relationships.relationships(&owner).cloned()).map_err(|message| refusal(pointer, message))?.unwrap_or_default();
    match (below, event) {
        ([], SnapshotEditEvent::InsertValue { value, .. }) => {
            let at = opc_position(position, list.len(), pointer, true)?;
            let relationship = OpcRelationship::from_value(value.clone()).map_err(|error| refusal(pointer, error.to_string()))?;
            Ok(Some(vec![XlsxMutation::SetRelationship(set_relationship::SetRelationship::of(&owner, &relationship, Some(at)))]))
        }
        ([], SnapshotEditEvent::RemoveValue { .. }) => {
            let at = opc_position(position, list.len(), pointer, false)?;
            Ok(Some(vec![XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner, id: list[at].id.clone() })]))
        }
        (_, SnapshotEditEvent::MoveValue { .. } | SnapshotEditEvent::RenameKey { .. } | SnapshotEditEvent::ReplaceSource { .. }) => Ok(None),
        _ => {
            let at = opc_position(position, list.len(), pointer, false)?;
            let current = &list[at];
            let prefix = format!("/opc/relationships/{raw_owner}/{at}");
            let next = OpcRelationship::from_value(edited_subtree(&current.to_value(), &prefix, event)?).map_err(|error| refusal(pointer, error.to_string()))?;
            if next == *current {
                return Ok(Some(Vec::new()));
            }
            if next.id == current.id {
                return Ok(Some(vec![XlsxMutation::SetRelationship(set_relationship::SetRelationship::of(&owner, &next, None))]));
            }
            if list.iter().any(|existing| existing.id == next.id) {
                return Err(refusal(pointer, format!("relationship {:?} already exists", next.id)));
            }
            Ok(Some(vec![
                XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner: owner.clone(), id: current.id.clone() }),
                XlsxMutation::SetRelationship(set_relationship::SetRelationship::of(&owner, &next, Some(at))),
            ]))
        }
    }
}

/// 📇️ The kinds of an edit below `/opc/contentTypes/defaults|overrides/<i>`: inserting or removing a row writes or removes that entry, and changing a row writes the
/// changed entry in place (a changed name removes the old entry and writes the new one at the same position).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn content_type_edit(event: &SnapshotEditEvent, pointer: &str, snapshot: &XlsxSnapshot, tail: &[&str]) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let [kind @ ("defaults" | "overrides"), position, below @ ..] = tail else { return Ok(None) };
    let is_override = *kind == "overrides";
    let list = opc_layer::with_package(snapshot, |opc| if is_override { opc.content_types.overrides.clone() } else { opc.content_types.defaults.clone() }).map_err(|message| refusal(pointer, message))?;
    match (below, event) {
        ([], SnapshotEditEvent::InsertValue { value, .. }) => {
            let at = opc_position(position, list.len(), pointer, true)?;
            let (name, content_type) = <(String, String)>::from_value(value.clone()).map_err(|error| refusal(pointer, error.to_string()))?;
            Ok(Some(vec![XlsxMutation::SetContentType(set_content_type::SetContentType { is_override, name, content_type, index: Some(at) })]))
        }
        ([], SnapshotEditEvent::RemoveValue { .. }) => {
            let at = opc_position(position, list.len(), pointer, false)?;
            Ok(Some(vec![XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override, name: list[at].0.clone() })]))
        }
        (_, SnapshotEditEvent::MoveValue { .. } | SnapshotEditEvent::RenameKey { .. } | SnapshotEditEvent::ReplaceSource { .. }) => Ok(None),
        _ => {
            let at = opc_position(position, list.len(), pointer, false)?;
            let current = &list[at];
            let prefix = format!("/opc/contentTypes/{kind}/{at}");
            let next = <(String, String)>::from_value(edited_subtree(&current.to_value(), &prefix, event)?).map_err(|error| refusal(pointer, error.to_string()))?;
            if next == *current {
                return Ok(Some(Vec::new()));
            }
            if next.0 == current.0 {
                return Ok(Some(vec![XlsxMutation::SetContentType(set_content_type::SetContentType { is_override, name: next.0, content_type: next.1, index: None })]));
            }
            if list.iter().any(|(existing, _)| *existing == next.0) {
                return Err(refusal(pointer, format!("content type entry {:?} already exists", next.0)));
            }
            Ok(Some(vec![
                XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override, name: current.0.clone() }),
                XlsxMutation::SetContentType(set_content_type::SetContentType { is_override, name: next.0, content_type: next.1, index: Some(at) }),
            ]))
        }
    }
}

/// 🎯 The kinds of an edit of a node below a part's root; `None` hands the edit on to the (empty) table.
pub fn special(event: &SnapshotEditEvent, snapshot: &XlsxSnapshot) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    Ok(resolved_special(event, snapshot)?.map(|mutations| xlsx_with_recalculated_caches(snapshot, mutations)))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn resolved_special(event: &SnapshotEditEvent, snapshot: &XlsxSnapshot) -> Result<Option<Vec<XlsxMutation>>, SnapshotEditError> {
    let Some(pointer) = event_path(event) else { return Ok(None) };
    match event {
        SnapshotEditEvent::RenameKey { .. } => return Err(SnapshotEditError::new(KEY_UNRENAMABLE, pointer, "the keys of the workbook tree are fixed by the file format")),
        SnapshotEditEvent::MoveValue { from, path } => return move_edit(from, path, snapshot),
        _ => {}
    }
    let segments: Vec<&str> = pointer.split('/').skip(1).collect();
    match segments.as_slice() {
        ["opc", "relationships", tail @ ..] => return relationship_edit(event, pointer, snapshot, tail),
        ["opc", "contentTypes", tail @ ..] => return content_type_edit(event, pointer, snapshot, tail),
        _ => {}
    }
    let ["xmlParts", row, "document", "root", tail @ ..] = segments.as_slice() else { return Ok(None) };
    let part_row: usize = row.parse().map_err(|_| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("'{row}' is no part position")))?;
    let part = snapshot.xml_parts.get(part_row).ok_or_else(|| SnapshotEditError::new("stdio.snapshot-edit.index-out-of-bounds", pointer, format!("there is no part {part_row}")))?;
    let root = part.document.root.as_ref().ok_or_else(|| refusal(pointer, "the part has no root element"))?;
    let (path, rest) = locate(tail, pointer)?;
    let at = Located { event, pointer, snapshot, part_row, part_path: &part.path, root, path, rest };
    match part_role(snapshot, &part.path).map_err(|message| refusal(pointer, message))? {
        PartRole::Worksheet(sheet) => worksheet_edit(&at, &sheet),
        PartRole::SharedStrings => shared_strings_edit(&at),
        PartRole::Workbook => workbook_edit(&at),
        PartRole::Other => Ok(None),
    }
}
