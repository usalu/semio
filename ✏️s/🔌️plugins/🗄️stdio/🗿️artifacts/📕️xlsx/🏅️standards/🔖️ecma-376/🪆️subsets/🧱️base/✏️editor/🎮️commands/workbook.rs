//! 📚️ Workbook commands shared by the Base, Strict and Transitional XLSX editors.

use super::{Locale, XlsxEditorCommand, XlsxMutation, XlsxSnapshot};
use semio_framework_value::DslValue;
use semio_plugin::{ActionArgDef, ActionKind, ArgSchema, CommandDefinition, Fault, FaultCode, FaultOrigin, InteractiveJobClassification};
use semio_plugin::app::EditorBuilder;
use semio_s_artifact_stdio_contract::{window_kit_required_index_argument, window_kit_required_text_argument};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::{WorksheetNameError, project_worksheet_index, project_worksheet_visibility, validate_worksheet_name}, snapshot::XlsxSheet};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::inventory::is_workbook_structure_locked;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{insert_sheet::InsertSheet, move_sheet::MoveSheet, remove_sheet::RemoveSheet, rename_sheet::RenameSheet};
use semio_ui_locale::LocalizedLabel;

type WorksheetFault = (&'static str, &'static str, &'static str);

const MISSING_WORKSHEET: WorksheetFault = ("stdio.xlsx.worksheet-not-found", "Enter the name of an existing worksheet.", "Geben Sie den Namen eines vorhandenen Arbeitsblatts ein.");
const INVALID_NAME: WorksheetFault = ("stdio.xlsx.worksheet-invalid-name", "Enter a valid worksheet name of up to 31 characters.", "Geben Sie einen gültigen Arbeitsblattnamen mit bis zu 31 Zeichen ein.");
const DUPLICATE_NAME: WorksheetFault = ("stdio.xlsx.worksheet-duplicate-name", "A worksheet already has this name.", "Ein Arbeitsblatt hat bereits diesen Namen.");
const INVALID_POSITION: WorksheetFault = ("stdio.xlsx.worksheet-position", "Enter a position in the worksheet list.", "Geben Sie eine Position in der Arbeitsblattliste ein.");
const LAST_WORKSHEET: WorksheetFault = ("stdio.xlsx.worksheet-last", "A workbook must contain at least one worksheet.", "Eine Arbeitsmappe muss mindestens ein Arbeitsblatt enthalten.");
const LAST_VISIBLE_WORKSHEET: WorksheetFault = ("stdio.xlsx.worksheet-last-visible", "A workbook must contain at least one visible worksheet.", "Eine Arbeitsmappe muss mindestens ein sichtbares Arbeitsblatt enthalten.");

const PROTECTED_STRUCTURE: WorksheetFault = ("stdio.xlsx.workbook-structure-protected", "The workbook structure is protected.", "Die Struktur der Arbeitsmappe ist geschützt.");

pub(super) const FAULT_NOTICES: [WorksheetFault; 7] = [MISSING_WORKSHEET, INVALID_NAME, DUPLICATE_NAME, INVALID_POSITION, LAST_WORKSHEET, LAST_VISIBLE_WORKSHEET, PROTECTED_STRUCTURE];

/// 🎛️ Installs localized workbook mutations in the app command palette.
pub fn with_commands(builder: EditorBuilder) -> EditorBuilder {
    let name = || ActionArgDef::text("name", LocalizedLabel::native("Worksheet name", "Arbeitsblattname")).min_length(1).required();
    let command = |id, en, de, args| CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args);
    let pane = |id, en, de| CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "view", ActionKind::Mutation).with_args(vec![name()]);
    [
        ("add-worksheet", command("add-worksheet", "Add Worksheet", "Arbeitsblatt hinzufügen", vec![name()]).describe(LocalizedLabel::native("Adds a new empty worksheet with the given unique name to the workbook.", "Fügt der Arbeitsmappe ein neues leeres Arbeitsblatt mit dem angegebenen eindeutigen Namen hinzu."))),
        ("rename-worksheet", command("rename-worksheet", "Rename Worksheet", "Arbeitsblatt umbenennen", vec![
            name(), ActionArgDef::text("value", LocalizedLabel::native("New name", "Neuer Name")).min_length(1).required(),
        ]).describe(LocalizedLabel::native("Gives the named worksheet a new name, which must be valid and not yet used by another worksheet.", "Gibt dem benannten Arbeitsblatt einen neuen Namen, der gültig und noch von keinem anderen Blatt belegt sein muss."))),
        ("move-worksheet", command("move-worksheet", "Move Worksheet", "Arbeitsblatt verschieben", vec![
            name(), ActionArgDef::with_schema(
                "position", LocalizedLabel::native("Position (starts at 1)", "Position (ab 1)"),
                ArgSchema::number(Some(1.0), Some(f64::from(u32::MAX)), Some(1.0), true),
            ).required(),
        ]).describe(LocalizedLabel::native("Moves the named worksheet to the given one-based position in the worksheet list.", "Verschiebt das benannte Arbeitsblatt an die angegebene, ab eins gezählte Position in der Blattliste."))),
        ("remove-worksheet", command("remove-worksheet", "Remove Worksheet", "Arbeitsblatt entfernen", vec![name()]).destructive().describe(LocalizedLabel::native("Deletes the named worksheet with all its cells; the last remaining worksheet cannot be deleted.", "Löscht das benannte Arbeitsblatt mit allen Zellen; das letzte verbleibende Arbeitsblatt kann nicht gelöscht werden."))),
        ("freeze-top-row", pane("freeze-top-row", "Freeze top row", "Oberste Zeile fixieren")),
        ("unfreeze-panes", pane("unfreeze-panes", "Unfreeze panes", "Fixierung aufheben")),
    ].into_iter().fold(builder, |builder, (id, command)| {
        builder.command(command).action_interactive_job(id, InteractiveJobClassification::Migrated)
    })
}

