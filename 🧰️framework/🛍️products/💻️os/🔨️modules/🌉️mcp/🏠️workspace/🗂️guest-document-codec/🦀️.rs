//! 🗂️ Guest document codec routes: print, apply, replay, compile and sqlite snapshot bridges.

#[cfg(not(target_arch = "wasm32"))]
use semio_plugin_host::GuestRuntimes;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Mutex;
#[cfg(not(target_arch = "wasm32"))]
use crate::compiled_components::shared_plugin_runtime;
#[cfg(not(target_arch = "wasm32"))]
use crate::plugin_artifact_channel::shared_compiled_component;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
#[cfg(not(target_arch = "wasm32"))]
use semio_framework_value::{native_decoding::NativeCallFailure, native_encoding::NativeEncodingReceiverFrame, RetainedWorkOutcome, ValueError, ValueRefusalKind};

//#region 🗂️GuestDocumentCodec

/// ⛽️ The ceiling one pure `codec` call runs under. The WIT states the contract these functions [Design notes](README.md#source-notes-18).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DOCUMENT_BACKBONE_BINDING_GENERATION: u64 = 1;

/// 🎚️ The ceiling of one pure codec call on the owned interpreter, issued now from the `interpreted` class of `codec-budget-classes.json`: the wall is `now + deadlineMicroseconds + deadlineMicrosecondsPerInputByte * input_bytes`, because the interpreter's deadline is an absolute reading of the process clock and a relative constant would already be past in a process older than it.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn headless_codec_budget(input_bytes: usize) -> semio_framework::kernel::Budget {
    codec_class_budget("interpreted", input_bytes)
}

/// 🎚️ The ceiling of the named class of `codec-budget-classes.json` for a call over `input_bytes`, issued at the current process-clock reading.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn codec_class_budget(class: &str, input_bytes: usize) -> semio_framework::kernel::Budget {
    use semio_framework_value::DslValue;
    fn member<'a>(value: &'a DslValue, key: &str) -> Option<&'a DslValue> { match value { DslValue::Object(members) => members.iter().find(|(name, _)| name == key).map(|(_, value)| value), _ => None } }
    let classes: DslValue = semio_framework_pack_json::from_json_str(include_str!("codec-budget-classes.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("schema-checked codec budget classes");
    let class = member(&classes, "classes").and_then(|classes| member(classes, class)).expect("declared codec class");
    let number = |key: &str| member(class, key).and_then(DslValue::as_u64);
    let wall = number("deadlineMicroseconds").expect("class deadline").saturating_add(number("deadlineMicrosecondsPerInputByte").unwrap_or(0).saturating_mul(input_bytes as u64));
    semio_plugin_host::issued_codec_budget(number("fuel").unwrap_or(u64::MAX), wall)
}

/// 🔎️ Prints `pack`/`spr` through one compiled component under the interpreted class, polling `scope` for cancellation at every fuel observation. A budget or a cancellation is a fault of the call, never a verdict on the document, so it is answered as a typed gateway fault and only the guest's own refusal is returned as the diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub fn print_mirror_verdict(runtime: &GuestRuntimes, compiled: &semio_plugin_host::CompiledHandle, schema: &str, pack: &[u8], spr: &[u8], scope: &semio_os_mcp_port::channel_port::ActivationScope) -> Result<Result<(), String>, GatewayError> {
    use semio_plugin_guest_contract::{GuestCallCancellation, TurnFault};
    let cancellation = GuestCallCancellation::default();
    let outcome = semio_framework_async::block_on(runtime.codec_print_mirror_observed(compiled, schema, pack, spr, headless_codec_budget(pack.len() + spr.len()), |_, _| { if scope.checkpoint().is_err() { cancellation.cancel(); } }, &cancellation));
    scope.checkpoint().map_err(crate::compiled_components::activation_fault)?;
    match outcome {
        Ok(_) => Ok(Ok(())),
        Err(TurnFault::DeadlineExceeded | TurnFault::FuelExhausted | TurnFault::Cancelled) => Err(GatewayError::new(GatewayErrorCode::BudgetExceeded, format!("printing the `{schema}` document reached its codec budget before it settled; this is a budget fault, not a verdict on the document")).retryable()),
        Err(fault) => Ok(Err(fault.to_string())),
    }
}

