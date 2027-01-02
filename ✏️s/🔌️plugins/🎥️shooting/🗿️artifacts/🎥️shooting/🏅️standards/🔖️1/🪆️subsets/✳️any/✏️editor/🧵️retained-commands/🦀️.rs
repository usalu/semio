//! 🧵️ Retained commands of the shooting editor: the bounded tool ids and limits and the bounded command job factory. See [`super`].

use super::*;
use crate::editor::shooting::transient::ShootingTransientMutation;

//#region 🔖️ShootingPlayApp
//#region 🧵️RetainedCommands
/// 🧵️ Every shell-reachable verb is a bounded first-step tool (ticket 26/09/16/SHOOTING-PLUGIN-END-TO-END):
/// the framework refuses UI dispatch of any command not classified `Migrated`, so a partial roster left
/// every panel/measure/viewport gesture dead. Order mirrors the `ShootingCommand` rows.
pub const SHOOTING_BOUNDED_TOOL_IDS: &[&str] = &[
    "setActiveExample",
    "setActiveShot",
    "setActiveAsset",
    "setShotCamera",
    "saveCamera",
    "setSunAzimuth",
    "setSunElevation",
    "setSunIntensity",
    "setAmbientIntensity",
    "setMaterialRoughness",
    "setShadowEnabled",
    "setShadowSoftness",
    "setShadowOpacity",
    "toggleSun",
    "setActiveShotLabel",
    "setActiveShotFormat",
    "setActiveShotShape",
    "patchShots",
    "patchAssets",
    "addShot",
    "addAsset",
    "resetSnapshot",
    "translateSelection",
    "rotateSelection",
    "scaleSelection",
    "setCamera",
    "loadSavedCamera",
    "setCenterModel",
    "setShotSelection",
    "worldPointerDown",
    "worldPointerMove",
    "saveDownload",
    "importAssetRequest",
    "exportActiveShot",
    "exportAllShots",
    "registerSourceLayers",
    "setStandardView",
    "setShotView",
    "useCurrentView",
    "viewThroughShot",
    "replaceAssetRequest",
    "deleteAsset",
    "duplicateShots",
    "deleteShots",
    "moveShots",
    "toggleShotSelection",
    "applyShotStyle",
    "copyShotStyle",
    "setShotSection",
    "clearShotSection",
    "exportActiveShotPdf",
    "exportAllShotsPdf",
    "exportActiveShotDxf",
    "exportAllShotsDxf",
    "copyActiveShot",
    "removeSelection",
    "duplicateSelection",
    "dropShots",
];

/// 📂️ The commands that carry one whole picked file, reassembled by the framework's import staging before they run.
pub const SHOOTING_FILE_IMPORT_TOOL_IDS: &[&str] = &["importSnapshotJson", "importAsset", "replaceAsset"];

pub const SHOOTING_BREP_PICKER_TOOL_IDS: &[&str] = &["openBrepPicker"];
pub const SHOOTING_BREP_PICKER_RAW_BYTES: usize = 4096;
pub const SHOOTING_BREP_PICKER_EXTENSION: &str = ".sbrep";
pub const SHOOTING_BREP_PICKER_FILE_BYTES: u32 = semio_s_stdio_brep_preview::brep::INLINE_CARRIER_MAX_BYTES as u32;

const SHOOTING_RETAINED_PAYLOAD_SCHEMA: &str = "shooting.shooting.tool-command.v1";

pub const SHOOTING_BOUNDED_RAW_BYTES: usize = 65_536;

pub const SHOOTING_BOUNDED_WORK_ITEMS: usize = 1;

pub use crate::editor::shooting::commands::asset::{SHOOTING_ASSET_FILE_BYTES, SHOOTING_ASSET_INLINE_BYTES};

/// 📏️ One fully staged file plus the command fields around it.
pub const SHOOTING_FILE_IMPORT_RAW_BYTES: usize = semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES + 4_096;

pub const SHOOTING_FILE_IMPORT_OUTPUT_BYTES: usize = 32 * 1_024 * 1_024;

