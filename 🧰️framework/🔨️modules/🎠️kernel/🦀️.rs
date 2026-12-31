//! 🎠️ Kernel effects, events, turn results, invocation contexts, broker hooks and the return content wire.

use semio_framework_actor::byte_page::ACTOR_BYTE_PAGE_BYTES;
use semio_ui_contract::PresenceUpdate;
use semio_framework_value::DslValue;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use serde::Deserialize;
use serde::Serialize;
use std::error::Error;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use semio_ui_declaration::ui::UiNode;
use semio_framework_kernel_history::HistoryPatch;
use semio_framework_kernel_identity::{ActionInvocation, ActivationEvent, AppEvent, AppInstanceId, ArtifactHandle, BrokerCapabilityGrant, CapabilityChange, CapabilityGrant, CapabilityId, CapabilityRequest, CommandInvocation, FailureAction, KernelMutation, PluginInstanceId, QuotaBreach, QuotaSchema, RequestId, RequestOutcome, TurnStatus, UndoGroup, Usage, WindowHandle, WindowKindId};
use semio_framework_kernel_media_jobs::{IconRenderExportItem, SpawnedJobCompletion, VideoRenderProgram};
use semio_framework_kernel_ui::{UiDirtyScope, UiTurnPatches};
use semio_framework_manifest_media::MediaType;
use semio_framework_manifest_view_model::ViewModel;

pub use semio_framework_actor::{OriginalActorSuccession,OriginalActorTurnWork,RetainedTurnInput,RetainedTurnReceipt,OriginalJobSource,OriginalJobSourceCursor,OriginalJobTurnLoan,OriginalJobBudget,OriginalJobCallFailure,OriginalJobStartReply,OriginalJobStepReply,OriginalJobCancelReply,OriginalJobOutputState,OriginalJobOutcome,OriginalJobOutputChunk,OriginalJobOutputReply,OriginalJobOutputAckReply};

pub use semio_framework_diagnostic::Diagnostic;

pub use semio_framework_diagnostic::Fault;

pub use semio_framework_diagnostic::FaultCause;

pub use semio_framework_diagnostic::FaultCode;

pub use semio_framework_diagnostic::FaultFrom;

pub use semio_framework_diagnostic::FaultOrigin;

pub use semio_framework_diagnostic::FaultScope;

#[path = "🔀️extension-routing/🦀️.rs"]
pub mod extension_routing;

pub use semio_framework_diagnostic::Severity;

//#region 🔖️Invocation
/// ⚓️ How a paste anchors the copied fragment relative to the paste point — the seven placement
/// modes semio_compose_rs's `copyDesign`/`pasteDesign` supported, now an OS-owned concept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PasteAnchor {
    #[default]
    Original,
    Middle,
    Centroid,
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

/// 📌️ Where/how a paste places its fragment: `anchor` picks the reference point, `position` (when
/// given) overrides where that reference point lands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastePlacement {
    #[serde(default)]
    pub anchor: PasteAnchor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f64; 3]>,
}

#[path="📋️clipboard/🦀️.rs"]
mod clipboard_envelope;

pub use clipboard_envelope::{CLIPBOARD_TEXT_MAX_BYTES,CLIPBOARD_METADATA_MAX_WIRE_BYTES,CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES,CLIPBOARD_PASTE_MAX_WIRE_BYTES};

/// 📋️ A copied document fragment: `dsl_text` is the human-readable/`text/plain`-fallback encoding
/// (printed via the source app's own `ArtifactDsl` grammar over a fragment-shaped projection),
/// `pack_bytes` is the lossless binary lane for same-app/compatible paste. `media_type` is the
/// cross-app compatibility key (see `media_types_compatible`) an app's `clipboard_accepts()` checks
/// before offering to paste a fragment copied from a different app.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct ClipboardFragment {
    pub schema: String,
    pub media_type: MediaType,
    pub dsl_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pack_bytes: Option<Vec<u8>>,
    pub source_app: String,
    pub label: String,
}

/// 🧯️ Clipboard operation failures — an app's `copy_fragment`/`paste_operations` return these instead
/// of panicking on an empty selection or an incompatible fragment.
#[derive(Debug)]
pub enum ClipboardError {
    EmptySelection,
    IncompatibleMediaType(MediaType),
    ParseFailed(String),
    Refused(Fault),
}

impl std::fmt::Display for ClipboardError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptySelection => formatter.write_str("nothing selected to copy"),
            Self::IncompatibleMediaType(media_type) => write!(formatter, "clipboard fragment media type {media_type:?} not accepted by this app"),
            Self::ParseFailed(message) => write!(formatter, "clipboard fragment failed to parse: {message}"),
            Self::Refused(fault) => formatter.write_str(&fault.message),
        }
    }
}

impl std::error::Error for ClipboardError {}

/// 🗂️ Identifies the artifact document an instance opens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[derive(semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
pub struct PluginDocumentTarget {
    pub document_id: String,
    pub schema: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub space_id: Option<String>,
}

/// 🪪️ Original result identity; decimal strings preserve 64-bit values across JSON hosts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct HostEffectOrigin {
    pub receiver: u32,
    pub operation: String,
    pub generation: String,
    pub sequence: u32,
    pub attempt: u8,
}

/// 🪪️ Distinguishes one original wire from the ordered end of its producer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum BackboneEffectDisposition { Message, Drained }

/// 🪪️ Admitted operation attached to one exact outgoing backbone message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct BackboneEffectOrigin {
    #[serde(with = "backbone_origin_decimal")]
    #[value(with = "backbone_origin_decimal", native_receive_with = "backbone_origin_decimal::Receiver")]
    pub operation: u64,
    #[serde(with = "backbone_origin_decimal")]
    #[value(with = "backbone_origin_decimal", native_receive_with = "backbone_origin_decimal::Receiver")]
    pub admission_generation: u64,
    pub disposition: BackboneEffectDisposition,
}