/// 🌐️ The process's document-socket I/O reactor, for the hub DOCUMENT SOCKET and nothing else: the one [`store::sync::DocumentSocketReactor`] the native artifact actors poll their own socket against, so this gateway owns no runtime of its own.
///
/// 🐛️ A hub document opened here dials its socket on a `WorkerPool` thread that no Tokio runtime owns (`semio_os_services::TokioHostRuntime` carries no reactor despite the name), so the first dial panicked with "there is no reactor running" until the caller entered a reactor around `ArtifactHost::open` and the guest codec calls (measured live on hub 7681, 2026-09-22). The same reactor drives the event pump of [`store::sync::ArtifactHost::pump_events_key`].
#[cfg(not(target_arch = "wasm32"))]
pub fn hub_socket_reactor() -> Result<&'static store::sync::DocumentSocketReactor, GatewayError> {
    store::sync::DocumentSocketReactor::shared().map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("starting the hub document-socket reactor: {error}")))
}

/// 💓️ Whether a hub document event is a moment an agent session owes the hub a presence beat: a
/// new connection (`Session`) or a live status on it. Everything else leaves the roster as it is.
#[cfg(not(target_arch = "wasm32"))]
pub fn agent_presence_moment(event: &store::sync::ArtifactEvent) -> bool {
    matches!(event, store::sync::ArtifactEvent::Session { .. } | store::sync::ArtifactEvent::Status(store::sync::ArtifactSyncStatus { remote: store::sync::RemoteState::Live { .. }, .. }))
}

/// 🤖️ The identity-only peer an agent session beats: every app-owned ephemeral absent, and no
/// admitted field claimed, since the hub overwrites label, user, role, color, surface and principal
/// kind with what it authenticated for the socket.
#[cfg(not(target_arch = "wasm32"))]
pub fn agent_presence_peer(actor: &str) -> store::os_spr::PresencePeer {
    store::os_spr::PresencePeer {
        actor: actor.to_string(),
        connected_at_ms: 0,
        label: None,
        presence_pack: None,
        user_id: None,
        role: None,
        drag_ghost_json: None,
        interaction: None,
        color: None,
        surface: None,
        views: Vec::new(),
        ui: None,
        tool_run: None,
        principal_kind: None,
        active_tool: None,
        history_edit: None,
        typing: Vec::new(),
    }
}

/// 🗂️ One package's own document codec, as the component exports it — the compiled component plus
/// the artifact schema it was registered for.
///
/// 🧭️ `runtime` is the process-wide [`shared_plugin_runtime`] and never a second one: a
/// `wasmtime::Component` belongs to the `Engine` that compiled it, so `compiled` is only
/// instantiable by the runtime that produced it.
#[cfg(not(target_arch = "wasm32"))]
struct GuestCodecRoute {
    pub dialect: semio_framework_artifact_reference::ArtifactDialect,
    pub artifact_schema: String,
    pub plugin_id: String,
    pub runtime: Arc<GuestRuntimes>,
    pub compiled: semio_plugin_host::CompiledHandle,
}

/// 🗂️ Every guest-backed codec this process has registered, in registration order. [Design notes](README.md#source-notes-91).
#[cfg(not(target_arch = "wasm32"))]
fn guest_codec_routes() -> &'static Mutex<Vec<Arc<GuestCodecRoute>>> {
    static ROUTES: std::sync::OnceLock<Mutex<Vec<Arc<GuestCodecRoute>>>> = std::sync::OnceLock::new();
    ROUTES.get_or_init(|| Mutex::new(Vec::new()))
}

