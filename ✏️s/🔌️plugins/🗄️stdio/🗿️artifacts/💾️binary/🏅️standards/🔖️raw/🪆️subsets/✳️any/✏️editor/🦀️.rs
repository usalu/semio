//! 💾️ Binary editor — the FIRST authored `ArtifactEditor` surface for `s.stdio.binary@raw/*`
//! (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET). `BinarySnapshot` is the simplest
//! possible document: one opaque `bytes: Vec<u8>` buffer. One window, `🪟️main` (`TextWindowKit`),
//! renders it as a complete paged hex dump; its `textEdit` action funnels through the one typed command
//! this surface declares, `BinaryEditorCommand::SpliceText`, which receives the change set the editor made to the hex text (ranges of hex
//! digits) and emits one `BinaryMutation::ReplaceByteRange` per touched byte run — the bytes the ranges cover, replaced by the bytes
//! the edited digits mean — through the artifact-owned retained command factory.

use crate::editor::binary::modes::edit;
use crate::editor::binary::modes::edit::windows::main;
use crate::schema::mutations::replace_byte_range;
use crate::{BinaryMutation, BinarySnapshot, STDIO_BINARY_DOCUMENT_SCHEMA};
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::retained_command::{ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
#[cfg(test)]
use semio_plugin::Component;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::InteractiveJobClassification;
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
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::ToolJobFactoryError;
use semio_plugin::ToolOperationSpec;
use semio_ui_locale::Label;

//#region 🔖️Dialect
/// 🎯️ This surface's dialect coordinate — `s.stdio.binary@raw/*`, verified against this artifact's
/// own `🏅️standards/🔖️raw/🪆️subsets/✳️any` location on disk. No reusable const exists on the
/// artifact's own root `🦀️.rs` (checked before adding this), so it is inlined here and
/// reused for both `impl ArtifactEditor` and the manifest below.
pub const BINARY_EDITOR_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.binary", standard: StandardId("raw"), subset: SubsetId("*") };
//#endregion 🔖️Dialect

//#region 🔖️Command
/// ✏️ The editor's typed command channel — exactly the one edit the `🪟️main` window's
/// `editable_window_kind()` action (`replace-text`, contract §2.6) can trigger.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum BinaryEditorCommand {
    #[dsl(key = "splice-binary-text")]
    SpliceText { splices: String },
}

//#region 🔖️OpCodec
/// 🎯️ Handcrafted (P6: `#[derive(semio_framework_dsl_record_derive::DslEnum)]` emits `DslVariants` only — `OpText`/`OpBinary` are
/// handcrafted per artifact). Same shape as `energy`'s `EnergyModelEditorCommand`.
impl protocol::OpText for BinaryEditorCommand {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown operation line '{line}'"), semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

impl protocol::OpBinary for BinaryEditorCommand {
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
semio_s_artifact_stdio_contract::snapshot_editing_command_roster!(BinaryEditorCommand, ["textEdit"]);
//#endregion 🔖️OpCodec
//#endregion 🔖️Command

//#region 🔖️TextParse
/// 📐️ Parses `render()`'s hex dump back into bytes: strips `#`-prefixed comment lines and
/// whitespace, then decodes the remaining contiguous hex — same convention
/// `BinarySnapshot::parse_dsl` already uses. `None` on odd length or an invalid hex digit — the
/// caller rejects the complete command, never a partial apply.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_hex_dump(text: &str) -> Option<Vec<u8>> {
    let hex: String = text.lines().filter(|line| !line.trim_start().starts_with('#')).collect::<Vec<_>>().join("").chars().filter(|c| !c.is_whitespace()).collect();
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let mut chars = hex.chars();
    while let (Some(high), Some(low)) = (chars.next(), chars.next()) {
        let high = high.to_digit(16)?;
        let low = low.to_digit(16)?;
        bytes.push(((high << 4) | low) as u8);
    }
    Some(bytes)
}
//#endregion 🔖️TextParse

//#region 🧵️RetainedTextRoute
const BINARY_TEXT_ACTION_ID: &str = "textEdit";
const BINARY_TEXT_TOOL_IDS: &[&str] = &[BINARY_TEXT_ACTION_ID];
const BINARY_TEXT_PAYLOAD_SCHEMA: &str = "stdio.binary.text-edit.v1";
const BINARY_TEXT_MAXIMUM_RAW_BYTES: usize = 4 * store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
const BINARY_TEXT_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: BINARY_TEXT_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] }];

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn binary_text_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(BINARY_TEXT_MAXIMUM_RAW_BYTES, 4_096, 1, main::HEX_EDITOR_MAX_BYTES, 7_500)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn binary_command_id(command: &semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<BinaryEditorCommand>) -> &'static str {
    semio_s_artifact_stdio_contract::editing::snapshot_editing_command_id(command, |_| BINARY_TEXT_ACTION_ID)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn binary_text_emit(command: &semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<BinaryEditorCommand>, snapshot: &BinarySnapshot) -> Result<Emit<BinaryMutation>, Fault> {
    let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(BinaryEditorCommand::SpliceText { splices }) = command else {
        return Err(Fault::from("stdio-binary-snapshot-edit-routed-to-native-reducer"));
    };
    let ranges = semio_s_artifact_stdio_contract::draft_splices_from_json(splices)?;
    Ok(Emit::mutations(binary_hex_ranges(&snapshot.bytes, &ranges)?))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn binary_invalid_hex() -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.binary.invalid-hex"), "The byte editor contains an odd digit count or a non-hexadecimal digit.")
}

