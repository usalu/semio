//! 🧩️ The app contract: `ArtifactApp`, media artifacts, `PluginApp` and the action registry.
#![feature(associated_type_defaults)]
#![allow(async_fn_in_trait)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path="🌱️original/🦀️.rs"]
pub mod original_admission;
pub use original_admission::OriginalArtifactAppBirth;
/// 🌱️ A genuine reference producer is optional; retained native construction uses its original source owner. A producer that cannot birth its snapshot returns the typed fault instead of panicking.
/// 🎫️ Exact parent identity captured for an opted-in retained child publication.
pub type ChildPublicationParentAuthority = (u32, u64, u32, [u8; 32], u64);
#[path = "🧾️child-receipt/🦀️.rs"]
pub mod mounted_child_receipt;
pub use mounted_child_receipt::MountedChildPublishedReceipt;

/// 🛤️ Which commands must capture a parent before retaining their work.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiveParentRequirement {
    None,
    Required,
    WhenActive(&'static str),
}

/// 🏛️ Authority fixed at command admission.
#[derive(Clone, Copy)]
pub enum ChildPublicationFence {
    Live(ChildPublicationParentAuthority),
    NoMatchingParent { tool_id: &'static str, next_run: u64 },
}

impl ChildPublicationFence {
    /// 🎫️ Binds the active parent and gesture admission at capture.
    pub fn live(parent: semio_framework_tool_run::ToolRunIdentity, epoch: u64) -> Self {
        Self::Live((parent.id.app_instance_id, parent.id.run, parent.generation, parent.base_revision, epoch))
    }

