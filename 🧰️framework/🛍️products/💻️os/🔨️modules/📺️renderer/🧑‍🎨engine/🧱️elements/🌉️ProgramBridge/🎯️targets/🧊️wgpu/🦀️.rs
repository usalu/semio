//! 🔌️ framework/products/os/modules/renderer/engine/elements/🌉️ProgramBridge/component.rs — wgpu
//! plugin-bridge implementation for the ProgramBridge element, extracted from lib.rs's inline
//! `pub mod program_bridge { ... }` body (ticket 26/08/05/UI-ELEMENT-CO-LOCATION-RESTRUCTURE). Wired
//! via `#[path = "../../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs"] pub mod program_bridge;` in
//! lib.rs in place of the former inline block; the module name `program_bridge` is unchanged, so
//! every existing `crate::program_bridge::...` call site elsewhere in the crate keeps resolving with
//! zero other changes.
//! 🔌️ Plugin bridge for wasm C-ABI modules (browser JS loader + wasmtime host).

#[cfg(not(target_arch = "wasm32"))]
#[path = "native-range-response.rs"]
pub mod native_range_response;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🔐️native-query-replies.rs"]
pub mod native_query_replies;

use semio_framework::kernel::Effect;
use semio_framework::{PluginManifest, ViewModel};
use std::collections::HashMap;
use ui_contract::UiDocumentLease;
#[cfg(not(target_arch = "wasm32"))]
use ui_contract::{SurfaceId, UI_DOCUMENT_LEASE_SLOTS, UI_DOCUMENT_NODES, UI_DOCUMENT_PATCH_OPS};
use semio_ui_declaration::layout::{WindowEngagement, WindowMeasure};

#[cfg(target_arch = "wasm32")]
use js_sys::{Array, Function, Reflect};
#[cfg(target_arch = "wasm32")]
use semio_framework_async::browser::JsFuture;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_kernel_pool::KernelClient;
#[cfg(not(target_arch = "wasm32"))]
pub type NativeQueryPublication = semio_renderer_wgpu_kernel_pool::PublicationLease<semio_renderer_wgpu_kernel_pool::BackgroundPublication, Result<semio_renderer_wgpu_kernel_protocol::ExchangeOutcome, semio_renderer_wgpu_contracts::ProgramFault>>;
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_kernel_pool::{
    BackgroundCheckout as NativeBackgroundCheckout, NativeRangeHostSourceWitness, NativeRangeLease, prepare_native_range,
};
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_current_byte_receipt::CurrentByteIdentity as NativeCurrentByteIdentity;
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_kernel_pool::{FundedWindowScope as NativeFundedWindowScope, WindowRegistry as NativeWindowRegistry, WindowWitness as NativeWindowWitness};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_kernel_protocol::{ExchangeOutcome, MountedProductReplayAdmission};

pub use semio_renderer_wgpu_contracts::ProgramFault;

#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_program_exchange::{native_handle_doors, native_save, wasm_program_exchange};
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_program_exchange::native_transaction::{TransactionPhase, TransactionTurn};
#[cfg(not(target_arch = "wasm32"))]
pub use native_save::{NativeDownloadSink, PreparedNativeDownload, NativeMediaDeclaration, NativeSaveOutcome};
#[cfg(not(target_arch = "wasm32"))]
pub use native_handle_doors::{
    collect_media_export,
    ProgramDocumentPack, ProgramMediaExportChunk, ProgramMediaExportStatus, ProgramMediaOut, ProgramMediaPlaybackResource, ProgramMergeOutcome,
    ProgramTransactionCommitted, ProgramTransactionPrepared, ProgramTransactionRequest,
};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_media_transfer::{
    natural_source as native_natural_source, original_media as native_original_media,
};
#[cfg(not(target_arch = "wasm32"))]
pub use native_original_media::NativeOriginalMediaRequest;

#[path = "🔁️landed/🦀️.rs"]
mod landed;
pub use landed::{LandedReceipt, LandedReceiptBatch};