/// 📤️ Translates app command arguments into an owned native payload.
pub fn from_action(action: &str, args: Option<&DslValue>) -> Result<XlsxEditorCommand, Fault> {
    use XlsxEditorCommand::*;
    let sheet_name = window_kit_required_text_argument(args, "name")?;
    Ok(match action {
        "add-worksheet" => AddWorksheet { sheet_name },
        "rename-worksheet" => RenameWorksheet { sheet_name, new_name: window_kit_required_text_argument(args, "value")? },
        "move-worksheet" => MoveWorksheet { sheet_name, position: window_kit_required_index_argument(args, "position")? },
        "remove-worksheet" => RemoveWorksheet { sheet_name },
        "freeze-top-row" => SetWorksheetPane { sheet_name, freeze: true },
        "unfreeze-panes" => SetWorksheetPane { sheet_name, freeze: false },
        _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("stdio.xlsx.unhandled-action"), format!("unknown workbook command '{action}'"))),
    })
}

/// 🧾️ Resolves worksheet gestures against the current workbook and uses its reversible mutations.
pub(super) fn plan(snapshot: &XlsxSnapshot, command: &XlsxEditorCommand, locale: Option<Locale>) -> Result<Vec<XlsxMutation>, Fault> {
    use XlsxEditorCommand::*;
    let fault = |(code, en, de): WorksheetFault| Fault::new(FaultOrigin::App, FaultCode::new(code), match locale {
        Some(Locale::En) => en,
        Some(Locale::De) => de,
        None => code,
    });
    if matches!(command, AddWorksheet { .. } | RenameWorksheet { .. } | MoveWorksheet { .. } | RemoveWorksheet { .. })
        && is_workbook_structure_locked(snapshot).map_err(Fault::from)?
    {
        return Err(fault(PROTECTED_STRUCTURE));
    }
    let worksheets = project_worksheet_index(snapshot).map_err(|error| Fault::from(error.to_string()))?;
    let existing = |name: &str| worksheets.iter().position(|(_, title)| title == name).ok_or_else(|| {
        fault(MISSING_WORKSHEET)
    });
    let valid_name = |name: &str, except: Option<usize>| {
        let peers = worksheets.iter().enumerate().filter(|(index, _)| Some(*index) != except).map(|(_, (_, title))| title.as_str());
        validate_worksheet_name(name, peers).map_err(|error| fault(match error {
            WorksheetNameError::Invalid => INVALID_NAME,
            WorksheetNameError::Duplicate => DUPLICATE_NAME,
        }))
    };
    match command {
        AddWorksheet { sheet_name } => {
            valid_name(sheet_name, None)?;
            let sheet = XlsxSheet { name: sheet_name.clone(), cells: Vec::new() };
            Ok(vec![XlsxMutation::InsertSheet(InsertSheet::minted(snapshot, sheet, None).map_err(Fault::from)?)])
        }
        RenameWorksheet { sheet_name, new_name } => {
            let index = existing(sheet_name)?;
            if new_name == sheet_name { return Ok(Vec::new()); }
            valid_name(new_name, Some(index))?;
            valid_name(sheet_name, Some(index))?;
            Ok(vec![XlsxMutation::RenameSheet(RenameSheet { name: sheet_name.clone(), new_name: new_name.clone() })])
        }
        MoveWorksheet { sheet_name, position } => {
            let index = existing(sheet_name)?;
            let Some(destination) = position.checked_sub(1).map(|position| position as usize).filter(|position| *position < worksheets.len()) else {
                return Err(fault(INVALID_POSITION));
            };
            if destination == index { return Ok(Vec::new()); }
            Ok(vec![XlsxMutation::MoveSheet(MoveSheet { name: sheet_name.clone(), index: destination })])
        }
        RemoveWorksheet { sheet_name } => {
            let index = existing(sheet_name)?;
            if worksheets.len() == 1 {
                return Err(fault(LAST_WORKSHEET));
            }
            let visible = project_worksheet_visibility(snapshot).map_err(|error| Fault::from(error.to_string()))?;
            if !visible.iter().enumerate().any(|(other, visible)| other != index && *visible) {
                return Err(fault(LAST_VISIBLE_WORKSHEET));
            }
            Ok(vec![XlsxMutation::RemoveSheet(RemoveSheet { name: sheet_name.clone() })])
        }
        SetWorksheetPane { sheet_name, freeze } => {
            existing(sheet_name)?;
            use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_worksheet_pane::SetWorksheetPane as PaneMutation;
            Ok(vec![XlsxMutation::SetWorksheetPane(PaneMutation::minted(snapshot, sheet_name, *freeze).map_err(Fault::from)?)])
        }
        _ => Err(Fault::from("stdio-xlsx-workbook-command-mismatch")),
    }
}