#[cfg(not(target_arch = "wasm32"))]
fn guest_codec_route_snapshot() -> Vec<Arc<GuestCodecRoute>> {
    guest_codec_routes().lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

/// 📥️ `(pack, spr) -> (dsl, ops)` through whichever registered component owns this pair. [Design notes](README.md#source-notes-111).
#[cfg(not(target_arch = "wasm32"))]
pub fn guest_print_mirror<'a>(pack: &'a [u8], spr: &'a [u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<store::os_store::text_format::ArtifactTextFiles, store::VcsError>> + Send + 'a>> {
    Box::pin(async move {
        let routes = guest_codec_route_snapshot();
        let mut refusals: Vec<String> = Vec::new();
        for route in &routes {
            match route.runtime.codec_print_mirror(&route.compiled, &route.artifact_schema, pack, spr, &headless_codec_budget(pack.len() + spr.len())).await {
                Ok(mirror) => return Ok(store::os_store::text_format::ArtifactTextFiles { dsl: mirror.dsl, ops: mirror.ops }),
                Err(error) => refusals.push(format!("{}/{}: {error}", route.plugin_id, route.artifact_schema)),
            }
        }
        Err(store::VcsError::Deserialize(format!("no registered guest codec prints this pair ({} candidate(s): {})", routes.len(), refusals.join("; "))))
    })
}

/// 🧩️ `(pack, spr, encode_ops_vec) -> (pack, spr, ops text)` through the same route resolution.
/// The ops text is the component's own print of the RESULT pair, never a host re-derivation.
#[cfg(not(target_arch = "wasm32"))]
pub fn guest_apply_ops_binary<'a, 'b>(pack: &'a [u8], spr: &'a [u8], ops: &'a [u8], identity: &'a mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'b>) -> store::os_store::serialization::ArtifactCodecApplyFuture<'a> {
    Box::pin(async move {
        let routes = guest_codec_route_snapshot();
        let mut refusals: Vec<String> = Vec::new();
        for route in &routes {
            let budget = headless_codec_budget(pack.len() + spr.len() + ops.len());
            let applied = match route.runtime.codec_apply_ops(&route.compiled, &route.artifact_schema, pack, spr, ops, &budget, &mut *identity).await {
                Ok(applied) => applied,
                Err(error) => {
                    refusals.push(format!("{}/{}: {error}", route.plugin_id, route.artifact_schema));
                    continue;
                }
            };
            let mirror = route
                .runtime
                .codec_print_mirror(&route.compiled, &route.artifact_schema, &applied.pack, &applied.spr, &budget)
                .await
                .map_err(|error| store::VcsError::Serialize(format!("{}/{} applied the batch but cannot print the result: {error}", route.plugin_id, route.artifact_schema)))?;
            return Ok((applied.pack, applied.spr, mirror.ops));
        }
        Err(store::VcsError::Deserialize(format!("no registered guest codec applies this batch ({} candidate(s): {})", routes.len(), refusals.join("; "))))
    })
}

/// 📜️ `(pack, spr, encode_envelopes) -> (pack, spr, ops text)` — the replica fold of a ledger
/// stream through the same route resolution; the ops text is the component's own print of the result.
#[cfg(not(target_arch = "wasm32"))]
fn guest_replay_envelopes<'a>(pack: &'a [u8], spr: &'a [u8], envelopes: &'a [u8]) -> store::os_store::serialization::ArtifactCodecApplyFuture<'a> {
    Box::pin(async move {
        let routes = guest_codec_route_snapshot();
        let mut refusals: Vec<String> = Vec::new();
        for route in &routes {
            let budget = headless_codec_budget(pack.len() + spr.len() + envelopes.len());
            let replayed = match route.runtime.codec_replay_envelopes(&route.compiled, &route.artifact_schema, pack, spr, envelopes, &budget, |_, _| {}, &semio_plugin_guest_contract::GuestCallCancellation::default()).await {
                Ok(replayed) => replayed,
                Err(error) => {
                    refusals.push(format!("{}/{}: {error}", route.plugin_id, route.artifact_schema));
                    continue;
                }
            };
            let mirror = route
                .runtime
                .codec_print_mirror(&route.compiled, &route.artifact_schema, &replayed.pack, &replayed.spr, &budget)
                .await
                .map_err(|error| store::VcsError::Serialize(format!("{}/{} replayed the ledger but cannot print the result: {error}", route.plugin_id, route.artifact_schema)))?;
            return Ok((replayed.pack, replayed.spr, mirror.ops));
        }
        Err(store::VcsError::Deserialize(format!("no registered guest codec replays this ledger ({} candidate(s): {})", routes.len(), refusals.join("; "))))
    })
}

/// 🚫️ `interface codec` exports five functions and neither of these is one of them: there is no
/// `compile-dsl` and no `edit-text-from-envelope` in the WIT, because both belong to the FOLDER text
/// lane (`FolderTextStorage`'s `.dsl`/`.ops` writes) and a guest-backed codec exists precisely for a
/// binding that has no folder. A typed refusal naming that is the honest answer; fabricating text
/// here would put bytes in a `.ops` file that no component ever produced.
#[cfg(not(target_arch = "wasm32"))]
pub fn guest_compile_dsl<'a>(_dsl: &'a str, _ops: &'a str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(store::os_store::serialization::ArtifactPackFiles, String), store::VcsError>> + Send + 'a>> {
    Box::pin(async move { Err(store::VcsError::Deserialize("a guest-backed document codec has no `compile-dsl`: `interface codec` exports pack-schema-hash, genesis, print-mirror, apply-ops and replay-envelopes only".to_string())) })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn guest_edit_text_from_envelope<'a>(_envelope: &'a store::os_spr::MutationEnvelope) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, store::VcsError>> + 'a>> {
    Box::pin(async move { Err(store::VcsError::Deserialize("a guest-backed document codec has no per-envelope text printer: `interface codec` prints whole pairs, not single edits".to_string())) })
}