mod backbone_origin_decimal {
    use serde::{Deserialize, Deserializer, Serializer};
    use semio_framework_value::{ValueError, native_decoding::{NativeReceive, owned::{NativeMappedReceiver, NativeReceiveMap, tree::{NativeReceiveFactory, NativeScalarReceiver, NativeScalarValue, NativeValueSource}}}};
    pub struct Decimal(u64);
    semio_framework_value::artifact_retire_leaf!(Decimal);
    impl<I: NativeValueSource + ?Sized> NativeScalarValue<I> for Decimal {
        fn read(input: &I) -> Result<Self, ValueError> { parse(input.text()?).map(Self).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "invalid unsigned decimal")) }
        fn read_copy_bytes(_: &I) -> Result<usize, ValueError> { Ok(128) }
    }
    impl<I: NativeValueSource + ?Sized> NativeReceive<I> for Decimal {
        type Receiver = NativeScalarReceiver<I, Self>;
        fn receiver() -> Self::Receiver { Self::Receiver::new() }
    }
    impl NativeReceiveMap<Decimal> for u64 { fn from_native(value: Decimal) -> Self { value.0 } }
    pub struct Receiver;
    impl<I: NativeValueSource + ?Sized> NativeReceiveFactory<I, u64> for Receiver {
        type Receiver = NativeMappedReceiver<I, Decimal, u64>;
        fn receiver() -> Self::Receiver { Self::Receiver::new() }
    }
    #[cfg(test)]
    #[test]
    fn original_decimal_matches_serde_wire_contract() {
        use semio_framework_value::DslValue;
        for (text, expected) in [("0", Some(0)), ("18446744073709551615", Some(u64::MAX)), ("", None), ("00", None), ("+1", None), ("18446744073709551616", None)] {
            let input = DslValue::String(text.to_owned());
            let native = <Decimal as NativeScalarValue<DslValue>>::read(&input).ok().map(|value| value.0);
            let serde = deserialize(serde_json::Value::String(text.to_owned())).ok();
            assert_eq!(native, expected, "{text:?}");
            assert_eq!(native, serde, "{text:?}");
        }
        assert!(<Decimal as NativeScalarValue<DslValue>>::read(&DslValue::Null).is_err());
    }
    pub fn serialize<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> { serializer.collect_str(value) }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        let text = String::deserialize(deserializer)?;
        parse(&text).ok_or_else(|| serde::de::Error::custom("invalid unsigned decimal"))
    }
    fn parse(text: &str) -> Option<u64> {
        if text.is_empty() || text.len() > 20 || (text.len() > 1 && text.starts_with('0')) || !text.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        text.parse().ok()
    }
    pub fn to_value(value: &u64) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(value.to_string()) }
    pub fn from_value(value: semio_framework_value::DslValue) -> Result<u64, semio_framework_value::ValueError> {
        if let semio_framework_value::DslValue::String(text) = value { if let Some(value) = parse(&text) { return Ok(value); } }
        Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "invalid unsigned decimal"))
    }
}

#[path = "📦️document-original/🦀️.rs"]
pub mod document_original;

#[path = "📦️document-original-upload/🦀️.rs"]
pub mod document_original_upload;