    /// 🔒️ Verifies the captured route and checks gestures only for a live parent.
    pub fn allows_artifact(
        self,
        active: Option<(&str, semio_framework_tool_run::ToolRunIdentity)>,
        live_next_run: u64,
        gesture_current: impl FnOnce(u64) -> bool,
    ) -> bool {
        match self {
            Self::Live((instance, run, generation, revision, epoch)) => active.is_some_and(|(_, parent)| {
                (parent.id.app_instance_id, parent.id.run, parent.generation, parent.base_revision)
                    == (instance, run, generation, revision)
            }) && gesture_current(epoch),
            Self::NoMatchingParent { tool_id, next_run } => next_run == live_next_run
                && active.is_none_or(|(active_tool, _)| active_tool != tool_id),
        }
    }
}

pub type ReferenceArtifactAppBirth<P> = fn()->Result<P,semio_framework::Fault>;

/// 🛑️ Names one refused reference birth as a typed app fault carrying the failed birth step and its cause.
pub fn reference_birth_fault(step:&str,cause:impl core::fmt::Display)->semio_framework::Fault{
    semio_framework::Fault::new(semio_framework::FaultOrigin::App,semio_framework::FaultCode::new("app.reference-birth.refused"),format!("reference birth refused ({step}): {cause}"))
}

#[doc(hidden)]
#[path = "../👷️job/🦀️.rs"]
pub mod tool_contract;
#[doc(hidden)]
#[path = "🛬️lifted/♻️retirement/🦀️.rs"]
pub mod completion_retirement;
#[allow(unused_imports)]
pub use completion_retirement::*;
#[doc(hidden)]
pub use semio_plugin_decl_tool_records::completion_fault;
#[allow(unused_imports)]
pub use completion_fault::*;
#[doc(hidden)]
#[path = "🛬️lifted/🚫️refusal/🦀️.rs"]
pub mod completion_refusal_retirement;
#[allow(unused_imports)]
pub use completion_refusal_retirement::*;
#[doc(hidden)]
#[path = "🛬️lifted/🧬️context/🦀️.rs"]
pub mod owned_context;
#[allow(unused_imports)]
pub use owned_context::*;
pub use semio_plugin_decl_media::media_operation_refusal;
#[allow(unused_imports)]
pub use media_operation_refusal::{invalid,key_media_error,media_type,project_media_error};
pub use semio_plugin_decl_media::media_intrinsic;
#[allow(unused_imports)]
pub use media_intrinsic::media_projection_error;
#[doc(hidden)]
#[path = "🛬️lifted/⏳️operation-progress/🦀️.rs"]
pub mod operation_progress;
#[allow(unused_imports)]
pub use operation_progress::*;
#[doc(hidden)]
#[path = "🛬️lifted/📨️emission/🦀️.rs"]
pub mod app_emission;
#[doc(hidden)]
#[path = "🛬️lifted/⏯️tool-run/🦀️.rs"]
pub mod tool_run_contract;
#[doc(hidden)]
#[path = "🛬️lifted/🎬️media-export/🦀️.rs"]
pub mod media_contract;
use semio_framework::history_edit::HISTORY_EDIT_ACTION_IDS;
use semio_plugin_window_kits::AppActionRegistry;
use semio_plugin_mounted_owner::MountedOwnerPhaseV1;
use semio_plugin_transient_publication::transient_publication::bounded_transient_store_disposer;
use semio_plugin_window_config::WindowConfigOwnerRegistry;
use semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry;
use semio_framework_value::DslValue;
use semio_framework::kernel::UiDirtyScope;
/// 🪪️ Declarative app manifest shared by plugin builders and surface registrations.
use semio_framework::AppDefinition;
use semio_framework::{kernel::{ActorId, ClipboardError, ClipboardFragment, Effect, PastePlacement}, ActionArgDef, ActionDefinition, ActionKind, AppIo, ArgPresentation, CapabilityAudience, ConfigSpec, Fault, FaultCode, FaultOrigin, InteractionVerb, MediaForm, MediaPortSpec, ViewModel, REVERT_TO_COMMAND_ACTION_ID,};
use semio_framework_2d_compute::EngineHandles;
/// 🧬️ SEMANTIC-UI-CONTRACT-AND-RENDERER-FAMILY (`sdk-flip`, 26/08/20): the choke point. Every
/// UI-bearing plugin in the fleet imports its UI vocabulary through THIS block, so flipping it
/// here redirects all 33 at once — `ui_wgpu` leaves the guest dependency graph entirely
/// (registrar-request: drop it from this crate's `Cargo.toml`, add `semio-ui-contract`
/// and `semio-ui-runtime` in its place). `Ui*Node`/`UiPresence`/`UiControlNode`/
/// `ActionDescriptor` have no drop-in replacement of the same name — see
/// `📓️recipe-plugin.md` in this ticket's folder for the variant-by-variant mechanical
/// translation (`UiNode::Text{..}` → `ui::text(..)`, `ActionDescriptor` → `ActionBinding`, …).
/// `ui::*` is the contract crate's own builder DSL (`ui::stack()`, `ui::button()`, …); the bare
/// glob brings every contract type (`Component`, `UiPatch`, `Label`, `ActionId`, …) into scope
/// too, since this module already used every one of the old wgpu-target types unqualified.
use semio_ui_contract::*;
use semio_ui_runtime::ComponentTree;
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::HashMap;
use pack::snapshot::ArtifactPack;
use store::{os_store::store_schema::ArtifactEnvelope, ArtifactStore, ConfigStore};
use semio_ui_locale::LocalizedLabel;
use semio_ui_layout::layout::ContextMenuItemSpec;
use semio_ui_layout::layout::ContextMenuRequest;
use semio_ui_layout::layout::WindowEngagement;
use semio_ui_layout::layout::WindowMeasure;
/// 🎞️ `MediaWireFormat` backs `MediaArtifactDescriptor::wire` (see `🔖️DocumentContract`
/// below) — the plugin ABI's `consume-media`/`produce-media` payload framing, separate from
/// `MediaPayload` above (which pairs with `Media`'s per-port `MediaType` projection).
/// The legacy format enum was retired in ticket 26/08/11/
/// SEMIO-ARTIFACT-UNIFIED-IMPORT-EXPORT-AND-MEDIA-FORMAT-RETIREMENT W6 — `MediaWireFormat::
/// Binary` now carries a plain format kind id string.
use semio_framework::MediaWireFormat;
/// 🌀️ The `Media`/`MediaPayload`/`MediaFingerprint`/`MediaError` value vocabulary backing
/// `ArtifactApp::{media_ports, export_media, import_media, media_fingerprint}` — re-exported so
/// implementers never need a direct `semio-framework-core` dependency just to satisfy this trait.
use semio_framework::{Media, MediaError, MediaFingerprint, MediaPayload};
/// 💚️ `MediaClass`/`MediaType` also live in `semio-framework-core` — re-exported so callers can build
/// `ArtifactKindSpec.media_type` and `AppBuilder::media_input(...)`/`media_output(...)` port specs
/// without a direct `semio-framework-core` dependency.
use semio_framework::{MediaClass, MediaType};
/// 🏅️🪆️🎯️ Standards/subsets dialect vocabulary (ticket 26/08/10/STDIO-ARTIFACTS-AND-IO phase
/// 2). Defined in `semio_framework` so plugins and the OS product
/// share one definition without an inverted dependency; re-exported here verbatim.
use semio_framework_artifact_reference::Dialect;
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};
use semio_framework::AppRole;
use semio_plugin_decl_emission::Emit;
use crate::app_emission::EphemeralEmit;
use semio_plugin_decl_emission::HostEvent;
use semio_plugin_decl_views::AppRenderOperationContext;
use semio_plugin_decl_views::{ArtifactView,ArtifactPendingView,MountedSnapshotReadPreparation};
use semio_plugin_decl_views::ConfigView;
use semio_plugin_decl_views::DraftView;
use semio_plugin_decl_views::InteractionView;
use semio_plugin_decl_views::PresenceView;
use semio_plugin_decl_views::PresencePeersView;
use semio_plugin_window_transient::window_transient::TransientView;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use crate::media_contract::ArtifactMediaExportJobRequest;
use crate::tool_contract::ArtifactReservedToolJob;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactDisposal;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactInitializationAdmission;
use semio_plugin_store_lifecycle::store_lifecycle::{DocumentStoreLivePublication, DocumentStorePublicationToken};
use semio_plugin_decl_emission::ArtifactMutationOutcome;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_config_store_disposer;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_disposer;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_initialization_job;
use crate::tool_contract::ArtifactBoundedFirstStepProof;
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwner;
pub use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle;
use crate::tool_contract::ArtifactOwnedToolJobRequest;
use crate::tool_contract::ArtifactReservedToolJobRequest;
use crate::tool_contract::ArtifactToolCompletionValue;
use crate::tool_contract::ArtifactToolFactoryRegistry;
use semio_plugin_decl_tool_contract::EmptyArtifactInstanceOperationOwner;
use semio_plugin_decl_views::tool_run_contract::ToolRunJob;
use crate::tool_run_contract::ToolRunJobRequest;
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;