/// 🪶️ Resolves semantic snapshot conversion by its declared schema and exact dialect.
/// 🖥️ Classifies the VM's intrinsic outcome separately from a provider rejection.
#[cfg(not(target_arch = "wasm32"))]
fn guest_sqlite_turn_error(error: semio_plugin_guest_contract::TurnFault) -> semio_framework::io_schema::IoError {
    use semio_plugin_guest_contract::TurnFault;
    use semio_framework_value::{ValueError, ValueRefusalKind};
    let kind = match &error {
        TurnFault::Cancelled => ValueRefusalKind::Canceled,
        TurnFault::Exhausted | TurnFault::DeadlineExceeded | TurnFault::FuelExhausted => ValueRefusalKind::WorkLimit,
        TurnFault::ActorCall(_) | TurnFault::Host(_) | TurnFault::Guest(_) | TurnFault::Trapped(_) => ValueRefusalKind::InvariantViolated,
    };
    semio_framework::io_schema::IoError::from_value_error(ValueError::new(kind, error.to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
fn guest_sqlite_route(schema: &str, dialect: &semio_framework_artifact_reference::ArtifactDialect) -> Result<Arc<GuestCodecRoute>, semio_framework::io_schema::IoError> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    guest_codec_routes().lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().find(|route| route.artifact_schema == schema && &route.dialect == dialect).cloned().ok_or_else(|| semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner, format!("no guest SQLite provider for {schema} at {}", dialect.to_coordinate()))))
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(semio_framework_value::RetireOwned)]
struct GuestSqliteCall<T: semio_framework_value::RetireOwned> {
    receiver: Option<NativeEncodingReceiverFrame>,
    result: NativeCallFailure<T, semio_framework::io_schema::IoError>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: semio_framework_value::RetireOwned> GuestSqliteCall<T> {
    fn new() -> Self {
        Self { receiver: None, result: NativeCallFailure { output: None, operation: None, context: None, receipt_refusal: None } }
    }
}

#[cfg(not(target_arch = "wasm32"))]
macro_rules! receive_guest_sqlite {
    ($native:expr, $call:expr, $operation:expr) => {{
        let native = $native;
        let call = $call;
        let run = native.with_encoding_receiver(&mut call.receiver, &mut call.result, |remaining, observer, allocation, _, _, output, fault| {
            match ($operation)(remaining, observer, allocation) {
                Ok(value) => *output = Some(value),
                Err(error) => *fault = Some(error),
            }
        });
        let settle = (|| -> Result<(), store::NativeSnapshotFailure> {
            if let Some(receiver) = call.receiver.as_mut().filter(|receiver| !semio_framework_value::RetireOwned::retirement_ready(*receiver)) {
                receiver.settle_pair()?;
                let allocation = receiver.take_allocation_failure()?;
                native.release_encoding_receiver(receiver)?;
                if !allocation.is_empty() {
                    return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "guest SQLite call has an unsettled allocation refusal").into());
                }
            }
            Ok(())
        })();
        match (run, settle) {
            (Ok(()), settle) => settle,
            (Err(error), Ok(())) => Err(error.into()),
            (Err(error), Err(settle)) => Err(settle.with_context_refusal(error)),
        }
    }};
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(semio_framework_value::RetireOwned)]
struct GuestSqliteExportFrame {
    guest: GuestSqliteCall<semio_plugin_guest_contract::sqlite_wire::SnapshotFileResult>,
    database: Option<semio_framework::sqlite_snapshot::SqliteDatabase>,
}

