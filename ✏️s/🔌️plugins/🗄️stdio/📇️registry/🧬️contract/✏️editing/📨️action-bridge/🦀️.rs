//! 📨️ Action definitions, argument parsing and the bridge from host actions to edit events.

use super::*;

pub(super) fn edit_fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

/// 🧾️ The fault of a snapshot edit refusal: it keeps the refusal's own `stdio.…` code (the key of its localized notice), its detail and the pointer it names.
pub fn snapshot_edit_fault(error: SnapshotEditError) -> Fault {
    let mut fault = Fault::new(FaultOrigin::App, FaultCode::new(error.code), error.message);
    if !error.path.is_empty() {
        fault = fault.with_param("path", error.path);
    }
    fault.span = error.span;
    fault
}

pub(super) fn argument<'a>(args: Option<&'a DslValue>, key: &str) -> Result<&'a DslValue, Fault> {
    let Some(DslValue::Object(entries)) = args else {
        return Err(edit_fault("stdio.snapshot-edit.arguments-required", "snapshot edit arguments must be an object"));
    };
    let mut matches = entries.iter().filter(|(candidate, _)| candidate == key);
    let value = matches.next().map(|(_, value)| value).ok_or_else(|| edit_fault("stdio.snapshot-edit.argument-missing", format!("snapshot edit argument '{key}' is required")))?;
    if matches.next().is_some() {
        return Err(edit_fault("stdio.snapshot-edit.argument-duplicate", format!("snapshot edit argument '{key}' occurs more than once")));
    }
    Ok(value)
}

fn text_argument(args: Option<&DslValue>, key: &str) -> Result<String, Fault> {
    match argument(args, key)? {
        DslValue::String(value) => Ok(value.clone()),
        _ => Err(edit_fault("stdio.snapshot-edit.argument-type", format!("snapshot edit argument '{key}' must be text"))),
    }
}

fn optional_argument<'a>(args: Option<&'a DslValue>, key: &str) -> Result<Option<&'a DslValue>, Fault> {
    let Some(DslValue::Object(entries)) = args else {
        return Err(edit_fault("stdio.snapshot-edit.arguments-required", "snapshot edit arguments must be an object"));
    };
    let mut matches = entries.iter().filter(|(candidate, _)| candidate == key);
    let value = matches.next().map(|(_, value)| value);
    if matches.next().is_some() {
        return Err(edit_fault("stdio.snapshot-edit.argument-duplicate", format!("snapshot edit argument '{key}' occurs more than once")));
    }
    Ok(value)
}

fn pointer_argument(args: Option<&DslValue>, direct: &str, chunks: &str) -> Result<String, Fault> {
    match (optional_argument(args, direct)?, optional_argument(args, chunks)?) {
        (Some(DslValue::String(path)), None) => Ok(path.clone()),
        (None, Some(DslValue::Array(parts))) => {
            let mut bytes = 0usize;
            for part in parts {
                let DslValue::String(part) = part else {
                    return Err(edit_fault("stdio.snapshot-edit.argument-type", format!("snapshot edit argument '{chunks}' must contain only text")));
                };
                bytes =
                    bytes.checked_add(part.len()).filter(|bytes| *bytes <= SNAPSHOT_EDIT_MAXIMUM_RAW_BYTES).ok_or_else(|| edit_fault("stdio.snapshot-edit.path-too-large", format!("snapshot edit argument '{chunks}' exceeds the bounded path extent")))?;
            }
            let mut path = String::with_capacity(bytes);
            for part in parts {
                let DslValue::String(part) = part else { unreachable!("validated path chunk") };
                path.push_str(part);
            }
            Ok(path)
        }
        (Some(_), None) => Err(edit_fault("stdio.snapshot-edit.argument-type", format!("snapshot edit argument '{direct}' must be text"))),
        (None, Some(_)) => Err(edit_fault("stdio.snapshot-edit.argument-type", format!("snapshot edit argument '{chunks}' must be a text list"))),
        (Some(_), Some(_)) => Err(edit_fault("stdio.snapshot-edit.path-shape", format!("snapshot edit arguments must contain exactly one of '{direct}' or '{chunks}'"))),
        (None, None) => Err(edit_fault("stdio.snapshot-edit.argument-missing", format!("snapshot edit argument '{direct}' or '{chunks}' is required"))),
    }
}