#[path = "🌉️program-bridge-entry/🦀️.rs"]
mod program_bridge_entry;
#[cfg(target_arch = "wasm32")]
pub use program_bridge_entry::{BrowserNaturalControl, BrowserNaturalRange, BrowserNaturalFrontier, BrowserPreparedNaturalSave};
#[cfg(not(target_arch = "wasm32"))]
pub use program_bridge_entry::{
    inspect_native_staged_body, native_command_needs_custody, NativeOperationWitness,
    NativePickerOwner, NativeRangeBodyChallenge, NativeRangeMembershipReceipt, NativeStagedBody,
    NativeStagedCommitCapture, NativeStagedCommitCursor, NativeStagedEmissionProof, NativeStagedCommitDirectory, NativeStagedCommitDirectorySeek, NativeStagedCommitDuplicates, NativeStagedCommitMapMetadata, NativeStagedCommitMapOrder, NativeStagedCommitLocation, NativeStagedCommitPath, NativeStagedInvocationField, NativeStagedInvocationSource, NativeStagedProjectedValue, NativeStagedVerified, NativeStagedCommitOrder, NativeStagedCommitPart, NativeStagedCommitSpan, NativeStagedCommitSpans, NativeStagedCommitStep, NativeStagedCommitTape, NativeStagedFragmentHandoff, NativeStagedOwnedFragment, NativeStagedFrontier,
    NativeStagedFrontierReceipt, NativeStagedPublicationReceipt, NativeStagedSeedText, NativeStagedSurface, NativeStagedSurfaceOwner, NativeStagedTarget, NativeStagedTokenOwner,
};
pub use program_bridge_entry::{
    tool_measures_from_section, window_engagements_from_section, window_measures_from_section,
    ProgramBridgeEntry,
};
#[path = "🔌️gateway-exchange/🦀️.rs"]
mod gateway_exchange;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📖️reads.rs"]
mod gateway_reads;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🎫️transaction.rs"]
pub mod gateway_transaction;
pub use semio_renderer_wgpu_program_exchange::transaction_registry;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️transaction-owner.rs"]
pub mod transaction_owner;
pub use semio_renderer_wgpu_program_exchange::projection_pages;
pub use semio_renderer_wgpu_program_exchange::ProgramEphemeralSnapshot;
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_program_exchange::{NativeStagedSeed, NativeStagedSeedRequestOwner, NativeStagedSeedWire};
#[cfg(any(test,feature="testkit"))]
pub use program_bridge_entry::ProgramFixtureDocument;

#[path = "📡️js-calls-and-operation-publications/🦀️.rs"]
mod js_calls_and_operation_publications;
#[cfg(target_arch="wasm32")]
use js_calls_and_operation_publications::{
    browser_component_codec, browser_ephemeral, call_js, call_js_bytes, context_menu_js,
    create_app_js, describe_js_rejection, destroy_app_js, dispatch_invoke_extension_js,
    document_backbone_js, handle_action_js, handle_command_js, json_window_around,
    push_scoped_contributions_js, receive_document_backbone_js, take_operation_publications_js,
    BrowserRetainedDocument, BROWSER_DOCUMENT_ASSEMBLY_OPPORTUNITIES,
};
pub use js_calls_and_operation_publications::OperationPublication;
pub use js_calls_and_operation_publications::operation_publications_from_json;

#[path = "🧩️extension-splice/🦀️.rs"]
mod extension_splice;
pub use extension_splice::{extension_hosts, shift_record_ids, splice_extension_documents, splice_extension_records, EXTENSION_SPLICE_DEPTH};
#[cfg(any(target_arch = "wasm32", test))]
pub use extension_splice::{register_extension_program, register_extension_program_extending, set_extension_program_enabled, unregister_extension_program};
#[cfg(not(target_arch = "wasm32"))]
pub use extension_splice::{poll_native_extension_retirements, native_extension_expected_registration, native_extension_registration_is_current, set_native_extension_program_enabled, retire_native_extension_registration, NativeExtensionRegistration};