#[cfg(not(target_arch = "wasm32"))]
fn guest_sqlite_export(schema: &str, dialect: &semio_framework_artifact_reference::ArtifactDialect, payload: &semio_framework::io_schema::IoPayload, output: &mut Option<semio_framework::io_schema::IoResult<semio_framework::sqlite_snapshot::SqliteDatabase>>, control: &mut semio_framework::sqlite_snapshot::SqliteSnapshotControl<'_>, native: &mut store::NativeSnapshotDecodeOwner<'_, '_>) -> RetainedWorkOutcome<(), store::NativeSnapshotFailure> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    use semio_framework::{ io_schema::{IoError, IoOutcome, IoPayload}, sqlite_snapshot::{self, SnapshotEncoding, SqliteSnapshotPhase}};
    use semio_os_kernel::io::{self};
    use semio_plugin_guest_contract::{sqlite_wire, GuestCallCancellation};
    native.receive_nested::<GuestSqliteExportFrame, _, store::NativeSnapshotFailure>(output, &mut |slot, produced, _, _, native| store::native_snapshot_turn(|work| {
        work.admit(native.native())?;
        *slot = Some(GuestSqliteExportFrame { guest: GuestSqliteCall::new(), database: None });
        let frame = slot.as_mut().unwrap();
        *produced = Some((|| {
            control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, 0, 0).map_err(IoError::from_value_error)?;
            let route = guest_sqlite_route(schema, dialect)?;
            let (encoding, bytes) = match payload { IoPayload::Binary(bytes) => (SnapshotEncoding::Binary, bytes.as_slice()), IoPayload::Text(text) => (SnapshotEncoding::Text, text.as_bytes()) };
            let limits = control.limits();
            let cancel = GuestCallCancellation::default();
            let _reactor = hub_socket_reactor().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvariantViolated, error.to_string())))?.enter();
            let mut progress_refusal = None;
            let grant = native.remaining_grant();
            receive_guest_sqlite!(native.native(), &mut frame.guest, |remaining, observer, allocate| {
                let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new_forwarded(remaining, observer, allocate).map_err(IoError::from_value_error)?;
                semio_framework_async::block_on(route.runtime.codec_sqlite_export(&route.compiled, &dialect.to_coordinate(), encoding.as_str(), bytes, limits, &headless_codec_budget(bytes.len()), |_, _| {
                    if let Err(cause) = control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, 0, 0) { if progress_refusal.is_none() { progress_refusal = Some(cause) } cancel.cancel(); }
                }, &cancel, grant, &mut identity)).map_err(|error| progress_refusal.take().map(IoError::from_value_error).unwrap_or_else(|| guest_sqlite_turn_error(error)))
            }).map_err(|cause| IoError { cause, diagnostics: Vec::new() })?;
            let wire = guest_sqlite_reply(&mut frame.guest)?;
            let file = match wire {
                sqlite_wire::SnapshotFileResult::Done(file) => file,
                sqlite_wire::SnapshotFileResult::Rejected(rejection) => return Err(guest_sqlite_rejection(rejection)?),
                sqlite_wire::SnapshotFileResult::Pending(_) => return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::OwnershipLimit, "guest SQLite export remains in guest custody pending its funded retirement"))),
            };
            frame.database = Some(sqlite_snapshot::import_sqlite_database_controlled(&file.bytes, control).map_err(IoError::from_value_error)?);
            let (actual, actual_encoding) = io::io_mechanism::take_sqlite_snapshot_metadata_controlled(frame.database.as_mut().unwrap(), control).map_err(IoError::from_value_error)?;
            if actual != *dialect || actual_encoding != encoding { return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue, "guest SQLite export metadata disagrees with its exact requested snapshot"))); }
            let diagnostics = sqlite_wire::decode_diagnostics(&file.diagnostics).map_err(IoError::from_value_error)?;
            Ok(IoOutcome { value: frame.database.take().unwrap(), diagnostics })
        })());
        Ok(())
    }))
}

#[cfg(not(target_arch = "wasm32"))]
fn guest_sqlite_reply<T: semio_framework_value::RetireOwned>(call: &mut GuestSqliteCall<T>) -> Result<&mut T, semio_framework::io_schema::IoError> {
    use semio_framework::io_schema::IoError;
    let mut failure = call.result.operation.take();
    if let Some(context) = call.result.context.take() {
        failure = Some(match failure {
            Some(IoError { cause, diagnostics }) => IoError { cause: cause.with_context_refusal(context), diagnostics },
            None => IoError::from_value_error(context),
        });
    }
    if let Some(receipt) = call.result.receipt_refusal.take() {
        failure = Some(match failure {
            Some(IoError { cause, diagnostics }) => IoError { cause: cause.with_receipt_refusal(receipt), diagnostics },
            None => IoError::from_value_error(receipt),
        });
    }
    if let Some(error) = failure { return Err(error); }
    call.result.output.as_mut().ok_or_else(|| IoError::from_value_error(ValueError::invariant("guest SQLite call produced no reply")))
}