/// ✂️ The byte runs a hex-window change set covers. The window shows the bytes as contiguous lowercase hex (two digits per byte) followed
/// by an informational comment line; a range of hex digits edits the bytes it touches, so each run of ranges that touch the same bytes is ONE
/// `replace-byte-range` — the touched bytes, replaced by the bytes the edited digits mean (whitespace and `#` comment lines inside the
/// edited digits are ignored). A range wholly inside the comment is informational and moves nothing; a range that crosses between the
/// digits and the comment, or leaves the window, is refused. Runs are emitted last first, so every offset is a base offset.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn binary_hex_ranges(bytes: &[u8], ranges: &[semio_s_artifact_stdio_contract::DraftSplice]) -> Result<Vec<BinaryMutation>, Fault> {
    let hex: Vec<char> = bytes.iter().flat_map(|byte| format!("{byte:02x}").chars().collect::<Vec<_>>()).collect();
    let digits = hex.len();
    let window = digits + format!("\n# total bytes: {}", bytes.len()).chars().count();
    let mut runs: Vec<(usize, usize, Vec<&semio_s_artifact_stdio_contract::DraftSplice>)> = Vec::new();
    for range in ranges {
        let end = range.offset.checked_add(range.delete).filter(|end| *end <= window).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.binary.splice-out-of-range"), "a range of the change set leaves the byte editor"))?;
        if range.offset > digits && end <= window {
            continue;
        }
        if end > digits || (range.offset == digits && range.delete > 0) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.binary.splice-crosses-comment"), "a range of the change set crosses between the hex digits and the comment line"));
        }
        let (low, high) = (range.offset / 2, end.div_ceil(2));
        match runs.last_mut() {
            Some(run) if low <= run.1 => {
                run.1 = run.1.max(high);
                run.2.push(range);
            }
            _ => runs.push((low, high, vec![range])),
        }
    }
    let mut mutations = Vec::new();
    for (low, high, members) in runs.into_iter().rev() {
        let mut edited = String::new();
        let mut position = low * 2;
        for range in &members {
            edited.extend(&hex[position..range.offset]);
            edited.push_str(&range.insert);
            position = range.offset + range.delete;
        }
        edited.extend(&hex[position..high * 2]);
        let insert = parse_hex_dump(&edited).ok_or_else(binary_invalid_hex)?;
        if bytes[low..high] != insert[..] {
            mutations.push(BinaryMutation::ReplaceByteRange(replace_byte_range::ReplaceByteRange { offset: low, remove_len: high - low, insert }));
        }
    }
    Ok(mutations)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn binary_text_reduce(
    command: &semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<BinaryEditorCommand>,
    snapshot: &BinarySnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<BinaryEditor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<BinaryMutation>, Fault> {
    binary_text_emit(command, snapshot)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn binary_text_extent(command: &semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<BinaryEditorCommand>, _snapshot: &BinarySnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command {
        semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(BinaryEditorCommand::SpliceText { splices }) => semio_s_artifact_stdio_contract::draft_splices_from_json(splices).ok().map(|ranges| ranges.len().max(1)),
        _ => None,
    }
}

struct BinaryTextCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl BinaryTextCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: BINARY_TEXT_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for BinaryTextCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<BinaryEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<BinaryEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        BINARY_TEXT_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        binary_text_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: BINARY_TEXT_MAXIMUM_RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for BinaryTextCommandJobFactory {
    type Owner = EditorApp<BinaryEditor>;
    const TOOL_IDS: &'static [&'static str] = BINARY_TEXT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_BINARY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BINARY_TEXT_PUBLICATION_CONTRACTS;
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn build_binary_text_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<BinaryEditor>>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    if original.tool_id != BINARY_TEXT_ACTION_ID {
        return Ok(false);
    }
    if binary_command_id(&original.command) != original.tool_id {
        return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-binary-text-command-tool-mismatch").into());
    }
    let tool_id = binary_command_id(&original.command);
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, binary_command_id, BINARY_TEXT_MAXIMUM_RAW_BYTES, main::HEX_EDITOR_MAX_BYTES, false, |request| BoundedArtifactCommandWork::new(tool_id, binary_text_reduce, binary_text_extent))
}
//#endregion 🧵️RetainedTextRoute

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct BinaryEditor;