/// 🐚️ A typed side effect the guest emits toward the host — `📓️design-abi.md` §2, replacing [Design notes](README.md#source-notes-114).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[value(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub enum Effect {
    OpenWindow {
        req: RequestId,
        kind: WindowKindId,
        params: DslValue,
    },
    CloseWindow {
        window: WindowHandle,
    },
    Notify {
        message: String,
    },
    /// ✂️ Asks the shell to write a copied/cut fragment to the OS clipboard (system clipboard where
    /// available, session-local fallback otherwise) — emitted by `VcsArtifactApp`'s `copy`/`cut`
    /// interception, never constructed by an app directly.
    ClipboardWrite {
        fragment: ClipboardFragment,
    },
    RequestSync,
    /// 🧭️ Navigates the shell to a URI (studio/instance/document route).
    Navigate {
        uri: String,
    },
    /// 📂️ Replaces the active app instance's document with pack+spr bytes — the host-owned
    /// counterpart of `loadAppArtifactPack`, used when the plugin resolves a catalog/example studio
    /// and needs the shell to swap the live store without going through a persistence binding.
    LoadDocument {
        pack: Vec<u8>,
        spr: Vec<u8>,
    },
    /// 📮️ Replaces a document on behalf of the exact typed-operation result.
    LoadOperationDocument {
        pack: Vec<u8>,
        spr: Vec<u8>,
        origin: HostEffectOrigin,
    },
    /// 🌐️ Opens an external URL in a new browser tab — the host-bridge substitute for a program
    /// reaching into `web-sys`/`window()` directly, which the plugin capability lint forbids.
    OpenExternalUrl {
        url: String,
    },
    /// 🗂️ Replaces the active studio/window panel state with a serialized panel JSON.
    SetPanel {
        panel_json: String,
    },
    /// ⬇️ Downloads an in-memory media export as a file (base64 or utf-8 `data`).
    DownloadMediaExport {
        filename: String,
        mime_type: String,
        data: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
    },
    /// 🖼️ Renders one or more icon-scene requests to images and downloads each.
    IconRenderExport {
        items: Vec<IconRenderExportItem>,
    },
    /// 🎥️ Asks the host to render `program` frame by frame, encode it as H.264 in an MP4 and
    /// download it as `filename` — the host owns the canvas and the encoder a guest has none of, lends
    /// them only to a plugin that requested [`MEDIA_VIDEO_RENDER_CAPABILITY`], and runs the render as
    /// an event-sourced job ([`VideoRenderJobEvent`]) with progress and cancellation. See [`VideoRenderProgram`].
    VideoRenderExport {
        filename: String,
        program: VideoRenderProgram,
    },
    /// 📤️ Asks the shell to open a file picker and re-dispatch `import_action` with the
    /// picked file's contents as `{ payload, name }` args. When `multiple` is set, the picker allows
    /// selecting several files and `import_action` is re-dispatched once per file, sequentially, each
    /// call extending the args with `{ index, total }`.
    RequestFileOpen {
        req: RequestId,
        accept: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        read_as: Option<String>,
        import_action: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        args: Option<DslValue>,
        #[serde(default)]
        #[value(default)]
        multiple: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        max_file_bytes: Option<u32>,
    },
    /// 🎞️ Asks the shell to decode a video (via file picker, or `payload` bytes when the [Design notes](README.md#source-notes-224).
    RequestMediaFrames {
        req: RequestId,
        accept: String,
        frame_action: String,
        done_action: String,
        fallback_action: String,
        #[serde(default)]
        #[value(default)]
        sample_stride: u32,
        #[serde(default)]
        #[value(default)]
        max_frames: u32,
        #[serde(default)]
        #[value(default)]
        max_long_edge_px: u32,
        #[serde(default)]
        #[value(default)]
        fps_hint: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        payload: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        args: Option<DslValue>,
    },
    /// ✨️ Spawns a plugin instance (idempotent on `os_instance_id`) without focusing it.
    SpawnPluginInstance {
        req: RequestId,
        plugin_id: String,
        app_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        os_instance_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        document_json: Option<String>,
    },
    /// 🪟️ Spawns (if needed) and focuses/navigates to a plugin instance.
    OpenPluginInstance {
        plugin_id: String,
        app_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        os_instance_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        document: Option<PluginDocumentTarget>,
    },
    /// 🧰️ Programmatically switches the host-owned active utility of a window instance — the effect
    /// form of `setActiveUtility`, letting a plugin change utilities without a user click.
    SetActiveUtility {
        window_id: String,
        utility_id: String,
    },
    /// 🛠️ Programmatically switches the host-owned active tool of the active mode — the effect
    /// form of `setActiveTool`, letting a plugin change tools without a user click. Empty `tool_id`
    /// deactivates the current tool.
    SetActiveTool {
        tool_id: String,
    },
    /// 🗨️ Opens a declared `AppDefinition.dialogs` entry; `args` (an object keyed by arg id)
    /// pre-seeds the staged form. Kernel-altitude — plain `String`/`Value`, no manifest types.
    OpenDialog {
        req: RequestId,
        dialog_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        args: Option<DslValue>,
    },
    /// 🔁️ Re-dispatches `action` onto the same plugin instance after `delay_ms` — lets a
    /// plugin's `handle_action` advance staged/progressive work (e.g. a multi-pass reconstruction)
    /// over several ticks without blocking the host. The host feeds the follow-up response's own
    /// `requestedEffects` back through the same effect-application pass, so a `DispatchAction` can
    /// itself emit another one, chaining as many ticks as the plugin needs.
    DispatchAction {
        req: RequestId,
        action: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        args: Option<DslValue>,
        delay_ms: u64,
    },
    /// ⏪️ Asks the shell to redispatch a shell-owned command (dock/theme/locale/panel chrome) [Design notes](README.md#source-notes-314).
    ReplayShellCommand {
        action_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        args: Option<DslValue>,
    },
    /// 🔌️ Asks the shell to invoke an extension capability. `req` is MINTED by the guest [Design notes](README.md#source-notes-327).
    #[non_exhaustive]
    InvokeExtension {
        req: RequestId,
        extension_id: String,
        capability: String,
        request_json: String,
    },

    /// ✉️ Replaces every non-UI/non-event `AppFrame::*` plus `backbone-send` — `target`
    /// picks shell vs. backbone vs. a specific plugin/extension/topic.
    SendMessage {
        target: MessageEndpoint,
        #[value(with = "semio_framework_value::bytes::text")]
        #[serde(with = "octets_text")]
        payload: Vec<u8>,
        origin: Option<BackboneEffectOrigin>,
    },
    /// 📣️ Replaces `AppFrame::Events` — a pub/sub broadcast, not a directed message.
    PublishEvent {
        topic: String,
        payload: Vec<u8>,
    },
    BlobWrite {
        req: RequestId,
        media_type: MediaType,
        bytes: Vec<u8>,
    },
    /// 📥️ Also answers a lazy `read-asset` miss (assets are preloaded in
    /// `Event::InstanceOpen.assets`; this is the fallback for one that wasn't).
    BlobLoad {
        req: RequestId,
        hash: String,
    },
    HttpRequest {
        req: RequestId,
        method: String,
        url: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[value(default, skip_serializing_if = "Vec::is_empty")]
        headers: Vec<(String, String)>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        body: Option<Vec<u8>>,
        #[serde(default)]
        #[value(default)]
        stream: bool,
    },
    DocumentRead {
        req: RequestId,
        doc: ArtifactHandle,
        lane: String,
    },
    DocumentWrite {
        req: RequestId,
        doc: ArtifactHandle,
        lane: String,
        ops: Vec<u8>,
    },
    LinkResolve {
        req: RequestId,
        link: String,
    },
    /// 📖️ A bounded byte-file range under the exact mounted command and document revision.
    CurrentByteRange { req: RequestId, operation: u64, generation: u64, revision: [u8; 32], url: String, offset: u64, length: u32 },
    HostRequestCompletionAck { req: HostRequestCompletionId, accepted: bool },
    DocumentOriginalOpen { req: RequestId, document_id: String, link: String, expected_hash: Vec<u8> },
    DocumentOriginalPoll { req: RequestId, owner: u64 },
    DocumentOriginalRead { req: RequestId, owner: u64, offset: u64, length: u32 },
    DocumentOriginalClose { req: RequestId, owner: u64 },
    DocumentOriginalAbandon { req: HostRequestCompletionId, open_req: HostRequestCompletionId },
    DocumentOriginalUploadOpen { req: RequestId, document_id: String, length: u64, media_type: String },
    DocumentOriginalUploadPoll { req: RequestId, owner: u64 },
    DocumentOriginalUploadPage { req: RequestId, owner: u64, offset: u64, bytes: Vec<u8> },
    DocumentOriginalUploadCommit { req: RequestId, owner: u64 },
    DocumentOriginalUploadCancel { req: RequestId, owner: u64 },
    /// 🔍️ On-demand io-dialect lookup — the routing table itself is preloaded in
    /// `Event::InstanceOpen`; this is only for entries that weren't.
    RegistryQuery {
        req: RequestId,
        kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default, skip_serializing_if = "Option::is_none")]
        filter: Option<DslValue>,
    },
    /// 🗺️ Routed by the host `IoRouter` to the owning plugin as an `Event::Request` — one
    /// hop, no re-entrancy.
    IoCompose {
        req: RequestId,
        key: String,
        sources: Vec<String>,
    },
    /// 🚇️ Runs the best route `source -> target` of the host conversion graph over `payload` (JSON `IoPayload`) once this turn
    /// has returned, so a hop owned by the requester itself is safe.
    IoRun {
        req: RequestId,
        source: String,
        target: String,
        payload: Vec<u8>,
    },
    CacheDerive {
        req: RequestId,
        engine_id: String,
        input: Vec<u8>,
    },
    CacheRead {
        req: RequestId,
        engine_id: String,
        key: String,
    },
    /// ⏱️ Replaces self-tick loops and `pending_effects()` polling — the host wakes the
    /// instance with `Event::Timer { id }` after `after_ms`, repeating if `repeat` is set.
    SetTimer {
        id: u64,
        after_ms: u64,
        #[serde(default)]
        #[value(default)]
        repeat: bool,
    },
    SpawnJob {
        job: u64,
        kind: String,
        input: Vec<u8>,
        placement: JobPlacement,
    },
    CancelJob {
        job: u64,
    },
    /// ↩️ Answers an inbound `Event::Request { req, .. }` within a bounded number of turns.
    Respond {
        req: RequestId,
        result: RequestOutcome,
    },
    StorageRead {
        req: RequestId,
        key: String,
    },
    StorageWrite {
        req: RequestId,
        key: String,
        bytes: Vec<u8>,
    },
    StorageDelete {
        req: RequestId,
        key: String,
    },
    RequestCapability {
        req: RequestId,
        capability: CapabilityRequest,
    },
    ReleaseCapability {
        id: CapabilityId,
    },
    /// 📡️ Replaces `backbone-poll`/`backbone-status` — inbound traffic on `topic` arrives
    /// as `Event::Message`.
    Subscribe {
        topic: String,
    },
    Unsubscribe {
        topic: String,
    },
    /// 💡️ Requests an installed owner's operation within the shell's authenticated document scope.
    RequestServiceOperation {
        owner: String,
        service_id: String,
        action: String,
        payload: DslValue,
    },
}

