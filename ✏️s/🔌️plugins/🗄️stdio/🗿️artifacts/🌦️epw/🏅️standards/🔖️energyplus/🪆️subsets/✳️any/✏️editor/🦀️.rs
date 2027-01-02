//! 🌦️ EPW editor — the FIRST authored `ArtifactEditor` surface for `s.stdio.epw@energyplus/*`
//! (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET). `EpwSnapshot` is a flat lossless
//! record: 8 verbatim header lines + a `Vec<EpwRecord>` of hourly weather rows. One window,
//! `🪟️main` (`TableWindowKit`), renders the record list directly — no composed-child indirection is
//! needed since `EpwSnapshot` already IS the persisted document. The window's `set-cell` action
//! funnels through the one typed command this surface declares, `EpwEditorCommand::SetCell`, which
//! maps a column name to its canonical wire index (`EpwRecord::field_at`) and emits
//! `EpwMutation::SetRecordField` directly — no whole-document decode/re-encode round trip is needed
//! (unlike `energy`'s composed-child `Model`, `EpwSnapshot`'s fields ARE the wire fields).

use crate::editor::epw::modes::edit;
use crate::editor::epw::modes::edit::windows::main;
use crate::standards::energyplus::subsets::any::schema::mutations::{set_record_field};

use crate::{EpwMutation, EpwSnapshot, STDIO_EPW_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Dialect
/// 🎯️ This surface's dialect coordinate — `s.stdio.epw@energyplus/*`, verified against this
/// artifact's own `🏅️standards/🔖️energyplus/🪆️subsets/✳️any` location on disk. No reusable
/// `pub const DIALECT` exists on the artifact's own root `🦀️.rs` (checked before adding
/// this), so it is inlined here and reused for both `impl ArtifactEditor` and the manifest below.
pub const EPW_EDITOR_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.epw", standard: StandardId("energyplus"), subset: SubsetId("*") };
//#endregion 🔖️Dialect

//#region 🔖️Command
/// ✏️ The editor's typed command channel — exactly the one edit the `🪟️main` window's
/// `editable_window_kind()` action (`set-cell`, contract §2.6) can trigger. Scope note: only the 35
/// per-record columns are addressable — the 8 verbatim header lines (LOCATION, DESIGN CONDITIONS, …)
/// have no cell in a flat record table, so they are not yet editable through this surface
/// (documented honestly, matching energy's own `SetStructureField` scope note).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum EpwEditorCommand {
    #[dsl(key = "set-record-cell")]
    SetCell { row: u32, column: String, revision: String, value: String },
}

//#region 🔖️OpCodec
/// 🎯️ Handcrafted (P6: `#[derive(dsl::DslOps)]` emits `DslVariants` only — `OpText`/`OpBinary` are
/// handcrafted per artifact). Same shape as `energy`'s `EnergyModelEditorCommand`.
impl protocol::OpText for EpwEditorCommand {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown operation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

impl protocol::OpBinary for EpwEditorCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(k, _)| *k == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: format!("keyword {keyword:?} is not a declared variant") })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut out = Vec::with_capacity(body.len() + 3);
        out.push(OP_BINARY_FORMAT);
        store::pack_rt::write_varint_u64(&mut out, ordinal as u64);
        out.extend_from_slice(&body);
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        let format = reader.read_u8()?;
        if format != OP_BINARY_FORMAT {
            return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: format!("unsupported op format {format}") });
        }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: format!("ordinal {ordinal} out of range for {} declared variants", variants.len()) })?;
        let spec = (spec_fn.ordinary)();
        let body = &bytes[reader.position()..];
        let (record, _report) = store::pack_rt::decode_record_body(body, &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }
}
semio_s_artifact_stdio_contract::snapshot_editing_command_roster!(EpwEditorCommand, ["set-cell"]);
//#endregion 🔖️OpCodec
//#endregion 🔖️Command

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct EpwEditor;

impl ArtifactEditor for EpwEditor {
    type Snapshot = EpwSnapshot;
    type Mutation = EpwMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<EpwEditorCommand>;