impl ArtifactEditor for BinaryEditor {
    type Snapshot = BinarySnapshot;
    type Mutation = BinaryMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<BinaryEditorCommand>;

    const DIALECT: Dialect = BINARY_EDITOR_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_BINARY_DOCUMENT_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_encoded_binary_receiving().with_original_target(store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.binary@raw", extension: ".bin", media_type: "application/octet-stream", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        Ok(snapshot.bytes.clone())
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        Ok(BinarySnapshot { schema: STDIO_BINARY_DOCUMENT_SCHEMA.into(), bytes: bytes.to_vec() })
    }


    semio_s_artifact_stdio_contract::snapshot_details_editor_support! {
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.stdio.binary@raw/*#editor",
        artifact_schema: "stdio.binary",
        preparation: "stdio-binary-snapshot-edit",
        native: {
            factory_name: "BinaryTextCommandJobFactory",
            factory_type: BinaryTextCommandJobFactory,
            contract: binary_text_contract(),
            build: build_binary_text_tool_job,
            tools: ["textEdit"]
        },
    }

    fn command_id(command: &Self::Command) -> &'static str {
        binary_command_id(command)
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        semio_s_artifact_stdio_contract::editing::snapshot_editing_command_from_action(action, args, |action, args| match action {
            "textEdit" => Ok(BinaryEditorCommand::SpliceText { splices: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "splices")? }),
            other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.binary.unhandled-action"), format!("unknown binary editor action '{other}'"))),
        })
    }

    fn reference_birth()->Option<fn()->Result<BinarySnapshot,semio_plugin::Fault>>{Some(||{
        Ok(BinarySnapshot::default())
    })}

    /// ✏️ Parses the hex text and, if well-formed, replaces exactly the bytes it changed via ONE
    /// `BinaryMutation::ReplaceByteRange` (the shared prefix and suffix stay; nothing when unchanged). Malformed
    /// hex (odd length or an invalid digit) returns a fault without changing the document.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(BinaryEditorCommand::SpliceText { .. }) = command else {
            let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) = command else { unreachable!() };
            return <Self as semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot);
        };
        binary_text_emit(command, doc.snapshot)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => {
                let publication_revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                main::render(doc.snapshot, view_state.locale, publication_revision).map(semio_plugin::built_to_component_tree)
            }
            semio_s_artifact_stdio_contract::editing::ARTIFACT_TREE_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.binary@raw/*#editor").map(semio_plugin::built_to_component_tree),
            semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY => semio_s_artifact_stdio_contract::editing::render_snapshot_details(
                doc,
                view_state.locale,
                "s.stdio.binary@raw/*#editor",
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

impl semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor for BinaryEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&semio_s_artifact_stdio_contract::editing::SnapshotEditEvent> {
        match command {
            semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Edit(event) => Some(event),
            _ => None,
        }
    }

    fn snapshot_edit_rules() -> &'static semio_s_artifact_stdio_contract::editing::EditRules {
        &crate::editor::binary::edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &semio_s_artifact_stdio_contract::editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        use semio_s_artifact_stdio_contract::editing::SnapshotEditEvent;
        let path = match event {
            SnapshotEditEvent::SetValue { path, .. } | SnapshotEditEvent::InsertValue { path, .. } | SnapshotEditEvent::RemoveValue { path } | SnapshotEditEvent::MoveValue { path, .. } | SnapshotEditEvent::RenameKey { path, .. } => path,
            SnapshotEditEvent::ReplaceSource { .. } => return Ok(None),
        };
        if path != "/bytes" && !path.starts_with("/bytes/") {
            return Ok(None);
        }
        let fail = |message: String| Fault::from(message);
        let octet = |value: &semio_framework_value::DslValue| match value {
            semio_framework_value::DslValue::Number(number) => number.as_u64().and_then(|value| u8::try_from(value).ok()).ok_or_else(|| fail("a byte is an integer from 0 to 255".to_string())),
            _ => Err(fail("a byte is an integer from 0 to 255".to_string())),
        };
        let index = |segment: &str, length: usize, insertion: bool| -> Result<usize, Fault> {
            if insertion && segment == "-" {
                return Ok(length);
            }
            segment.parse::<usize>().ok().filter(|index| if insertion { *index <= length } else { *index < length }).ok_or_else(|| fail(format!("byte index '{segment}' is outside 0..{length}")))
        };
        let range = |offset: usize, remove_len: usize, insert: Vec<u8>| BinaryMutation::ReplaceByteRange(replace_byte_range::ReplaceByteRange { offset, remove_len, insert });
        let length = snapshot.bytes.len();
        let element = path.strip_prefix("/bytes/");
        Ok(Some(match (event, element) {
            (SnapshotEditEvent::SetValue { value, .. }, None) => {
                if !matches!(value, semio_framework_value::DslValue::Array(_) | semio_framework_value::DslValue::Bytes(_)) {
                    return Err(fail("the bytes are a list of integers".to_string()));
                }
                let inserted = <Vec<u8> as semio_framework_value::FromValue>::from_value(value.clone()).map_err(|error| fail(error.to_string()))?;
                if inserted == snapshot.bytes { Vec::new() } else { vec![range(0, length, inserted)] }
            }
            (SnapshotEditEvent::SetValue { value, .. }, Some(segment)) => {
                let (at, byte) = (index(segment, length, false)?, octet(value)?);
                if snapshot.bytes[at] == byte { Vec::new() } else { vec![range(at, 1, vec![byte])] }
            }
            (SnapshotEditEvent::InsertValue { value, .. }, Some(segment)) => vec![range(index(segment, length, true)?, 0, vec![octet(value)?])],
            (SnapshotEditEvent::RemoveValue { .. }, Some(segment)) => vec![range(index(segment, length, false)?, 1, Vec::new())],
            (SnapshotEditEvent::MoveValue { from, .. }, Some(segment)) => {
                let origin = index(from.strip_prefix("/bytes/").ok_or_else(|| fail("a byte moves within the bytes".to_string()))?, length, false)?;
                let target = index(segment, length - 1, true)?;
                if origin == target { Vec::new() } else { vec![range(origin, 1, Vec::new()), range(target, 0, vec![snapshot.bytes[origin]])] }
            }
            _ => return Ok(None),
        }))
    }
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_binary_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(BINARY_EDITOR_DIALECT)
        .document(["stdio", "binary"])
        .icon_id("binary")
        .mode_def(edit::definition())
        .default_mode_id(edit::BINARY_EDIT_MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_details_window_definition()).window_kind_def(semio_s_artifact_stdio_contract::editing::snapshot_source_window_definition())
        .default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID));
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
        let definition = super::create_binary_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::BinaryEditor>(&definition, &(<super::BinaryEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