/// 🪪️ Preserves the response request's full identity at text and binary boundaries.
#[derive(Clone, Copy, Debug, Eq, PartialEq, semio_framework_value::RetireOwned)]
pub struct HostRequestCompletionId(pub u64);

mod host_request_completion_id {
    use super::HostRequestCompletionId;
    use semio_framework_value::{
        DslValue, FromValue, ToValue, ValueError, ValueRefusalKind,
        native_decoding::{NativeReceive, owned::tree::{NativeScalarReceiver, NativeScalarValue, NativeValueSource}},
    };
    use serde::{Deserializer, Serializer};

    fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "invalid host completion request id") }

    fn parse(value: &str) -> Result<HostRequestCompletionId, ValueError> {
        if value.len() > 20 || !matches!(value.as_bytes().first(), Some(b'1'..=b'9')) || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(invalid());
        }
        value.parse().map(HostRequestCompletionId).map_err(|_| invalid())
    }

    impl ToValue for HostRequestCompletionId {
        fn to_value(&self) -> DslValue { DslValue::String(self.0.to_string()) }
    }

    impl FromValue for HostRequestCompletionId {
        fn from_value(value: DslValue) -> Result<Self, ValueError> {
            match value { DslValue::String(value) => parse(&value), _ => Err(invalid()) }
        }
    }

    impl serde::Serialize for HostRequestCompletionId {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            if self.0 == 0 { return Err(serde::ser::Error::custom("invalid host completion request id")); }
            serializer.collect_str(&self.0)
        }
    }

    struct Decimal;
    impl<'de> serde::de::Visitor<'de> for Decimal {
        type Value = HostRequestCompletionId;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("a nonzero decimal request id") }
        fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
            parse(value).map_err(|_| E::custom("invalid host completion request id"))
        }
    }

    impl<'de> serde::Deserialize<'de> for HostRequestCompletionId {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { deserializer.deserialize_str(Decimal) }
    }

    impl<I: NativeValueSource + ?Sized> NativeScalarValue<I> for HostRequestCompletionId {
        fn read(input: &I) -> Result<Self, ValueError> { parse(input.text()?) }
        fn read_copy_bytes(_: &I) -> Result<usize, ValueError> { Ok(20) }
    }

    impl<I: NativeValueSource + ?Sized> NativeReceive<I> for HostRequestCompletionId {
        type Receiver = NativeScalarReceiver<I, Self>;
        fn receiver() -> Self::Receiver { Self::Receiver::new() }
    }
}

impl Effect {
    /// 🔂️ The single constructor for the `#[non_exhaustive]` [`Effect::InvokeExtension`] variant —
    /// `req` MUST come from the guest `RequestRegistry` (`RequestRegistry::request_continuation`)
    /// or from a host-side WIT lift of an id the guest already minted. Hand-written ids resolve
    /// nothing, which is exactly the foot-gun the variant's `#[non_exhaustive]` closes.
    pub fn invoke_extension(req: RequestId, extension_id: String, capability: String, request_json: String) -> Self {
        Self::InvokeExtension { req, extension_id, capability, request_json }
    }
}

/// 🚦 Where a spawned job runs — `📓️design-abi.md` §2's `spawn-job.placement`: `Inline` shares
/// the instance's own turn budget, `Isolated` gets its own pooled actor, `Exclusive` gets a
/// dedicated one (e.g. flow/brep tessellation, per `📓️design-abi.md` §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub enum JobPlacement {
    Inline,
    Isolated,
    Exclusive,
}

//#region 🧵️SpawnedJobDrive
impl JobPlacement {
    /// 🔤️ The WIT `job-placement` case name this placement crosses the actor boundary as
    /// (`🔌️plugin/🧬️schema/📜️.wit`'s `enum job-placement`). jco hands a bare string for a WIT `enum`,
    /// not a `{tag}` record, so a renderer door reads THIS vocabulary and nothing else.
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::Isolated => "isolated",
            Self::Exclusive => "exclusive",
        }
    }

    /// 🔙️ The inverse of [`Self::wire_name`]. An unknown spelling is `None` rather than a silent
    /// default: a host that guessed `Inline` for an unrecognised placement would run a job meant for
    /// its own pooled actor inside the spawning instance's turn budget.
    pub fn from_wire_name(name: &str) -> Option<Self> {
        match name {
            "inline" => Some(Self::Inline),
            "isolated" => Some(Self::Isolated),
            "exclusive" => Some(Self::Exclusive),
            _ => None,
        }
    }

    /// 📚️ The whole vocabulary, in WIT declaration order — what a language-agnostic law enumerates.
    pub const ALL: [Self; 3] = [Self::Inline, Self::Isolated, Self::Exclusive];
}