#[cfg(not(target_arch = "wasm32"))]
fn guest_sqlite_rejection(rejection: &mut semio_plugin_guest_contract::sqlite_wire::SnapshotRejection) -> Result<semio_framework::io_schema::IoError, semio_framework::io_schema::IoError> {
    use semio_framework::io_schema::IoError;
    let diagnostics = semio_plugin_guest_contract::sqlite_wire::decode_diagnostics(&rejection.diagnostics).map_err(IoError::from_value_error)?;
    Ok(IoError { cause: ValueError::new(rejection.kind, std::mem::take(&mut rejection.message)).into(), diagnostics })
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(semio_framework_value::RetireOwned)]
struct GuestSqliteImportFrame {
    pub(crate) database: Option<semio_framework::sqlite_snapshot::SqliteDatabase>,
    pub bytes: Vec<u8>,
    pub(crate) coordinate: String,
    guest: GuestSqliteCall<semio_plugin_guest_contract::sqlite_wire::SnapshotPayloadResult>,
    diagnostics: Vec<semio_framework::Diagnostic>,
}

/// 🪶️ Quotes the exact original coordinate allocation before its caller slot adopts it.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn guest_sqlite_import_coordinate(dialect:&semio_framework_artifact_reference::ArtifactDialect,coordinate:&mut String,native:&mut store::NativeSnapshotEncodeOwner<'_, '_>)->Result<(),semio_framework_value::ValueError>{
    use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneProgress};
    if !coordinate.is_empty()||coordinate.capacity()!=0{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"guest coordinate original slot is occupied"))}
    let extent=dialect.artifact_kind.len().checked_add(dialect.standard.len()).and_then(|n|n.checked_add(dialect.subset.len())).and_then(|n|n.checked_add(2)).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"guest dialect coordinate extent overflow"))?;
    let remaining=native.remaining_grant();
    if remaining.maximum_items==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"guest coordinate requires original work authority"))}
    if remaining.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"guest coordinate requires original depth authority"))}
    if remaining.maximum_copy_bytes<extent||remaining.maximum_capacity_bytes<extent{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"guest coordinate requires original physical authority"))}
    let layout=std::alloc::Layout::array::<u8>(extent).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"guest dialect coordinate allocation extent overflow"))?;
    let result=native.native().scoped_stage(|native|{
        native.begin_stage(extent)?;native.charge(extent)?;
        let pointer=unsafe{std::alloc::alloc(layout)};
        if pointer.is_null(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"guest coordinate allocation failed"))}
        *coordinate=unsafe{String::from_raw_parts(pointer,0,extent)};
        for part in [dialect.artifact_kind.as_str(),"@",dialect.standard.as_str(),"/",dialect.subset.as_str()]{coordinate.push_str(part);native.advance(part.len())?;native.checkpoint()?;}
        Ok(())
    });
    let progress=RetainedCloneProgress{copied_items:usize::from(coordinate.capacity()!=0),copied_bytes:coordinate.len(),retained_capacity_bytes:if coordinate.capacity()!=0{extent}else{0},released_bytes:0};
    native.record_progress(progress).map_err(|error|error.with_retained_progress(progress))?;
    result.map_err(|error|error.with_retained_progress(progress))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn guest_sqlite_import(schema: &str, dialect: &semio_framework_artifact_reference::ArtifactDialect, database: &mut Option<semio_framework::sqlite_snapshot::SqliteDatabase>, encoding: semio_framework::sqlite_snapshot::SnapshotEncoding, output: &mut Option<semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload>>, control: &mut semio_framework::sqlite_snapshot::SqliteSnapshotControl<'_>, native: &mut store::NativeSnapshotEncodeOwner<'_, '_>) -> RetainedWorkOutcome<(), store::NativeSnapshotFailure> {
    use semio_framework::{io_schema::{IoError,IoOutcome,IoPayload},sqlite_snapshot::{self,SqliteSnapshotPhase}};
    use semio_plugin_guest_contract::{sqlite_wire,GuestCallCancellation};
    use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant};
    if database.is_none(){return RetainedWorkOutcome { result: Err(ValueError::invariant("guest SQLite import original database is absent").into()), work: 0 }}
    native.receive_nested::<GuestSqliteImportFrame, _, store::NativeSnapshotFailure>(output, &mut |slot, produced, marker, failure, native| store::native_snapshot_turn(|work| {
        work.admit_encode(native.native())?;
        *slot=Some(GuestSqliteImportFrame{database:None,bytes:Vec::new(),coordinate:String::new(),guest:GuestSqliteCall::new(),diagnostics:Vec::new()});
        let frame=slot.as_mut().unwrap();
        work.take(native.move_existing(database, &mut frame.database, marker, failure))?;
        marker.reset_completed()?;
        *produced=Some((||{
            control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,0,0).map_err(IoError::from_value_error)?;
            let route=guest_sqlite_route(schema,dialect)?;
            let limits=control.limits();
            semio_os_kernel::io::io_mechanism::attach_sqlite_snapshot_metadata(frame.database.as_mut().unwrap(),dialect,encoding,control).map_err(IoError::from_value_error)?;
            frame.bytes=sqlite_snapshot::export_sqlite_database_controlled(frame.database.as_ref().unwrap(),control).map_err(IoError::from_value_error)?;
            guest_sqlite_import_coordinate(dialect,&mut frame.coordinate,native).map_err(IoError::from_value_error)?;
            let cancel=GuestCallCancellation::default();
            let _reactor=hub_socket_reactor().map_err(|error|IoError::from_value_error(ValueError::new(ValueRefusalKind::InvariantViolated,error.to_string())))?.enter();
            let mut progress_refusal=None;
            let grant:RetainedCloneGrant=native.remaining_grant();
            receive_guest_sqlite!(native.native(), &mut frame.guest, |remaining,observer,allocate|{
                let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new_forwarded(remaining,observer,allocate).map_err(IoError::from_value_error)?;
                semio_framework_async::block_on(route.runtime.codec_sqlite_import(&route.compiled,&frame.coordinate,&frame.bytes,limits,&headless_codec_budget(frame.bytes.len()),|_,_|{if let Err(cause)=control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,0,0){if progress_refusal.is_none(){progress_refusal=Some(cause)}cancel.cancel();}},&cancel,grant,&mut identity)).map_err(|error|progress_refusal.take().map(IoError::from_value_error).unwrap_or_else(||guest_sqlite_turn_error(error)))
            }).map_err(|cause| IoError { cause, diagnostics: Vec::new() })?;
            match guest_sqlite_reply(&mut frame.guest)? {
                sqlite_wire::SnapshotPayloadResult::Rejected(rejection)=>Err(guest_sqlite_rejection(rejection)?),
                sqlite_wire::SnapshotPayloadResult::Pending(_)=>Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::OwnershipLimit,"guest SQLite import retains its original component ticket"))),
                sqlite_wire::SnapshotPayloadResult::Done(payload)=>{
                    if payload.encoding.as_str()!=encoding.as_str(){return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue,"guest SQLite import returned a different native encoding")))}
                    if matches!(encoding,sqlite_snapshot::SnapshotEncoding::Text)&&std::str::from_utf8(&payload.bytes).is_err(){return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue,"guest SQLite import returned invalid UTF8")))}
                    frame.diagnostics=sqlite_wire::decode_diagnostics(&payload.diagnostics).map_err(IoError::from_value_error)?;
                    let bytes=std::mem::take(&mut payload.bytes);
                    let value=match encoding{sqlite_snapshot::SnapshotEncoding::Binary=>IoPayload::Binary(bytes),sqlite_snapshot::SnapshotEncoding::Text=>IoPayload::Text(String::from_utf8(bytes).unwrap())};
                    Ok(IoOutcome{value,diagnostics:std::mem::take(&mut frame.diagnostics)})
                },
            }
        })());
        Ok(())
    }))
}

