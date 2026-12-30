//! 📮️ Issues a revision-bound original source for one selected DIN hourly destination.
use semio_framework_hash::Sha256;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_s_artifact_norm_din16798_mutations::Din16798Mutation;
use semio_plugin::original_media::{OriginalMediaLoan, RawMediaIntent, ORIGINAL_MEDIA_COMMAND_KIND, RAW_MEDIA_BYTES, ORIGINAL_TEXT_DRAFT_ACTION, text_draft_target, issue::issue_args};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::__value::retained_clone::RetainedCloneProgress;
use semio_plugin::{AppOperationContext, ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation, RequestId};

/// 📨️ Carries only the destination and original publication receipt.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "issue-hourly-source")]
pub struct IssueHourlySource { pub path: String, pub publication_revision: u64 }

/// 🚫️ Only the retained command may issue an original source loan.
pub fn handle(_: &IssueHourlySource, _: &ArtifactView<'_, Din16798Snapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Din16798Mutation, NoConfigMutation>, Fault> { Err(Fault::from("hourly source requires its retained operation")) }

/// 🌉️ Decodes the bounded action metadata without carrying draft text.
pub fn decode_action(args: Option<&semio_framework_value::DslValue>) -> Result<crate::Din16798Command, Fault> {
    let Some(semio_framework_value::DslValue::Object(rows)) = args else { return Err(Fault::from("hourly source action requires its metadata")); };
    if rows.len() != 2 || rows.iter().filter(|(key, _)| key == "path").count() != 1 || rows.iter().filter(|(key, _)| key == "publicationRevision").count() != 1 { return Err(Fault::from("hourly source action metadata changed")); }
    let path = args.and_then(|value| value.get("path")).and_then(semio_framework_value::DslValue::as_str).filter(|path| path.len() <= 1024).ok_or_else(|| Fault::from("hourly source path is invalid"))?;
    let raw = args.and_then(|value| value.get("publicationRevision")).and_then(semio_framework_value::DslValue::as_str).ok_or_else(|| Fault::from("hourly source revision is invalid"))?;
    let revision: u64 = raw.parse().map_err(|_| Fault::from("hourly source revision is invalid"))?;
    if revision.to_string() != raw { return Err(Fault::from("hourly source revision is invalid")); }
    Ok(crate::Din16798Command::IssueHourlySource(IssueHourlySource { path: path.into(), publication_revision: revision }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ScanBinding { path: [u8; 32], document_id: [u8; 32], revision: [u8; 32], operation: u64, generation: u64, instance: u32, snapshot: usize }

/// 🧭️ Walks the immutable zone owner one paid row at a time.
#[derive(Default)]
pub struct HourlySourceWork { index: usize, matches: u8, binding: Option<ScanBinding> }

impl HourlySourceWork {
    /// 📍️ Returns the accepted zone frontier.
    pub fn position(&self) -> usize { self.index }

    /// 📨️ Advances the original issuer without scanning the full document in one turn.
    pub fn advance(&mut self, path: &str, publication_revision: u64, operation: &AppOperationContext, document: &Din16798Snapshot, interaction: &semio_os_kernel::InteractionState, cx: &mut StepContext<'_>) -> Result<Option<Emit<Din16798Mutation, NoConfigMutation>>, OriginalTurnFailure> {
        let work = 2048u64 + ((path.len().min(1024) + operation.parent_document_id.len().min(1024)) as u64) * 8;
        let charge = RetainedCloneProgress { copied_items: 4, copied_bytes: 16_384, retained_capacity_bytes: 8_192, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work || cx.retained_grant().maximum_depth < 2 || !charge.fits(cx.retained_grant()) { return Ok(None); }
        if path.len() > 1024 || operation.parent_document_id.len() > 1024 { return Err(Fault::from("hourly source destination exceeds its bound").into()); }
        if publication_revision != u64::from_be_bytes(operation.canonical_base_revision[..8].try_into().expect("publication revision width")) { return Err(Fault::from("hourly source publication revision changed").into()); }
        let selected = interaction.selection.get("norm.din16798").filter(|selection| selection.ids.len() == 1).and_then(|selection| selection.ids.first()).ok_or_else(|| Fault::from("hourly source requires one selected zone"))?;
        let zone = selected.strip_prefix("zones[id=").and_then(|value| value.strip_suffix(']')).unwrap_or(selected);
        let addressed = path.strip_prefix("zones[id=").and_then(|value| value.strip_suffix("].hourlyComfort"));
        let valid_id = addressed.is_some_and(|id| !id.is_empty() && !id.contains([']', '.', '=']));
        let rule = semio_s_artifact_norm_din16798_mutations::EDIT_RULES.set_field.iter().any(|rule| rule.path == "zones[].hourlyComfort" && rule.kind == "change-zone-hourly-comfort" && !rule.value.is_empty());
        if !valid_id || addressed != Some(zone) || !rule { return Err(Fault::from("hourly source destination changed").into()); }
        let binding = ScanBinding { path: Sha256::digest(path.as_bytes()), document_id: Sha256::digest(operation.parent_document_id.as_bytes()), revision: operation.canonical_base_revision, operation: operation.operation_id, generation: operation.generation, instance: operation.app_instance_id, snapshot: document as *const _ as usize };
        if self.binding.is_some_and(|previous| previous != binding) { return Err(Fault::from("hourly source owner changed").into()); }
        if let Some(item) = document.zones.get(self.index) {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() };
            cx.consume_retained(progress)?;
            cx.consume_fuel(work);
            self.binding = Some(binding);
            if item.id == zone { self.matches = self.matches.saturating_add(1); }
            self.index += 1;
            return Ok(None);
        }
        if self.matches != 1 { return Err(Fault::from("hourly source destination changed").into()); }
        cx.consume_fuel(work - RawMediaIntent::ISSUE_WORK - 2);
        let digest = binding.path;
        let loan = OriginalMediaLoan { operation_id: operation.operation_id, generation: operation.generation, instance_id: operation.app_instance_id, document_id: &operation.parent_document_id, base_revision: &operation.canonical_base_revision };
        let mut intent = None;
        if !RawMediaIntent::issue(loan, text_draft_target(publication_revision, &digest), ORIGINAL_MEDIA_COMMAND_KIND, RAW_MEDIA_BYTES, &mut intent, cx)? { return Ok(None); }
        let args = issue_args(intent.as_ref().expect("admitted hourly source"), cx)?.ok_or_else(|| Fault::from("hourly source issue exhausted its grant"))?;
        let accept = "application/json,.json".to_owned();
        let import_action = ORIGINAL_TEXT_DRAFT_ACTION.to_owned();
        let bytes = accept.capacity() + import_action.capacity();
        let emit = Emit::effect(Effect::RequestFileOpen { req: RequestId(0x44484f55), accept, read_as: None, import_action, multiple: false, args: Some(args), max_file_bytes: Some(RAW_MEDIA_BYTES as u32) });
        let bytes = bytes + emit.effects.capacity() * std::mem::size_of::<Effect>();
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(emit))
    }
}

/// 🏷️ Tool identity for the revision-bound source issuer.
pub const TOOL: &str = "issueHourlySource";

/// 📏️ Bounds command input and every retained issuer turn.
pub fn contract() -> semio_framework::ToolExecutionContract { semio_framework::ToolExecutionContract::resumable(8192, 131_072, 24_576, 33_554_432, 7_500, 64, 1) }

/// 🏭️ Owns the sole retained source-issuer tool registration.
pub struct HourlySourceFactory { keys: Vec<semio_framework::ToolFactoryKey> }
impl HourlySourceFactory {
    /// 🌱️ Binds the factory to its mounted controller.
    pub fn new(controller: &str) -> Self { Self { keys: vec![semio_framework::ToolFactoryKey::new(controller, TOOL)] } }
}
impl semio_framework::ToolJobFactory for HourlySourceFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<crate::Din16798PlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<crate::Din16798PlayApp>>;
    fn keys(&self) -> &[semio_framework::ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "semio.norm.din16798.hourly-source-command.v1" }
    fn classification(&self) -> semio_plugin::InteractiveJobClassification { semio_plugin::InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: 8192, checkpoint_resume: false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for HourlySourceFactory {
    type Owner = semio_plugin::EditorApp<crate::Din16798PlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[TOOL];
    const DOCUMENT_SCHEMA: &'static str = crate::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[semio_plugin::ArtifactToolPublicationContract { tool_id: TOOL, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }];
}

impl semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<crate::Din16798PlayApp>> for HourlySourceWork {
    fn tool_id(&self) -> &'static str { TOOL }
    fn extent(&self, command: &crate::Din16798Command, _: &Din16798Snapshot, _: &semio_os_kernel::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<crate::Din16798PlayApp>>>) -> Option<usize> { matches!(command, crate::Din16798Command::IssueHourlySource(_)).then_some(1) }
    fn reports_progress(&self) -> bool { true }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }
    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<crate::Din16798PlayApp>>, cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<semio_plugin::EditorApp<crate::Din16798PlayApp>>, OriginalTurnFailure> {
        let crate::Din16798Command::IssueHourlySource(command) = input.command else { return Err(Fault::from("hourly source command changed").into()); };
        let before = self.position();
        match self.advance(&command.path, command.publication_revision, input.operation, input.snapshot, input.interaction, cx)? {
            Some(emit) => Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(emit)),
            None if self.position() != before => Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Progress { stage: "hourly-zone-scan", preview: b"" }),
            None => Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Pending { stage: "hourly-source-admission", preview: b"" }),
        }
    }
}

/// 🧾️ Proves the issuer's distinct bounded tool contract.
pub struct HourlySourceProof;
impl HourlySourceProof {
    /// 📚️ Returns the issuer factory proof for the editor catalogue.
    pub fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> { Self::bounded_first_step_tool_proofs() }
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<crate::Din16798PlayApp>,
        owner_file: "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.norm-energy.din16798@1/*#editor", artifact_schema: "semio.norm.din16798/v1",
        factory: "HourlySourceFactory", factory_type: HourlySourceFactory, contract: contract(), tools: ["issueHourlySource"]
    }
}