pub fn shooting_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(SHOOTING_BOUNDED_RAW_BYTES, 64, SHOOTING_BOUNDED_WORK_ITEMS as u64, 262_144, 7_500)
}

pub fn shooting_file_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(SHOOTING_FILE_IMPORT_RAW_BYTES, 64, SHOOTING_BOUNDED_WORK_ITEMS as u64, SHOOTING_FILE_IMPORT_OUTPUT_BYTES, 7_500)
}

/// 📐️ The wire ceiling of one owned tool, `None` for a tool this editor does not own.
pub fn shooting_brep_picker_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(SHOOTING_BREP_PICKER_RAW_BYTES, 1, semio_plugin::original_media::RawMediaIntent::ISSUE_WORK + 5, 4096, 7_500, 1, 1)
}

pub fn shooting_tool_raw_bytes(tool_id: &str) -> Option<usize> {
    if SHOOTING_BREP_PICKER_TOOL_IDS.contains(&tool_id) {
        return Some(SHOOTING_BREP_PICKER_RAW_BYTES);
    }
    if SHOOTING_FILE_IMPORT_TOOL_IDS.contains(&tool_id) {
        return Some(SHOOTING_FILE_IMPORT_RAW_BYTES);
    }
    SHOOTING_BOUNDED_TOOL_IDS.contains(&tool_id).then_some(SHOOTING_BOUNDED_RAW_BYTES)
}

/// 📏️ The command bridge uses the same wire ceiling as the registered tool.
pub fn shooting_command_maximum_raw_bytes(command: &ShootingCommand) -> usize {
    shooting_tool_raw_bytes(command.command_id()).unwrap_or(semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM)
}

pub fn shooting_bounded_extent(command: &ShootingCommand, _snapshot: &ShootingSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    shooting_tool_raw_bytes(command.command_id()).map(|_| SHOOTING_BOUNDED_WORK_ITEMS)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
pub fn shooting_bounded_reduce(
    command: &ShootingCommand,
    snapshot: &ShootingSnapshot,
    config: &ShootingConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<ShootingPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<ShootingMutation, ShootingConfigMutation, NoDraftMutation>, Fault> {
    if shooting_tool_raw_bytes(command.command_id()).is_none() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("shooting.retained.route"), "the bounded Shooting reducer rejects resumable routes"));
    }
    let mut ctx = ShootingDispatchCtx { selected_asset_ids: interaction.selection.get(SHOOTING_INTERACTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default(), models: context.map(|context| context.transient.models.clone()).unwrap_or_default(), viewport: context.map(|context| context.transient.viewport.clone()).unwrap_or_default(), view: context.and_then(|context| context.view_state.clone()) };
    command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None }, &mut ctx)
}

pub struct ShootingCommandWork {
    tool_id: &'static str,
    consumed: bool,
}

impl ShootingCommandWork {
    pub fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false }
    }
}