/// 🧵 The event a completed spawned job owes its actor — the same correlation the guest's own reactor
/// reads (`⚛️reactor/🔄️turn/🦀️.rs`: the `job` id IS the parked request id, so no host-side table
/// exists or is needed).
pub fn spawned_job_completed_event(job: u64, completion: &SpawnedJobCompletion) -> Event {
    Event::JobCompleted { job, result: completion.outcome.clone() }
}

//#endregion 🧵️SpawnedJobDrive [Design notes](README.md#source-notes-540).
pub use ::replication::ArtifactDiff;

// 🎯️ W6 kernel unification: re-exports `protocol_core::UndoPolicy` (identical variants; the old
// CW3-era deferral note about a `#[serde(rename_all = "camelCase")]` mismatch no longer applies —
// see `HybridLogicalTimestamp`'s doc above for the same reconciliation).
pub use ::replication::UndoPolicy;


#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct InvocationResult {
    pub output: DslValue,
    pub mutations: Vec<KernelMutation>,
    pub inverse_group: UndoGroup,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub requested_effects: Vec<Effect>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<AppEvent>,
    #[value(default)]
    pub ui_scope: UiDirtyScope,
    /// 🧾️ Incremental command-history delivery. It is independent from `ui_scope`: history must
    /// become visible before effects or an unrelated UI refresh can be queued.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub history_patch: Option<HistoryPatch>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct ActionContext {
    pub invocation: ActionInvocation,
    pub document_snapshot: DslValue,
    pub view_state: ViewModel,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub granted_capabilities: Vec<CapabilityGrant>,
}

/// 🎛️ Context for a dispatched `CommandInvocation` — the command mirror of `ActionContext`.
/// No `document_snapshot`/`granted_capabilities`: `VcsArtifactApp` owns the store directly and
/// commands don't yet carry a capability grant model (mirrors actions' current state).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CommandContext {
    pub invocation: CommandInvocation,
    pub view_state: ViewModel,
}

/// 🧭️ The declaration-owned invocation a pure preview evaluates.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum PureInvocation {
    Action(semio_framework_manifest_address::ActionInvocation),
    Command(semio_framework_manifest_address::CommandInvocation),
}

/// 🪪️ A versioned expected guest document observation; session ownership remains outside this value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue)]
#[value(rename_all = "camelCase")]
pub struct ExpectedDocumentWitness {
    pub version: u8,
    pub lifetime: semio_framework_actor::instance_lifetime::ActorInstanceLifetime,
    #[value(serialize_with = "document_counter_to_value")]
    pub incarnation: u64,
    #[value(serialize_with = "document_counter_to_value")]
    pub generation: u64,
}

fn document_counter_to_value(value: &u64) -> DslValue { DslValue::String(value.to_string()) }

impl semio_framework_value::FromValue for ExpectedDocumentWitness {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let invalid = || ValueError::new(ValueRefusalKind::InvalidValue, "invalid expected document witness");
        let DslValue::Object(entries) = value else { return Err(invalid()) };
        if entries.len() != 4 || entries.iter().any(|(key, _)| !["version", "lifetime", "incarnation", "generation"].contains(&key.as_str())) { return Err(invalid()); }
        let mut version = None;
        let mut lifetime = None;
        let mut incarnation = None;
        let mut generation = None;
        let decimal = |value: DslValue| -> Result<u64, semio_framework_value::ValueError> {
            let DslValue::String(text) = value else { return Err(invalid()) };
            if text.is_empty() || text.len() > 20 || (text.len() > 1 && text.starts_with('0')) || !text.bytes().all(|byte| byte.is_ascii_digit()) { return Err(invalid()); }
            text.parse::<u64>().map_err(|_| invalid())
        };
        for (key, value) in entries {
            match key.as_str() {
                "version" if version.is_none() => version = Some(<u8 as semio_framework_value::FromValue>::from_value(value)?),
                "lifetime" if lifetime.is_none() => lifetime = Some(<semio_framework_actor::instance_lifetime::ActorInstanceLifetime as semio_framework_value::FromValue>::from_value(value)?),
                "incarnation" if incarnation.is_none() => incarnation = Some(decimal(value)?),
                "generation" if generation.is_none() => generation = Some(decimal(value)?),
                _ => return Err(invalid()),
            }
        }
        let (Some(1), Some(lifetime), Some(incarnation), Some(generation)) = (version, lifetime, incarnation, generation) else { return Err(invalid()) };
        if !lifetime.is_valid() { return Err(invalid()); }
        Ok(Self { version: 1, lifetime, incarnation, generation })
    }
}

fn expected_document_witness_from_value(value: DslValue) -> Result<Option<ExpectedDocumentWitness>, semio_framework_value::ValueError> {
    <ExpectedDocumentWitness as semio_framework_value::FromValue>::from_value(value).map(Some)
}

/// 🧑‍💻️ Pure command context; absent view state requires an authoritative retained caller surface.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PureCommandRequest {
    pub invocation: PureInvocation,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub view_state: Option<ViewModel>,
    #[value(default, skip_serializing_if = "Option::is_none", deserialize_with = "expected_document_witness_from_value")]
    pub expected_document_witness: Option<ExpectedDocumentWitness>,
}

impl PureCommandRequest {
    /// 🪟️ Binds a declared preview to explicit or authoritative retained caller context.
    pub fn bind_context(mut self, retained: Option<&ViewModel>) -> Result<Self, Fault> {
        self.refuse_unchecked_document_witness()?;
        self.view_state = self.view_state.or_else(|| retained.cloned());
        let unavailable = |message| Fault::new(FaultOrigin::Framework, FaultCode::new("plugin.unavailable"), message);
        match &mut self.invocation {
            PureInvocation::Action(invocation) => {
                let view = self.view_state.as_ref().ok_or_else(|| unavailable("action preview requires explicit caller context or its retained live surface"))?;
                invocation.address.mode_id = view.active_mode_id.clone().ok_or_else(|| unavailable("action preview requires the caller activeModeId"))?;
                let window = view.window_id.as_ref().or(view.focused_window_id.as_ref()).ok_or_else(|| unavailable("action preview requires the caller windowId or focusedWindowId"))?;
                let kind = view.window_instances.iter().find(|instance| &instance.id == window).map(|instance| instance.window_kind_id.as_str()).or(view.active_window_kind_id.as_deref());
                if invocation.address.window_kind_id != "*" && kind != Some(invocation.address.window_kind_id.as_str()) {
                    return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("input.invalid"), "action declaration does not own the caller target window kind"));
                }
                invocation.address.window_instance_id = window.clone();
            }
            PureInvocation::Command(invocation) => {
                if let semio_framework_manifest_address::CommandOwnerAddress::Mode { mode_id, .. } = &invocation.address.owner {
                    if self.view_state.as_ref().and_then(|view| view.active_mode_id.as_deref()) != Some(mode_id.as_str()) {
                        return Err(unavailable("mode command requires its active caller context"));
                    }
                }
            }
        }
        Ok(self)
    }

    /// 🚫️ Refuses witness-bearing commands until admission and publication both enforce them.
    pub fn refuse_unchecked_document_witness(&self) -> Result<(), Fault> {
        if self.expected_document_witness.is_some() {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("plugin.unavailable"), "document-witness command admission is not wired"));
        }
        Ok(())
    }
}