#[path = "🔀️extension-invoke/🦀️.rs"]
mod extension_invoke;
pub use extension_invoke::{extension_fault, route_extension_invoke, settle_extension_answer, ExtensionAnswer, ExtensionRoute, ExtensionTarget, EXTENSION_ANSWER_CEILING_BYTES, EXTENSION_REQUEST_CEILING_BYTES};

#[cfg(not(target_arch = "wasm32"))]
#[path = "🧰️native-extension-store/🦀️.rs"]
mod native_extension_store;
#[cfg(not(target_arch = "wasm32"))]
pub use native_extension_store::{
    install_native_extension, native_extension_install_package, native_extension_install_root, native_extension_records, native_extension_store_answer, pin_current_native_extensions, try_pin_current_native_extensions, describe_native_extension, prepare_native_extension,
    NativeExtensionDescription, NativeExtensionPublication, NativeExtensionRecord, PreparedNativeExtension,
};

#[cfg(not(target_arch="wasm32"))]
#[path = "📦️native-roster-staging/🦀️.rs"]
mod native_roster_staging;
#[cfg(not(target_arch="wasm32"))]
pub use native_roster_staging::{stage_roster_native_program, NativeRosterStagingStep};

#[path = "🧰️document-render-plugin-install-and-native-loading/🦀️.rs"]
mod document_render_plugin_install_and_native_loading;
#[cfg(target_arch="wasm32")]
use document_render_plugin_install_and_native_loading::{
    get_fn, invocation_pack_base64, render_browser_document, render_with_document_js, view_state_pack_base64,
};
pub use document_render_plugin_install_and_native_loading::{
    filter_plugins, resolve_artifact_kind_activation_owner, retained_publication_refusal,
};
#[cfg(target_arch="wasm32")]
pub use document_render_plugin_install_and_native_loading::{
    PreparedJsPluginReload, BrowserHubPlugin, BrowserHubSnapshot, can_discover_js_hub_plugins, discover_js_hub_plugins, js_plugin_reload_progress, wake_js_plugin_reload, can_reload_js_plugin_group, cancel_js_plugin_install, cancel_js_plugin_reload, install_js_plugin, settle_js_plugin_install, prepare_js_plugin_group, prepare_js_plugin_reload, prepare_js_scoped_plugin_reload, retire_js_plugin, retire_js_plugin_group,
    js_extension_install_door_available, js_plugin_install_door_available, parse_plugin_entries,
    on_demand_status_notice, resolve_on_demand_owners, retire_js_extension, sync_js_extension_records, js_plugin_suppressed, read_js_extension_store_roster, read_js_extension_store_groups, browser_extension_store_configured, js_active_store_owners,
};
#[cfg(not(target_arch="wasm32"))]
pub use document_render_plugin_install_and_native_loading::{
    load_leased_native_program, load_resolved_program, load_wasm_plugins,
};

//#region 🏠️🧳️PluginHostConfig
// 🐛️ `generated_plugin_hosts` is declared at the crate root (below, outside this inline `program_bridge`
// module) and re-exported here — a `#[path]` file-module declared *inside* an inline `mod` block resolves
// relative to a virtual `<enclosing-file-dir>/program_bridge/` directory that has no real counterpart on
// disk, and POSIX path resolution requires every component a `../../../🌉️ProgramBridge/🎯️targets` traverses through (even one that's
// lexically cancelled out) to actually exist; no number of `../../../🌉️ProgramBridge/🎯️targets`s fixes that. Declaring it at the crate
// root instead (where `program_bridge/`'s directory is real) and re-exporting preserves the
// `crate::program_bridge::{PluginHostConfig, ...}` path every call site already depends on.
pub use crate::plugin_catalog::{is_space_mode, resolve_playground_app_id, resolve_plugin_host_config, resolve_registry_plugin_id, PluginHostConfig, plugin_artifact_kind_activations, plugin_catalog_v1};

//#endregion 🏠️🧳️PluginHostConfig