/// 🔤️ Value encoding of a JSON source text that parses into the inserted or set value.
pub const JSON_VALUE_ENCODING: &str = "json";
/// 🏷️ Value encoding of a typed XML element name that becomes a new empty element.
pub const XML_ELEMENT_NAME_VALUE_ENCODING: &str = "xml-element-name";
/// 🏷️ Value encoding of a typed XML attribute name that becomes a new attribute with an empty value.
pub const XML_ATTRIBUTE_NAME_VALUE_ENCODING: &str = "xml-attribute-name";
/// 📝️ Value encoding of typed text that becomes a new XML text node.
pub const XML_TEXT_VALUE_ENCODING: &str = "xml-text";

fn xml_name(name: &str) -> Result<&str, Fault> {
    let name = name.trim();
    let admitted = !name.is_empty() && !name.starts_with(|first: char| first.is_ascii_digit() || matches!(first, '-' | '.')) && !name.chars().any(|character| character.is_whitespace() || character.is_control() || matches!(character, '<' | '>' | '&' | '"' | '\'' | '=' | '/' | '!' | '?' | '[' | ']'));
    admitted.then_some(name).ok_or_else(|| edit_fault("stdio.snapshot-edit.invalid-name", "an XML name must not be empty or contain whitespace or markup characters"))
}

fn xml_element_template(name: &str) -> DslValue {
    DslValue::Object(vec![("kind".into(), DslValue::String("element".into())), ("name".into(), DslValue::String(name.into())), ("attrs".into(), DslValue::Array(Vec::new())), ("children".into(), DslValue::Array(Vec::new()))])
}

fn xml_attribute_template(name: &str) -> DslValue {
    DslValue::Object(vec![("name".into(), DslValue::String(name.into())), ("value".into(), DslValue::String(String::new()))])
}

fn xml_text_template(text: &str) -> DslValue {
    DslValue::Object(vec![("kind".into(), DslValue::String("text".into())), ("text".into(), DslValue::String(text.into()))])
}

pub fn snapshot_edit_event_from_action(action: &str, args: Option<&DslValue>) -> Result<Option<SnapshotEditEvent>, Fault> {
    let json_value = || -> Result<DslValue, Fault> {
        let value = argument(args, "value")?;
        let Ok(DslValue::String(encoding)) = argument(args, "valueEncoding") else { return Ok(value.clone()) };
        let DslValue::String(text) = value else { return Err(edit_fault("stdio.snapshot-edit.argument-type", "an encoded control value must be text")) };
        match encoding.as_str() {
            JSON_VALUE_ENCODING => parse_snapshot_json(text).map_err(snapshot_edit_fault),
            XML_ELEMENT_NAME_VALUE_ENCODING => xml_name(text).map(xml_element_template),
            XML_ATTRIBUTE_NAME_VALUE_ENCODING => xml_name(text).map(xml_attribute_template),
            XML_TEXT_VALUE_ENCODING => Ok(xml_text_template(text)),
            _ => Ok(value.clone()),
        }
    };
    let event = match action {
        SET_SNAPSHOT_VALUE_ACTION_ID => SnapshotEditEvent::SetValue { path: pointer_argument(args, "path", "pathChunks")?, value: json_value()? },
        INSERT_SNAPSHOT_VALUE_ACTION_ID => SnapshotEditEvent::InsertValue { path: pointer_argument(args, "path", "pathChunks")?, value: json_value()? },
        REMOVE_SNAPSHOT_VALUE_ACTION_ID => SnapshotEditEvent::RemoveValue { path: pointer_argument(args, "path", "pathChunks")? },
        MOVE_SNAPSHOT_VALUE_ACTION_ID => SnapshotEditEvent::MoveValue { from: pointer_argument(args, "from", "fromChunks")?, path: pointer_argument(args, "path", "pathChunks")? },
        RENAME_SNAPSHOT_KEY_ACTION_ID => SnapshotEditEvent::RenameKey { path: pointer_argument(args, "path", "pathChunks")?, key: text_argument(args, "value")? },
        REPLACE_SNAPSHOT_SOURCE_ACTION_ID => SnapshotEditEvent::ReplaceSource { source: text_argument(args, "value")? },
        _ => return Ok(None),
    };
    Ok(Some(event))
}