//#region 🔖️Presence

pub use ::replication::{decode_presence_history_edit, decode_presence_peer, encode_presence_history_edit, encode_presence_peer, PresenceHistoryEdit, PresenceHistoryEditStage, PresencePeer, PresenceToolRun, PresenceToolRunState, PresenceUi, PresenceViewKind, PresenceWindowView};

//#endregion 🔖️Presence
//#region 🔖️Window
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub invocation: ActionInvocation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowOutput {
    pub ui: UiNode,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<ActionRequest>,
}

//#endregion 🔖️Window
//#region 🔖️MergeStrategy

// 🎞️ `26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS` C10/W0: the CRDT-era
// per-artifact-kind merge projection is gone — CLAUDE.md forbids CRDTs and the projection had no
// remaining callers; merge behavior is now the single repo-wide `MergePolicy` setting (C3).
// `ArtifactMergeKind` itself stays: it is still a real artifact-kind tag, just without that reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ArtifactMergeKind {
    PlainRecord,
    OrderedSequence,
    TextSequence,
    TombstonedGraph,
    ContentAddressedBlob,
}

//#endregion 🔖️MergeStrategy
//#region 🔖️Event

/// 📨️ Who a `Event::Message` came from / an `Effect::SendMessage` targets — `📓️design-abi.md`
/// §2. This single shape replaces `backbone-poll`, the `DocumentChanged` push, `InvokeExtension`
/// replies, and topic subscriptions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[value(crate="::semio_framework_value",rename_all = "camelCase",rename_all_fields="camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub enum MessageEndpoint {
    Shell { instance: PluginInstanceId },
    Backbone { uri: String },
    PluginInstance { id: PluginInstanceId },
    Extension { id: String },
    Topic { name: String },
}

pub use ::replication::wire::command_ingress::{
    command_maximum_bytes, command_maximum_pages, COMMAND_ARCHIVE_MAXIMUM_BYTES, COMMAND_ARCHIVE_MAXIMUM_PAGES, FixedCommandPage, CommandPageSet, PagedCommand, PagedCommandReader, CommandEnvelope, CommandBatch, CommandEnvelopeSet, RejectedCommandBuild, RejectedCommandBuildRegistry, CommandBatchProgress, CommandBatchDriver, CommandDriverRegistry, CommandPageCursor, CommandIngressStatus, MountedDownloadAck, MountedDownloadChunk, WindowSelectionAck, COMMAND_PAGE_MAXIMUM_BYTES, COMMAND_MAXIMUM_BYTES, COMMAND_MAXIMUM_PAGES, COMMAND_BATCH_MAXIMUM_ITEMS, INVOCATION_RESULT_PACK_MAXIMUM_BYTES,
    NATURAL_SOURCE_COMMAND_KIND, ActorInstanceOpenPurpose, NaturalSourcePrepare, NaturalSourceWireAction, NaturalSourceControlEvent, NaturalSourceWireDeclaration, NaturalSourceWireLoan, NaturalSourceWireControl, NaturalSourceWirePhase, NaturalSourceWireResult, NaturalSourceWireAck,
    OriginalMediaWireLoan, OriginalMediaWireControl, OriginalMediaControlEvent, OriginalMediaWirePhase, OriginalMediaWireResult, OriginalMediaWireCommit, OriginalMediaWirePreview, PickerCustodyIdentity, OriginalMediaWireAck, ORIGINAL_MEDIA_COMMAND_KIND
};

/// 📬️ Everything the host delivers into a guest's `reactor::poll` — the full inbound contract
/// from `📓️design-abi.md` §2. Lifecycle events open/close/activate/suspend an instance and push
/// capability/quota changes; channel/surface/completion/messaging/timer/request events drive a
/// turn. Nothing constructs one yet — additive, packet A2-abi-sdk's executor is the first reader.
pub use semio_framework_actor::instance_lifetime::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceLifetime, ActorInstanceOpenRequest, ActorUiPatchReceipt};

#[path = "📥️cold-pair/🦀️.rs"]
mod cold_pair;

pub use cold_pair::{ColdDocumentPairApplied, ColdDocumentPairCursor, ColdDocumentPairFrontier, ColdDocumentPairHeader, ColdDocumentPairPage, ColdPairIngressStatus, COLD_PAIR_MAXIMUM_BYTES, COLD_PAIR_MAXIMUM_PAGES, COLD_PAIR_PAGE_MAXIMUM_BYTES};

/// 🪟️ A control for one exact mounted selection page and action.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]
pub struct WindowSelectionControlEvent { pub instance:u32, pub activation_generation:u64, pub action_sequence:u64, pub operation:u64, pub operation_generation:u64, pub page_generation:u64, pub sequence:u32, pub attempt:u8, pub request_id:u64, pub phase:String }

/// 🌊️ A control for the exact mounted download held by this instance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]
pub struct MountedDownloadControlEvent { pub instance:u32, pub activation_generation:u64, pub operation_id:String, pub generation:String, pub offset:String, pub action:String, pub length:u32 }

/// 📂️ One scoped folder archive load request: its Shell instance and the exact `SEMIOL1I` wire that `semio-os-channel-archive-ingress` validates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]
pub struct FolderArchiveLoadEvent {
    pub instance: u32,
    pub request: Vec<u8>,
}