    const DIALECT: Dialect = EPW_EDITOR_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_EPW_DOCUMENT_SCHEMA;

    semio_s_artifact_stdio_contract::snapshot_details_editor_support! {
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.stdio.epw@energyplus/*#editor",
        artifact_schema: "stdio.epw",
        preparation: "stdio-epw-snapshot-edit",
        bounded_native: true,
        native_snapshot_pack: true
    }

    fn command_id(command: &Self::Command) -> &'static str {
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_id(command, |_| "set-cell")
    }

    fn agent_target_revision(_action: &str, args: &semio_framework_value::DslValue, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Option<String>, Fault> {
        epw_agent_target_revision(doc.snapshot, args)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_from_action(action, args, |action, args| match action {
            "set-cell" => {
                let column_index = semio_s_artifact_stdio_contract::window_kit_required_index_argument(args, "column")? as usize;
                let column = main::EPW_TABLE_COLUMNS.get(column_index).ok_or_else(|| {
                    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.column-range"), format!("EPW column index {column_index} is outside the {} editable fields", main::EPW_TABLE_COLUMNS.len()))
                })?;
                Ok(EpwEditorCommand::SetCell {
                    row: semio_s_artifact_stdio_contract::window_kit_required_index_argument(args, "row")?,
                    column: (*column).to_string(),
                    revision: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "revision")?,
                    value: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")?,
                })
            }
            other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.unhandled-action"), format!("unknown epw editor action '{other}'"))),
        })
    }

    fn reference_birth()->Option<fn()->Result<EpwSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::energyplus::subsets::any::schema::blank_epw_snapshot())
    })}

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.epw@energyplus", extension: ".epw", media_type: "text/plain", binary: false })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        Ok(semio_s_artifact_stdio_epw_snapshot::standards::energyplus::subsets::any::io::natural::encode_epw(snapshot).into_bytes())
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        use semio_s_artifact_stdio_epw_snapshot::standards::energyplus::subsets::any::io::natural::{decode_epw, EpwDecodeError};
        let refuse = |error: EpwDecodeError| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string());
        let text = std::str::from_utf8(bytes).map_err(|error| refuse(EpwDecodeError::not_utf8(&error.to_string())))?;
        decode_epw(text).map_err(refuse)
    }

    /// ✏️ Resolves the addressed column to its canonical wire index and emits one
    /// `EpwMutation::SetRecordField` through the same guarded reducer as retained execution.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(EpwEditorCommand::SetCell { row, column, revision, value }) = command else {
            let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) = command else { unreachable!() };
            return <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot);
        };
        epw_set_cell_emit(doc.snapshot, *row, column, revision, value)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::ARTIFACT_TREE_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.epw@energyplus/*#editor").map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_snapshot_details(
                doc,
                view_state.locale,
                "s.stdio.epw@energyplus/*#editor",
                &semio_plugin::TreeWindows::for_body(view_state, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY),
            )
            .map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_snapshot_source(
                doc,
                view_state.locale
            )
            .map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}

pub(crate) fn epw_row_revision(record: &crate::standards::energyplus::subsets::any::schema::snapshot::EpwRecord) -> String {
    semio_plugin::app::DocumentWindowKit::text_revision(&semio_s_artifact_stdio_contract::editing::snapshot_edit_source(record))
}

/// 🔐️ The token an agent's omitted `set-cell` revision is admitted against: the addressed record's row token, as its rendered
/// binding carries it; a row out of range is refused exactly as the edit itself would refuse it.
fn epw_agent_target_revision(snapshot: &EpwSnapshot, args: &semio_framework_value::DslValue) -> Result<Option<String>, Fault> {
    let row = semio_s_artifact_stdio_contract::window_kit_required_index_argument(Some(args), "row")?;
    let record = snapshot
        .records
        .get(row as usize)
        .ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.row-range"), format!("EPW row {row} is outside the {} available records", snapshot.records.len())))?;
    Ok(Some(epw_row_revision(record)))
}

pub fn epw_set_cell_emit(snapshot: &EpwSnapshot, row: u32, column: &str, revision: &str, value: &str) -> Result<Emit<EpwMutation>, Fault> {
    let field_index = main::EPW_TABLE_COLUMNS
        .iter()
        .position(|candidate| candidate == &column)
        .ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.column-range"), format!("EPW column '{column}' is not an editable record field")))?;
    let record = snapshot
        .records
        .get(row as usize)
        .ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.row-range"), format!("EPW row {row} is outside the {} available records", snapshot.records.len())))?;
    if epw_row_revision(record) != revision {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.row-conflict"), format!("EPW row {row} changed before this cell draft was applied")));
    }
    Ok(Emit { artifact_mutations: vec![EpwMutation::SetRecordField(set_record_field::SetRecordField { record_index: row as usize, field_index, value: value.to_string() })], ..Default::default() })
}

impl semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor for EpwEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&semio_s_artifact_stdio_contract::editing::SnapshotEditEvent> {
        match command {
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) => Some(event),
            _ => None,
        }
    }

    fn snapshot_edit_rules() -> &'static semio_s_artifact_stdio_contract::editing::EditRules {
        &crate::editor::epw::edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &semio_s_artifact_stdio_contract::editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditEvent::SetValue { path, value } = event else { return Ok(None) };
        let segments: Vec<&str> = path.split('/').skip(1).collect();
        let ["records", row, column] = segments.as_slice() else { return Ok(None) };
        let fail = |message: String| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.epw.record-edit"), message);
        let row = row.parse::<usize>().map_err(|error| fail(error.to_string()))?;
        snapshot.records.get(row).ok_or_else(|| fail(format!("EPW row {row} is outside the {} available records", snapshot.records.len())))?;
        let field_index = main::EPW_TABLE_COLUMNS.iter().position(|candidate| candidate == column).ok_or_else(|| fail(format!("EPW column '{column}' is not an editable record field")))?;
        let semio_framework_value::DslValue::String(value) = value else { return Err(fail("an EPW record column is text".into())) };
        Ok(Some(vec![EpwMutation::SetRecordField(set_record_field::SetRecordField { record_index: row, field_index, value: value.clone() })]))
    }
}

semio_s_artifact_stdio_contract::bounded_native_editing_editor! {
    editor: EpwEditor,
    tools: ["set-cell"],
    payload_schema: "semio.stdio.epw-cell-edit-command.v1",
    reduce: |command, snapshot| {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(EpwEditorCommand::SetCell { row, column, revision, value }) = command else {
            return Err(Fault::new(
                semio_plugin::FaultOrigin::App,
                semio_plugin::FaultCode::new("stdio.epw.command-mismatch"),
                "EPW cell editing received another command",
            ));
        };
        epw_set_cell_emit(snapshot, *row, column, revision, value)
    },
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_epw_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(EPW_EDITOR_DIALECT)
        .document(["stdio", "epw"])
        .icon_id("cloud-sun")
        .mode_def(edit::definition())
        .default_mode_id(edit::EPW_EDIT_MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_details_window_definition()).window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_source_window_definition())
        .default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID))
        .media_output(semio_plugin::native_snapshot_export::snapshot_pack_output_port())
        .command(semio_plugin::native_snapshot_export::snapshot_pack_export_command("weather-snapshot.pack"));
    semio_s_artifact_stdio_contract::editing::snapshot_edit_commands_with(builder).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_epw_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::EpwEditor>(&definition, &(<super::EpwEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }

    /// 🪟️ The reference document's Details window renders in both locales and its tree retires with the arena.
    #[test]
    fn renders_the_reference_documents_details_window() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let snapshot = (<super::EpwEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document");
        let history = semio_plugin::HistoryView::empty();
        let document = semio_plugin::ArtifactView::new(&snapshot, &history);
        let config = <<super::EpwEditor as semio_plugin::ArtifactEditor>::Config as Default>::default();
        let configuration = semio_plugin::ConfigView { snapshot: &config, window: None };
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let tree = <super::EpwEditor as semio_plugin::ArtifactEditor>::render(semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY, &document, &configuration, &view).unwrap_or_else(|error| panic!("details render refused: {error:?}"));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("details projection: {reason}"));
        }
    }
}