pub fn snapshot_editing_command_from_action<C>(action: &str, args: Option<&DslValue>, native: impl FnOnce(&str, Option<&DslValue>) -> Result<C, Fault>) -> Result<SnapshotEditingCommand<C>, Fault> {
    match snapshot_edit_event_from_action(action, args)? {
        Some(event) => Ok(SnapshotEditingCommand::Edit(event)),
        None => native(action, args).map(SnapshotEditingCommand::Native),
    }
}

pub fn snapshot_editing_command_id<C>(command: &SnapshotEditingCommand<C>, native: impl FnOnce(&C) -> &'static str) -> &'static str {
    match command {
        SnapshotEditingCommand::Native(command) => native(command),
        SnapshotEditingCommand::Edit(event) => event.action_id(),
    }
}

pub fn snapshot_edit_commands() -> Vec<semio_plugin::CommandDefinition> {
    let path = || ActionArgDef::text("path", LocalizedLabel::native("Path", "Pfad")).min_length(0);
    let path_chunks = || ActionArgDef::text_list("pathChunks", LocalizedLabel::native("Path Chunks", "Pfadsegmente"));
    let value = || ActionArgDef::any("value", LocalizedLabel::native("Value", "Wert")).required();
    let encoding = || ActionArgDef::select("valueEncoding", LocalizedLabel::native("Value Encoding", "Wertkodierung"), [(JSON_VALUE_ENCODING, "JSON"), (XML_ELEMENT_NAME_VALUE_ENCODING, "XML element name"), (XML_ATTRIBUTE_NAME_VALUE_ENCODING, "XML attribute name"), (XML_TEXT_VALUE_ENCODING, "XML text")].map(|(id, name)| semio_plugin::ActionArgOption::new(id, LocalizedLabel::native(name, name))).to_vec());
    let mutation = |id, en, de, args| semio_plugin::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args).with_in_palette(false);
    vec![
        mutation(SET_SNAPSHOT_VALUE_ACTION_ID, "Set Value", "Wert setzen", vec![path(), path_chunks(), value(), encoding()]).describe(LocalizedLabel::native("Overwrites the value at a document path. Needs the path as a JSON pointer (path, or pathChunks when it is long) and the new value; with valueEncoding the value is text that is parsed as JSON or turned into an XML element, attribute or text.", "Überschreibt den Wert an einem Dokumentpfad. Benötigt den Pfad als JSON-Zeiger (path oder bei langen Pfaden pathChunks) und den neuen Wert; mit valueEncoding ist der Wert Text, der als JSON gelesen oder zu einem XML-Element, -Attribut oder -Text wird.")),
        mutation(INSERT_SNAPSHOT_VALUE_ACTION_ID, "Insert Value", "Wert einfügen", vec![path(), path_chunks(), value(), encoding()]).describe(LocalizedLabel::native("Adds a new value at a document path without removing existing ones. Needs the target path as a JSON pointer (path, or pathChunks when it is long) and the value, optionally with its valueEncoding.", "Fügt an einem Dokumentpfad einen neuen Wert ein, ohne vorhandene zu entfernen. Benötigt den Zielpfad als JSON-Zeiger (path oder bei langen Pfaden pathChunks) und den Wert, wahlweise mit valueEncoding.")),
        mutation(REMOVE_SNAPSHOT_VALUE_ACTION_ID, "Remove Value", "Wert entfernen", vec![path(), path_chunks()]).destructive().describe(LocalizedLabel::native("Deletes the value at a document path together with everything nested under it. Needs the path as a JSON pointer (path, or pathChunks when it is long).", "Löscht den Wert an einem Dokumentpfad mitsamt allem darin Verschachtelten. Benötigt den Pfad als JSON-Zeiger (path oder bei langen Pfaden pathChunks).")).destructive(),
        mutation(
            MOVE_SNAPSHOT_VALUE_ACTION_ID,
            "Move Value",
            "Wert verschieben",
            vec![ActionArgDef::text("from", LocalizedLabel::native("From", "Von")).min_length(0), ActionArgDef::text_list("fromChunks", LocalizedLabel::native("From Chunks", "Von-Segmente")), path(), path_chunks()],
        ).describe(LocalizedLabel::native("Moves a value from one document path to another, for example to reorder a list. Needs the source (from or fromChunks) and the target (path or pathChunks) as JSON pointers.", "Verschiebt einen Wert von einem Dokumentpfad an einen anderen, etwa um eine Liste umzusortieren. Benötigt Quelle (from oder fromChunks) und Ziel (path oder pathChunks) als JSON-Zeiger.")),
        mutation(RENAME_SNAPSHOT_KEY_ACTION_ID, "Rename Key", "Schlüssel umbenennen", vec![path(), path_chunks(), ActionArgDef::text("value", LocalizedLabel::native("Key", "Schlüssel")).min_length(0).required()]).describe(LocalizedLabel::native("Renames one key of an object in the document and keeps its value. Needs the path of the entry as a JSON pointer (path or pathChunks) and the new key as value.", "Benennt einen Schlüssel eines Objekts im Dokument um und behält seinen Wert. Benötigt den Pfad des Eintrags als JSON-Zeiger (path oder pathChunks) und den neuen Schlüssel als value.")),
        mutation(REPLACE_SNAPSHOT_SOURCE_ACTION_ID, "Replace Source", "Quelltext ersetzen", vec![ActionArgDef::text("value", LocalizedLabel::native("Source", "Quelltext")).required()]).destructive().describe(LocalizedLabel::native("Replaces the entire document with the parsed content of the supplied source text. Needs the complete new source in the document's own format as value.", "Ersetzt das gesamte Dokument durch den gelesenen Inhalt des übergebenen Quelltexts. Benötigt als value den vollständigen neuen Quelltext im Format des Dokuments.")).destructive(),
    ]
}