impl FolderArchiveLoadEvent {
    pub const REQUEST_MAGIC: &'static [u8; 8] = b"SEMIOL1I";
    pub const REQUEST_MAXIMUM_BYTES: usize = 37 + 40 + 2 * 2048 + 4096;

    /// 🪪️ The envelope the kernel can check without the archive crate: the request magic, a bounded extent and an instance that matches the key header.
    pub fn is_authentic(&self) -> bool {
        self.instance != 0 && (37..=Self::REQUEST_MAXIMUM_BYTES).contains(&self.request.len()) && self.request.starts_with(Self::REQUEST_MAGIC)
            && self.request[8..12] == self.instance.to_le_bytes()
    }
}

/// 🧷️ A mounted action identity supplied by its authenticated host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]
pub struct MountedUiActionOrigin { pub activation_generation:u64, pub action_sequence:u64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
#[expect(clippy::large_enum_variant, reason = "Command ingress carries one fixed bounded page inline; delivery must not allocate an indirect page owner.")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
#[value(crate="::semio_framework_value",rename_all="camelCase",rename_all_fields="camelCase",deny_unknown_fields)]
pub enum Event {
    /// 🐣️ First event an instance receives — config/assets/capabilities/quotas are preloaded so
    /// the first `poll` never blocks. `actor` is a placeholder `String` until the concurrently
    /// landing `🎭️actor` crate's `RuntimeActorId` exists (this packet must not depend on it —
    /// see the report's `🎭️actor` naming-hazard note).
    InstanceOpen {
        request: ActorInstanceOpenRequest,
        purpose: ActorInstanceOpenPurpose,
        app_id: AppInstanceId,
        actor: String,
        config: Vec<u8>,
        assets: Vec<(String, Vec<u8>)>,
        capabilities: Vec<BrokerCapabilityGrant>,
        quotas: QuotaSchema,
    },
    InstanceClose(ActorInstanceCloseRequest),
    InstanceLifecycleAck(ActorInstanceLifecycleAck),
    Activate {
        reason: ActivationEvent,
    },
    SuspendRequest,
    CapabilityChanged {
        change: CapabilityChange,
    },
    QuotaChanged {
        quotas: QuotaSchema,
    },

    CommandIngressPage {
        cursor: CommandPageCursor,
        bytes: FixedCommandPage,
    },

    ColdDocumentPairPage(ColdDocumentPairPage),
    OriginalMediaControl(OriginalMediaControlEvent),
    NaturalSourcePrepare(NaturalSourcePrepare),
    NaturalSourceControl(NaturalSourceControlEvent),
    FolderArchiveLoad(FolderArchiveLoadEvent),
    MountedDownloadControl(MountedDownloadControlEvent),
    WindowSelectionControl(WindowSelectionControlEvent),

    /// 🎬️ `wit-flip` (26/08/20) — a user action against a UI node, `pack`-encoded
    /// `semio_ui_contract::UiIntent`. Separate from paged command ingress so the host can
    /// tell a genuine UI interaction from a channel command without decoding the payload —
    /// `component.wit`'s `events::ui-intent-event`.
    UiIntent {
        instance: PluginInstanceId,
        intent: Vec<u8>,
        origin: Option<MountedUiActionOrigin>,
    },

    SurfaceVisible {
        surface: String,
        body_key: String,
        view_state: Vec<u8>,
    },
    StagedFormRequested {
        instance: u32,
        surface: String,
        body_key: String,
        request: Vec<u8>,
    },
    SurfaceHidden {
        surface: String,
    },
    SurfaceResized {
        surface: String,
        width: u32,
        height: u32,
    },
    PatchAck {
        receipt: ActorUiPatchReceipt,
        surface: String,
        revision: u64,
    },
    /// 🩹️ Guest resends a full patch body (not a diff) on rejection — `revision`/`reason` name
    /// what the host couldn't apply.
    PatchRejected {
        receipt: ActorUiPatchReceipt,
        surface: String,
        revision: u64,
        reason: String,
    },

    Completed {
        req: RequestId,
        result: RequestOutcome,
    },
    /// 📬️ Returns an exact broker-owned document Original reply to its waiting receiver.
    DocumentOriginalCompleted {
        req: RequestId,
        result: RequestOutcome,
    },
    HttpChunk {
        req: RequestId,
        bytes: Vec<u8>,
        done: bool,
    },
    JobProgress {
        job: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[value(default,skip_serializing_if="Option::is_none")]
        progress: Option<Vec<u8>>,
    },
    JobCompleted {
        job: u64,
        result: RequestOutcome,
    },
    /// 🧵️ Hands a spawned job back to the actor that spawned it: a host that cannot cross the job exports on an instance
    /// answers `Effect::SpawnJob` with this and the actor steps the job inside its own turns. `JobCompleted` with an
    /// error then withdraws it.
    RunJob {
        job: u64,
        kind: String,
        input: Vec<u8>,
    },

    Message {
        source: MessageEndpoint,
        #[value(with = "semio_framework_value::bytes")]
        payload: Vec<u8>,
    },

    Timer {
        id: u64,
    },
    Wake,

    /// ❓️ The former `extension.invoke`/`artifact-compose`/`io-run`/`io-sniff`/`artifact-infer`/
    /// `artifact-mutation-plan`/`migrate-artifact` — answered with `Effect::Respond` within a
    /// bounded number of turns, or by spawning a job.
    Request {
        req: RequestId,
        from: MessageEndpoint,
        capability: String,
        #[value(with = "semio_framework_value::bytes")]
        payload: Vec<u8>,
    },
}

//#endregion 🔖️Event
//#region 🔖️TurnResult
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
#[value(crate="::semio_framework_value",rename_all="camelCase")]
pub struct TurnResult {
    pub retained_receipt: RetainedTurnReceipt,
    pub ui_patches: UiTurnPatches,
    pub effects: Vec<Effect>,
    /// 👥️ M2 (ticket 26/08/17 `design-unified.md`): render-plane presence derived this turn by the [Design notes](README.md#source-notes-850).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default,skip_serializing_if="Vec::is_empty")]
    pub presence: Vec<PresenceUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default,skip_serializing_if="Option::is_none")]
    pub next_wake: Option<u64>,
    pub status: TurnStatus,
    pub fuel_used: u64,
    pub command_ingress: CommandIngressStatus,
    pub cold_pair_ingress: ColdPairIngressStatus,
    pub lifecycle_receipt: Option<ActorInstanceLifecycleReceipt>,
    pub ui_patch_receipt: Option<ActorUiPatchReceipt>,
}