impl semio_plugin::retained_command::ArtifactCommandWork<EditorApp<ShootingPlayApp>> for ShootingCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &ShootingCommand, snapshot: &ShootingSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<ShootingPlayApp>>>) -> Option<usize> {
        (!self.consumed && command.command_id() == self.tool_id).then(|| shooting_bounded_extent(command, snapshot, interaction)).flatten()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<ShootingPlayApp>>, _cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<ShootingPlayApp>>, semio_plugin::__job::OriginalTurnFailure> {
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        if self.consumed || input.command.command_id() != self.tool_id {
            return Err(Fault::from("shooting-command-work-terminal").into());
        }
        self.consumed = true;
        if let ShootingCommand::RegisterSourceLayers(report) = input.command {
            let transient = input.context.map(|context| context.transient.as_ref().clone()).unwrap_or_default();
            return Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                emit: Emit::default(),
                ephemeral: semio_plugin::EphemeralEmit {
                    presence: Vec::new(),
                    transient: vec![ShootingTransientMutation::Snapshot { transient: transient.with_report(&report.token, &report.layers, report.truncated, &report.bounds) }],
                    window_transient: Vec::new(),
                },
            });
        }
        let emit = shooting_bounded_reduce(input.command, input.snapshot, input.config, input.history, input.interaction, input.hover, input.context, input.operation)?;
        let viewport = match input.command {
            ShootingCommand::SetCamera(report) => input.context.and_then(|context| context.transient.with_viewport(&report.viewport)),
            _ => None,
        };
        if viewport.is_none() && !emit.config_mutations.iter().any(|mutation| matches!(mutation, ShootingConfigMutation::SetShotSelection(_) | ShootingConfigMutation::SetCamera(_))) {
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        let mut presence = input.context.and_then(|context| context.presence_view()).map(|view| view.local.clone()).unwrap_or_default();
        for mutation in &emit.config_mutations {
            match mutation {
                ShootingConfigMutation::SetShotSelection(selection) => {
                    presence.selected_shot_ids = selection.shot_ids.clone();
                }
                ShootingConfigMutation::SetCamera(camera) => {
                    presence.camera = camera.camera.clone();
                }
                _ => {}
            }
        }
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
            emit,
            ephemeral: semio_plugin::EphemeralEmit {
                presence: vec![ShootingPresenceMutation::ReplacePresence(crate::editor::shooting::presence::ReplacePresence { presence })],
                transient: viewport.into_iter().map(|transient| ShootingTransientMutation::Snapshot { transient }).collect(),
                window_transient: Vec::new(),
            },
        })
    }
}

/// 📂️ Keeps the revision-pinned asset selection across funded picker turns.
#[derive(Default)]
pub struct ShootingBrepPickerWork {
    next_asset: usize,
    target: Option<semio_plugin::original_media::RawMediaTarget>,
}

impl semio_plugin::retained_command::ArtifactCommandWork<EditorApp<ShootingPlayApp>> for ShootingBrepPickerWork {
    fn tool_id(&self) -> &'static str { "openBrepPicker" }

    fn extent(&self, command: &ShootingCommand, _: &ShootingSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<ShootingPlayApp>>>) -> Option<usize> {
        matches!(command, ShootingCommand::OpenBrepPicker(_)).then_some(1)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn reports_progress(&self) -> bool { false }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<ShootingPlayApp>>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<ShootingPlayApp>>, semio_plugin::__job::OriginalTurnFailure> {
        use semio_plugin::original_media::{OriginalMediaLoan, issue::issue_file_picker};
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        let ShootingCommand::OpenBrepPicker(command) = input.command else { return Err(Fault::from("shooting-brep-picker-route-mismatch").into()); };
        if self.target.is_none() {
            match command.asset_id.as_deref() {
                None => self.target = Some([1, 0, 0, 0, 0, 0, 0, 0]),
                Some(asset_id) => {
                    while let Some(asset) = input.snapshot.assets.get(self.next_asset) {
                        if cx.should_yield() || cx.is_cancelled() || !cx.charge_work_unit() {
                            return Ok(ArtifactCommandWorkStep::Pending { stage: "brep-picker-target", preview: b"" });
                        }
                        let index = self.next_asset;
                        self.next_asset += 1;
                        if asset.id == asset_id {
                            let index = u64::try_from(index).map_err(|_| Fault::from("shooting-brep-picker-target-extent"))?;
                            self.target = Some([2, index, 0, 0, 0, 0, 0, 0]);
                            break;
                        }
                    }
                }
            }
        }
        let target = self.target.ok_or_else(|| Fault::from("shooting-brep-picker-target-missing"))?;
        let operation = input.operation;
        let loan = OriginalMediaLoan { operation_id: operation.operation_id, generation: operation.generation, instance_id: operation.app_instance_id, document_id: &operation.parent_document_id, base_revision: &operation.canonical_base_revision };
        let Some(effect) = issue_file_picker(loan, target, semio_plugin::RequestId(110), SHOOTING_BREP_PICKER_EXTENSION, SHOOTING_BREP_PICKER_FILE_BYTES as usize, cx)? else {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "brep-picker-admission", preview: b"" });
        };
        Ok(ArtifactCommandWorkStep::Complete(Emit::effect(effect)))
    }
}