/// 🧰 Adds the complete snapshot-edit command catalog and the artifact tree tab to an artifact editor manifest.
pub fn snapshot_edit_commands_with(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    let builder = crate::artifact_tree_with(builder);
    snapshot_edit_commands().into_iter().fold(builder, |builder, command| {
        let id = command.id.clone();
        builder.command(command).action_interactive_job(id, InteractiveJobClassification::Migrated)
    })
}

pub(super) const SNAPSHOT_EDIT_PAYLOAD_SCHEMA: &str = "semio.stdio.snapshot-edit-command.v1";
pub const SNAPSHOT_EDIT_MAXIMUM_RAW_BYTES: usize = 16 * 1_024 * 1_024;
pub const SNAPSHOT_EDIT_MAXIMUM_VALUE_NODES: usize = 65_536;

pub fn snapshot_edit_source_is_admitted(source: &str) -> bool {
    <SnapshotEditEvent as OpBinary>::encode_op(&SnapshotEditEvent::ReplaceSource { source: source.to_owned() }).is_ok_and(|encoded| encoded.len() <= SNAPSHOT_EDIT_MAXIMUM_RAW_BYTES)
}
pub(super) const SNAPSHOT_EDIT_WORK_CAPACITY: ArtifactRetainedWorkCapacity = ArtifactRetainedWorkCapacity::for_invertible_items(1);
pub(super) const SNAPSHOT_EDIT_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: SET_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: INSERT_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: REMOVE_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: MOVE_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: RENAME_SNAPSHOT_KEY_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: REPLACE_SNAPSHOT_SOURCE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
];