/// 📬️ The successful Poll capsule carries one kernel result. Refused actor turns use the separate failure receipt.
#[derive(Debug, PartialEq, Serialize, Deserialize, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[serde(deny_unknown_fields)]
#[value(crate="::semio_framework_value",deny_unknown_fields)]
pub struct KernelPollOutput {
    #[serde(rename = "Ok")]
    #[value(rename = "Ok")]
    pub result: TurnResult,
}

impl KernelPollOutput {
    pub const RESULT_KEY: &'static str = "Ok";
}

impl TurnResult {
    /// 🔗️ Checks the typed count while all publication descendants remain in this structural owner.
    pub fn validate_ui_patch_receipt(&self) -> Result<(), &'static str> {
        ActorUiPatchReceipt::validate_pairing(self.ui_patch_receipt, self.ui_patches.len())
    }
}

#[path = "📤️return/📦️content/🦀️.rs"]
pub mod return_content;

#[path = "📤️return/📦️content/💌️message/🦀️.rs"]
pub mod return_message;

//#endregion 🔖️TurnResult
//#region 🔖️Broker
/// 🪝️ What the scheduler calls into around a turn — admission, accounting, breach policy, and
/// capability-change fan-out. `📓️design-abi.md` §5: "effective permissions = extension requests
/// ∩ the host plugin's extension-point allowance ∩ user approvals ∩ the host plugin's own
/// effective set" — `admit_effect` is where that intersection is enforced.
pub trait BrokerHooks {
    fn admit_effect(&self, instance: &PluginInstanceId, effect: &Effect) -> impl std::future::Future<Output = Result<(), Fault>> + Send;
    fn on_turn_finished(&self, instance: &PluginInstanceId, usage: &Usage) -> impl std::future::Future<Output = ()> + Send;
    fn on_breach(&self, instance: &PluginInstanceId, breach: &QuotaBreach) -> impl std::future::Future<Output = FailureAction> + Send;
    fn on_capability_change(&self, instance: &PluginInstanceId, change: &CapabilityChange) -> impl std::future::Future<Output = ()> + Send;
}

//#endregion 🔖️Broker

#[cfg(test)]
use semio_framework_pack_json::ArtifactCanonicalJsonNode as Node;
#[cfg(test)]
use semio_framework_value::Number;
#[cfg(test)]
use semio_framework_kernel_media_jobs::{FRAMEWORK_RESERVED_JOB_KIND, IMPORT_ARGUMENT_CHUNK, IMPORT_ARGUMENT_CHUNK_COUNT, IMPORT_ARGUMENT_INDEX, IMPORT_ARGUMENT_NAME, IMPORT_ARGUMENT_PAYLOAD, IMPORT_ARGUMENT_TOTAL, IMPORT_CHUNK_BYTES, IMPORT_STAGING_MAXIMUM_BYTES, IMPORT_STAGING_RUNS, ImportArguments, ImportChunk, ImportStaging, ImportStagingRefusal, ImportStagingScope, IMPORT_ARGUMENT_RUN, MEDIA_EXPORT_BASE64_ENCODING, MEDIA_EXPORT_UTF8_ENCODING, MediaExportEncodingError, SPAWNED_JOB_DEADLINE_MS, SPAWNED_JOB_FUEL, SPAWNED_JOB_STEP_CEILING, SpawnedJobDriveError, SpawnedJobStep, VIDEO_RENDER_PROGRAM_SCHEMA, import_chunk_arguments, import_payload_chunks, media_export_bytes, spawned_job_completion};

//#region 🔖️Effect
#[cfg(test)]
#[path = "🧪️tests/💡️service-operation/🦀️.rs"]
mod service_operation_tests;

//#region ⬇️MediaExportEncoding
#[cfg(test)]
#[path = "🧪️tests/⬇️media-export-encoding/🦀️.rs"]
mod media_export_encoding_tests;

//#endregion ⬇️MediaExportEncoding
//#region 🎞️VideoRenderProgram
#[cfg(test)]
#[path = "🧪️tests/🎞️video-render-program/🦀️.rs"]
mod video_render_program_tests;

//#endregion 🎞️VideoRenderProgram
//#region 📤️FileOpenImport
#[cfg(test)]
#[path = "🧪️tests/📤️file-open-import/🦀️.rs"]
mod file_open_import_tests;

//#endregion 📤️FileOpenImport
//#region 🧵️SpawnedJobDrive
#[cfg(test)]
#[path = "🧪️tests/🧵️spawned-job-drive/🦀️.rs"]
mod spawned_job_drive_tests;

//#endregion 🧵️SpawnedJobDrive
//#endregion 🔖️Effect
//#region 🔖️TurnResult
#[cfg(test)]
#[path = "🧪️tests/🗣️return-content-dialects/🦀️.rs"]
mod return_content_dialect_tests;

#[cfg(test)]
#[path = "📤️return/📦️content/🖼️framing/🧪️tests/🔬️standalone/🦀️.rs"]
mod return_content_framing_tests;

#[cfg(test)]
#[path = "📤️return/📦️content/💌️message/🧪️tests/💌️message/🦀️.rs"]
mod return_content_message_tests;

#[cfg(test)]
#[path = "📤️return/🏠️source/🧪️tests/🔬️standalone/🦀️.rs"]
mod return_source_inventory_tests;

#[cfg(test)]
#[path = "📤️return/🏠️source/📚️entries/🧪️tests/📚️entries/🦀️.rs"]
mod return_source_entries_tests;

#[cfg(test)]
#[path = "📤️return/🏠️source/📚️entries/🦀️.rs"]
mod return_source_entries;
//#endregion 🔖️TurnResult

#[cfg(test)]
#[path="🧪️tests/📝️staging/🦀️.rs"]
mod staged_form_event_tests;

/// 🔠️ The serde form of a byte field that crosses the guest boundary: one canonical base64 text, the form the native
/// receiver takes in bulk. An array of numbers is refused.
mod octets_text {
    pub fn serialize<S: serde::Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&semio_framework_value::bytes::encode_base64(bytes))
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(deserializer)?;
        semio_framework_value::bytes::decode_base64(&text).map_err(serde::de::Error::custom)
    }
}