macro_rules! shooting_job_factory {
    ($factory:ident, $tools:ident, $contract:ident, $maximum:ident) => {
        pub struct $factory {
            keys: Vec<ToolFactoryKey>,
        }

        impl $factory {
            pub fn new(controller_id: &str) -> Self {
                Self { keys: $tools.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
            }
        }

        impl semio_framework::ToolJobFactory for $factory {
            type Payload = ArtifactRetainedCommandPayload<EditorApp<ShootingPlayApp>>;
            type Job = ArtifactRetainedCommandJob<EditorApp<ShootingPlayApp>>;

            fn keys(&self) -> &[ToolFactoryKey] {
                &self.keys
            }

            fn payload_schema_id(&self) -> &str {
                SHOOTING_RETAINED_PAYLOAD_SCHEMA
            }

            fn classification(&self) -> InteractiveJobClassification {
                InteractiveJobClassification::Migrated
            }

            fn execution_contract(&self) -> ToolExecutionContract {
                $contract()
            }

            semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: $maximum, checkpoint_resume: false);
        }
    };
}
shooting_job_factory!(ShootingCommandJobFactory, SHOOTING_BOUNDED_TOOL_IDS, shooting_bounded_contract, SHOOTING_BOUNDED_RAW_BYTES);
shooting_job_factory!(ShootingFileImportJobFactory, SHOOTING_FILE_IMPORT_TOOL_IDS, shooting_file_import_contract, SHOOTING_FILE_IMPORT_RAW_BYTES);
shooting_job_factory!(ShootingBrepPickerJobFactory, SHOOTING_BREP_PICKER_TOOL_IDS, shooting_brep_picker_contract, SHOOTING_BREP_PICKER_RAW_BYTES);

impl semio_plugin::ArtifactOwnedToolJobFactory for ShootingBrepPickerJobFactory {
    type Owner = EditorApp<ShootingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = SHOOTING_BREP_PICKER_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SHOOTING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "openBrepPicker", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}


impl semio_plugin::ArtifactOwnedToolJobFactory for ShootingFileImportJobFactory {
    type Owner = EditorApp<ShootingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = SHOOTING_FILE_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SHOOTING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "importSnapshotJson", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importAsset", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "replaceAsset", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ];
}

impl semio_plugin::ArtifactOwnedToolJobFactory for ShootingCommandJobFactory {
    type Owner = EditorApp<ShootingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = SHOOTING_BOUNDED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SHOOTING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "setActiveShot", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "setActiveAsset", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setShotCamera", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "saveCamera", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setSunAzimuth", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setSunElevation", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setSunIntensity", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setAmbientIntensity", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setMaterialRoughness", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setShadowEnabled", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setShadowSoftness", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setShadowOpacity", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "toggleSun", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setActiveShotLabel", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setActiveShotFormat", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setActiveShotShape", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchShots", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchAssets", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addShot", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "addAsset", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "resetSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "scaleSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Transient] },
        ArtifactToolPublicationContract { tool_id: "loadSavedCamera", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "setCenterModel", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "setShotSelection", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "worldPointerMove", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "saveDownload", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importAssetRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "exportActiveShot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "exportAllShots", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "registerSourceLayers", lanes: &[ArtifactToolPublicationLane::Transient] },
        ArtifactToolPublicationContract { tool_id: "setStandardView", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "setShotView", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "useCurrentView", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "viewThroughShot", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "replaceAssetRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "deleteAsset", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "duplicateShots", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "deleteShots", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "moveShots", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "toggleShotSelection", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "applyShotStyle", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "copyShotStyle", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setShotSection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "clearShotSection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "exportActiveShotPdf", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "exportAllShotsPdf", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "exportActiveShotDxf", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "exportAllShotsDxf", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "copyActiveShot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "removeSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "duplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence] },
        ArtifactToolPublicationContract { tool_id: "dropShots", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ];
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️ShootingPlayApp
