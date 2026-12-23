//! 🪟️ Editor and viewer surfaces: `ArtifactEditor`, `ArtifactViewer`, their app wrappers, builders, declarations and the artifact codec table.
#![feature(associated_type_defaults)]
#![allow(async_fn_in_trait)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[doc(hidden)]
#[path = "../📥️natural-file/🦀️.rs"]
pub mod natural_file_import;
#[doc(hidden)]
#[path = "../📋️clipboard/🦀️.rs"]
pub mod clipboard_work;
use semio_plugin_mounted_owner::MountedOwnerPhaseV1;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_mounted_owner::MountedOwnerTurnV1;
use semio_plugin_transient_publication::transient_publication::bounded_transient_store_disposer;
use semio_plugin_window_config::WindowConfigOwnerRegistry;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_window_config::WindowConfigPack;
use semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry;
use semio_framework_value::DslValue;
use protocol::{OpBinary, OpText};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_framework::kernel::FixedCommandPage;
use semio_framework::kernel::UiDirtyScope;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_framework::manifest::{ActionInvocation as ManifestActionInvocation, CommandInvocation as ManifestCommandInvocation};
/// 🪪️ Declarative app manifest shared by plugin builders and surface registrations.
use semio_framework::AppDefinition;
use semio_framework::{kernel::{ActorId, ClipboardError, ClipboardFragment, Effect, PastePlacement}, InteractionOwner, PanelSlot, ActionArgDef, ActionDefinition, ActionKind, ActionRef, AppIo, CapabilityAudience, CommandDefinition, CommandGrammar, ConfigSpec, DialogDefinition, Fault, FaultCode, FaultFrom, FaultOrigin, IconName, InteractionDefinition, InteractionRef, InteractionVerb, MediaForm, MediaPortSpec, ModeDefinition, PanelGroup, PanelTabDefinition, ToolDefinition, ToolRef, UtilityDefinition, UtilityRef, ViewModel, WindowKindDefinition};
use semio_framework::onboarding::{IntroductionDefinition, TutorialDefinition};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_framework::{kernel::{AppEvent, HistoryPatch, InvocationResult}};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_framework_2d_compute::EngineHandles;
/// 🧬️ The UI vocabulary of every plugin surface: the contract types and the `ui` builder functions.
use semio_ui_contract::*;
use semio_ui_runtime::ComponentTree;
use std::collections::HashMap;
use std::future::Future;
#[allow(unused_imports)]
use std::pin::Pin;
use pack::snapshot::ArtifactPack;
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactEnvelope, ArtifactStore, ConfigStore, MemberFactory, Mutation, MutationDiff, NoMembers, ReferenceSpaceMember};
use semio_ui_locale::LocalizedLabel;
use semio_ui_layout::layout::ContextMenuItemSpec;
use semio_ui_layout::layout::ContextMenuRequest;
use semio_ui_layout::layout::NamedLayout;
use semio_ui_layout::layout::WindowEngagement;
use semio_ui_layout::layout::WindowLayout;
use semio_ui_layout::layout::WindowMeasure;
/// 🗂️ The artifact kind definition shared by the app builder and the artifact catalog.
use semio_framework::ArtifactKindSpec;
/// 🎞️ The media values of the import and export ports.
use semio_framework::{Media, MediaError, MediaFingerprint, MediaPayload};
/// 💚️ The media classes and types of the port specifications.
use semio_framework::{MediaClass, MediaType};
/// 🏅️ The standard and subset vocabulary shared by plugins and the OS product.
use semio_framework_artifact_reference::{ArtifactDialect, Dialect};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_framework_artifact_reference::SubsetId;
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};
use semio_framework::{surface_app_id, AppRole};
#[cfg(test)]
use semio_plugin_decl_views::NoConfig;
#[cfg(test)]
use semio_plugin_decl_views::NoConfigMutation;
#[cfg(test)]
use semio_plugin_decl_views::NoPresence;
#[cfg(test)]
use semio_plugin_decl_views::NoPresenceMutation;
#[cfg(test)]
use semio_plugin_window_transient::built_text_to_component_tree;
#[cfg(test)]
use semio_plugin_decl_app::MediaConsumption;
#[cfg(test)]
use semio_plugin_decl_app::MediaArtifactError;
#[cfg(test)]
use semio_plugin_decl_media::ArtifactMediaExportResult;
#[cfg(test)]
use semio_plugin_decl_media::ArtifactMediaExportPoll;
#[cfg(test)]
use semio_plugin_decl_media::ArtifactMediaExportHandle;
#[cfg(test)]
use semio_plugin_decl_app::EphemeralSnapshot;
#[cfg(test)]
use semio_plugin_decl_app::TransactionPrepareOutcome;
#[cfg(test)]
use semio_plugin_decl_emission::ActionMeta;
#[cfg(test)]
use semio_plugin_decl_app::tool_contract::ArtifactToolPublicContract;
#[cfg(test)]
use semio_plugin_decl_app::tool_contract::ToolOwnerWitness;
use semio_plugin_app_builder::AppBuilder;
use semio_plugin_app_builder::ExampleSource;
use semio_plugin_app_builder::PanelTabSpec;
use semio_plugin_window_kits::AppActionRegistry;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_app::NATURAL_FILE_PORT;
use semio_plugin_decl_app::NaturalFileCodec;
use semio_plugin_decl_app::NaturalFileDecodeOwner;
use semio_plugin_decl_app::{document_load_emit,document_reference_load_emit};
use semio_plugin_decl_app::natural_file_input_bytes;
use semio_plugin_decl_emission::Emit;
use semio_plugin_decl_emission::surface_contract::ViewEmit;
use semio_plugin_decl_app::app_emission::EphemeralEmit;
use semio_plugin_decl_emission::HostEvent;
use semio_plugin_decl_views::AppRenderOperationContext;
use semio_plugin_decl_views::{ArtifactView,ArtifactPendingView,MountedSnapshotReadPreparation};
use semio_plugin_decl_views::ConfigView;
use semio_plugin_decl_views::DraftView;
use semio_plugin_decl_views::InteractionView;
use semio_plugin_decl_views::NoDraft;
use semio_plugin_decl_views::NoDraftMutation;
use semio_plugin_decl_views::PresenceView;
use semio_plugin_decl_views::PresencePeersView;
use semio_plugin_window_transient::window_transient::TransientView;
use semio_plugin_abi::ArtifactBuilder;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_decl_app::media_contract::ArtifactMediaExportJobRequest;
use semio_plugin_decl_app::tool_contract::ArtifactReservedToolJob;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactDisposal;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactInitializationAdmission;
use semio_plugin_store_lifecycle::store_lifecycle::{DocumentStoreLivePublication, DocumentStorePublicationToken};
use semio_plugin_decl_emission::ArtifactMutationOutcome;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_config_store_disposer;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_disposer;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_initialization_job;
use semio_plugin_decl_app::tool_contract::ArtifactBoundedFirstStepProof;
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwner;
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle;
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobRequest;
use semio_plugin_decl_app::tool_contract::ArtifactReservedToolInput;
use semio_plugin_decl_app::tool_contract::ArtifactReservedToolJobRequest;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue;
use semio_plugin_decl_app::tool_contract::ArtifactToolFactoryRegistry;
use semio_plugin_decl_tool_contract::EmptyArtifactInstanceOperationOwner;
use crate::natural_file_import::NaturalFileImportJob;
use semio_plugin_decl_views::tool_run_contract::ToolRunJob;
use semio_plugin_decl_app::tool_run_contract::ToolRunJobRequest;
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use semio_plugin_window_kits::merge_ui_values;
use semio_plugin_interaction::UiAssemblyResult;

#[path = "✏️artifact-editor-trait/🦀️.rs"]
mod artifact_editor_trait;
pub use artifact_editor_trait::*;

#[path = "🧬️artifact-codec-table-and-replay/🦀️.rs"]
mod artifact_codec_table_and_replay;
pub use artifact_codec_table_and_replay::*;

pub use semio_plugin_decl_child_row::*;

#[path = "👁️artifact-viewer-trait/🦀️.rs"]
mod artifact_viewer_trait;
pub use artifact_viewer_trait::*;

#[path = "🖊️editor-app/🦀️.rs"]
mod editor_app;
pub use editor_app::*;

#[path = "📖️viewer-app/🦀️.rs"]
mod viewer_app;
pub use viewer_app::*;

#[path = "🏗️surface-builders/🦀️.rs"]
mod surface_builders;
pub use surface_builders::*;

#[path="🌱️original/🦀️.rs"]
pub mod original_admission;
pub use original_admission::{OriginalArtifactEditorBirth,OriginalArtifactViewerBirth};