/// 🗂️ Registers `artifact_schema`'s document codec from the component's OWN `codec` export, and [Design notes](README.md#source-notes-326).
#[cfg(not(target_arch = "wasm32"))]
pub fn register_guest_document_codec(plugin_id: &str, artifact_schema: &str, dialect: semio_framework_artifact_reference::ArtifactDialect, component: &[u8], expected_pack_schema_hash: &str) -> Result<[u8; 32], GatewayError> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    let runtime = shared_plugin_runtime()?;
    let compiled = shared_compiled_component(runtime.as_ref(), plugin_id, component)?;
    let pack_schema_hash = semio_framework_async::block_on(runtime.codec_pack_schema_hash(&compiled, artifact_schema, &headless_codec_budget(0)))
        .map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("`{plugin_id}` could not answer codec.pack-schema-hash for `{artifact_schema}`: {error}")))?;
    let computed = pack_schema_hash.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    if !expected_pack_schema_hash.is_empty() && computed != expected_pack_schema_hash {
        return Err(GatewayError::new(
            GatewayErrorCode::PreconditionFailed,
            format!("`{plugin_id}`'s own codec hashes `{artifact_schema}` to {computed}, but the hub's document descriptor declares {expected_pack_schema_hash}"),
        ));
    }
    let sqlite_schema = semio_framework_async::block_on(runtime.codec_sqlite_schema(&compiled, &dialect.to_coordinate(), &headless_codec_budget(0))).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("guest semantic SQLite schema: {error}")))?;
    let mut routes = guest_codec_routes().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(route) = routes.iter().find(|route| route.artifact_schema == artifact_schema && route.dialect == dialect) {
        if route.plugin_id != plugin_id || route.compiled.package_hash != compiled.package_hash { return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "an exact guest snapshot route is already owned by another plugin or component")); }
        return Ok(pack_schema_hash);
    }
    let codec = store::os_store::serialization::ArtifactCodec {
        schema: artifact_schema.to_string(),
        extension: "semio",
        native_identity: store::os_store::serialization::ArtifactNativeSnapshotIdentity::Guest { plugin_id: plugin_id.to_string(), package_hash: compiled.package_hash, schema: artifact_schema.to_string() },
        snapshot_sqlite: Some(store::os_store::serialization::ArtifactSqliteSnapshotCodec { schema: std::borrow::Cow::Owned(sqlite_schema), snapshot_type: None, export: guest_sqlite_export, import: guest_sqlite_import,export_file:None,import_file:None }),
        pack_schema_hash,
        reference:Some(store::os_store::serialization::ArtifactCodecReference{
        compile_dsl: guest_compile_dsl,
        print_mirror: guest_print_mirror,
        edit_text_from_envelope: guest_edit_text_from_envelope,
        apply_ops_binary: guest_apply_ops_binary,
        replay_envelopes: guest_replay_envelopes,
        }),
    };
    let assembly = semio_framework_schema_registry::assembly::begin().map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
    let binding=semio_os_kernel::io::ArtifactCodecBinding::from_codec(semio_os_kernel::io::ArtifactCodecBindingChannel::Guest,plugin_id,Some(dialect.artifact_kind.clone()),Vec::new(),Some(dialect.clone()),None,&codec);
    semio_os_kernel::io::commit_artifact_assembly_registry_plan(&assembly, semio_os_kernel::io::ArtifactAssemblyRegistryPlan { document_bindings:vec![binding],document_codecs: vec![codec.clone()], native_snapshots: vec![semio_os_kernel::io::io_mechanism::NativeSnapshotRegistration { dialect: dialect.clone(), codec }], ..Default::default() }).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("registering a guest-backed semantic codec for `{artifact_schema}`: {error}")))?;
    routes.push(Arc::new(GuestCodecRoute { dialect, artifact_schema: artifact_schema.to_string(), plugin_id: plugin_id.to_string(), runtime: Arc::clone(&runtime), compiled }));
    Ok(pack_schema_hash)
}