use semio_plugin_window_kits::merge_ui_values;
use semio_plugin_interaction::UiAssemblyResult;

#[path = "🎛️artifact-app-trait/🦀️.rs"]
mod artifact_app_trait;
pub use artifact_app_trait::*;

pub use semio_plugin_decl_natural_file_media::*;

/// 📦️ A funded, source-bound media producer owned by the original command.
pub trait OriginalMediaArchiveProducer: Send {
    /// 🏗️ Advances against the exact source and donates only a complete archive.
    fn advance(&mut self, target: OriginalMediaArchiveTarget<'_>, media: &Media, archive: &mut Option<protocol::DocumentArchivePack>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    /// 📏️ Quotes the next nested producer close step.
    fn close_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError>;
    /// 🧹️ Retires all producer state before the source may be released; repeated terminal calls succeed.
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    /// 📏️ Accounts for releasing the emptied producer allocation.
    fn release_demand(&self) -> semio_framework_value::RetirementDemand;
}

/// 🪪️ Borrows the exact mounted identity for a funded whole-document archive producer.
#[derive(Clone, Copy)]
pub struct OriginalMediaArchiveTarget<'a> {
    pub document_id: &'a str,
    pub dialect: Dialect,
    pub owner: Option<&'a store::OwnerRef>,
    pub witness: (u64, u64),
}


pub use semio_plugin_decl_viewer_actions::{EphemeralSnapshot, TransactionPrepareOutcome, VIEWER_REJECTED_ACTION_IDS, is_time_travel_action_id, viewer_rejects_action};

//#endregion 🔖️Limits