//#endregion 🗂️GuestDocumentCodec

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn codec_budget_vectors_match_the_class_arithmetic_and_survive_process_age() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/codec-budget.json")).unwrap();
    let classes: serde_json::Value = serde_json::from_str(include_str!("codec-budget-classes.json")).unwrap();
    for row in vectors["rows"].as_array().unwrap() {
        let class = row["class"].as_str().unwrap();
        let declared = &classes["classes"][class];
        let before = semio_framework_job::default_now_us().unwrap();
        let budget = codec_class_budget(class, row["inputBytes"].as_u64().unwrap() as usize);
        let after = semio_framework_job::default_now_us().unwrap();
        assert_eq!(budget.fuel, declared["fuel"].as_u64().unwrap_or(u64::MAX), "{row}");
        let wall = row["wallMicroseconds"].as_u64().unwrap();
        assert_eq!(declared["deadlineMicroseconds"].as_u64().unwrap() + declared["deadlineMicrosecondsPerInputByte"].as_u64().unwrap() * row["inputBytes"].as_u64().unwrap(), wall, "{row}");
        assert!(budget.deadline_us >= before + wall && budget.deadline_us <= after + wall, "{row}");
    }
    assert_eq!(semio_plugin_host::GUEST_CODEC_BUDGET.fuel, classes["classes"]["hub"]["fuel"].as_u64().unwrap());
    assert_eq!(semio_plugin_host::GUEST_CODEC_BUDGET.deadline_us, classes["classes"]["hub"]["deadlineMicroseconds"].as_u64().unwrap());
}
