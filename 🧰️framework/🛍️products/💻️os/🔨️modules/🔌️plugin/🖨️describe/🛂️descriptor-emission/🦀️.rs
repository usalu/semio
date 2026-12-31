//! 🛂️ `semio-plugin-describe` — the build-time-only descriptor emitter
//! (`📓️design-abi.md` §3, packet E1-describe). `describe <component.wasm> --out <dir>`
//! instantiates the built `world actor` component exactly once, with ONLY its `pure` import
//! satisfied and a fuel cap, calls the `describe()` export, decodes the packed
//! `semio_framework_manifest_plugin::PackageDescriptor` it returns and writes its canonical SEMANTIC form —
//! `🛂️.descriptor.semio` (pack bytes) + `🔣️.json` (readable mirror) — to `--out <dir>`. The
//! semantic descriptor carries no byte identity: the binding to shipped bytes lives in the generated
//! `ComponentReceiptV1` (ticket 26/09/23 wave A2), so a descriptor is equal under every profile.
//! Never instantiated or invoked by the OS at runtime — see `🧬️schema/📜️.wit`'s
//! `describe` interface doc.
extern crate semio_os_pack as store;

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use semio_framework_manifest_plugin::{CanonicalDescriptorValue, PackageDescriptor, ASSEMBLY_FAILED_PLUGIN_ID};
use semio_plugin_guest_contract::{GuestCallCancellation, TurnFault};
use semio_plugin_interpreter_runtime::{OwnedCompiledGuest, OwnedRuntime};
/// 🧠️ The owned core-export set of the interpreter the emitter drives; the owned core-export law reads it.
#[cfg(test)]
use semio_plugin_interpreter::OwnedSemioExport;

//#region 🔖️ActorBindings
#[cfg(test)]
#[path = "../🧪️tests/🔬️actor-bindings/🦀️.rs"]
mod actor_bindings;

/// 🧬️ `pure` (`📜️pure.wit`) is `world actor`'s ONLY import — `log`/`now-ms`/`trace-span`, none
/// fallible, none async. This emitter's host state carries nothing: `describe()` never legitimately
/// needs to log, read the clock, or trace — a component that does so during `describe()` is doing
/// something the descriptor contract does not ask for, but the calls are still satisfied (never
/// trapped) so a component that calls them for its own bookkeeping still completes.
#[cfg(test)]
struct DescribeHostState {
    wasi_ctx: wasmtime_wasi::WasiCtx,
    resource_table: wasmtime::component::ResourceTable,
}

/// 🌐️ WASI Preview 2, required even though `world actor` declares no wasi import: a real
/// `wasm32-wasip2` build pulls `wasi:io/poll` and friends in transitively via the Rust target's own
/// runtime shim, so `pure` alone leaves the linker short and instantiation fails. Sandboxed default
/// ctx — `describe()` is a pure metadata read and is granted no stdio, filesystem or network.
#[cfg(test)]
impl wasmtime_wasi::WasiView for DescribeHostState {
    fn ctx(&mut self) -> wasmtime_wasi::WasiCtxView<'_> {
        wasmtime_wasi::WasiCtxView { ctx: &mut self.wasi_ctx, table: &mut self.resource_table }
    }
}

// 🚫️async: E1 — `wasmtime::component::bindgen!` generates this `Host` trait from the WIT, which
// declares `log`/`now-ms`/`trace-span` sync; the signature is external and fixed, not chosen here.
// See R9/R2 E1.
#[cfg(test)]
impl actor_bindings::semio::framework::pure::Host for DescribeHostState {
    fn log(&mut self, level: String, message: String) {
        eprintln!("[describe:{level}] {message}");
    }

    fn operation_clock_us(&mut self,_clock_binding:u64)->Option<u64>{None}
    fn actor_execution_clock_us(&mut self,_clock_binding:u64)->Option<u64>{None}
    fn offload_capacity(&mut self)->u32{0}
    fn offload_submit(&mut self,_task:String,_input:Vec<u8>)->u64{0}
    fn offload_poll(&mut self,_ticket:u64)->Option<Vec<u8>>{Some(Vec::new())}

    fn now_ms(&mut self) -> i64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|duration| duration.as_millis() as i64).unwrap_or(0)
    }

    fn trace_span(&mut self, name: String) {
        eprintln!("[describe:trace] {name}");
    }

    fn report_fault(&mut self, fault: Vec<u8>) -> wasmtime::Result<()> {
        let fault = semio_framework_diagnostic::decode_fault_bytes(&fault);
        Err(wasmtime::Error::msg(format!("{}: {}", fault.code.0, fault.message)))
    }
}

/// 🎟️ `pure`'s `async func` operation doors (`operation-begin` … `operation-finish`) and actor doors. `bindgen!` places every WIT
/// `async func` on `HostWithStore` with an `Accessor`, never on `Host`. `describe()` owns no receiving operation, so
/// each operation door answers the refusal code 6 and no admission is ever granted; the actor doors answer -1, no actor.
#[cfg(test)]
impl actor_bindings::semio::framework::pure::HostWithStore<DescribeHostState> for wasmtime::component::HasSelf<DescribeHostState> {
    async fn original_query_actor(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _index: u32) -> i32 {
        -1
    }

    async fn post_apply_edge_context(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _index: u32) -> i32 {
        -1
    }

    async fn operation_begin(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>) -> Result<u64, u32> {
        Err(6)
    }

    async fn operation_progress(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _completed: u64, _total: u64, _owned: u64) -> u32 {
        6
    }

    async fn operation_allocation(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _bytes: u64, _owned: u64, _next: u64, _maximum: u64) -> u32 {
        6
    }

    async fn operation_reserve_return(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _kind: actor_bindings::semio::framework::pure::OperationReturnAllocation, _count: u64) -> u32 {
        6
    }

    async fn operation_finish(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _owned: u64) -> u32 {
        6
    }
}

/// 🧬️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (B1 world-collapse): the five type-only interfaces
/// plus `ui`'s empty marker `resource surface`. `Actor::add_to_linker` (the whole-world linker call
/// the collapsed world requires) demands a `Host` impl for every interface `wit-parser` surfaces as
/// an import, including those present ONLY because an exported signature references their types.
/// Those traits declare no methods, so each impl is empty by construction.
#[cfg(test)]
impl actor_bindings::semio::framework::types::Host for DescribeHostState {}
#[cfg(test)]
impl actor_bindings::semio::framework::capabilities::Host for DescribeHostState {}
#[cfg(test)]
impl actor_bindings::semio::framework::effects::Host for DescribeHostState {}
#[cfg(test)]
impl actor_bindings::semio::framework::events::Host for DescribeHostState {}
#[cfg(test)]
impl actor_bindings::semio::framework::ui::Host for DescribeHostState {}
#[cfg(test)]
impl actor_bindings::semio::framework::instance_lifetime::Host for DescribeHostState {}

#[cfg(test)]
impl actor_bindings::semio::framework::ui::HostSurface for DescribeHostState {
    /// 🚫️async: E1 — `bindgen!` fixes this resource-destructor signature. No host function here ever
    /// hands a `surface` handle to the guest, so no handle exists to drop.
    fn drop(&mut self, _rep: wasmtime::component::Resource<actor_bindings::semio::framework::ui::Surface>) -> wasmtime::Result<()> {
        Ok(())
    }
}

//#region 🚫️host-async is refused, on purpose
/// 🚫️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (B1 world-collapse): `describe()` MUST BE PURE. It is
/// build-time-only metadata extraction over a sandboxed Store with no services behind it, so every
/// one of `host-async`'s 24 awaitable imports resolves to this fault rather than to a real host
/// operation — a component whose `describe()` tries to read storage, fetch a URL or open a window is
/// doing something the descriptor contract does not ask for, and must fail LOUDLY at describe time
/// rather than emit a descriptor built from a half-satisfied environment.
///
/// The world still has to be fully linked (`Actor::add_to_linker` defines `pure` AND `host-async`
/// together, and an unresolved import fails instantiation outright), which is exactly why these
/// exist as refusals rather than as omissions.
#[cfg(test)]
fn describe_must_be_pure(name: &str) -> Vec<u8> {
    semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Os, semio_framework_diagnostic::FaultCode::new("describe.impure"), format!("host-async {name} is not available during describe() — the descriptor contract requires describe() to be pure")))
}

/// 🚪️ `emit`/`emit-patch`, the fire-and-forget doors. Dropped with a loud stderr line rather than
/// silently: nothing consumes effects at describe time, and a `describe()` that emits one is the
/// same contract violation the 24 refusals above cover.
#[cfg(test)]
impl actor_bindings::semio::framework::host_async::Host for DescribeHostState {
    /// 🚫️async: E1 — the WIT declares both sync (deliberate one-way doors); `bindgen!` mirrors that.
    fn emit(&mut self, _value: actor_bindings::semio::framework::effects::Effect) {
        eprintln!("[describe] ignoring host-async emit(): describe() must be pure");
    }

    fn emit_patch(&mut self, _patch: actor_bindings::semio::framework::ui::UiPatch) {
        eprintln!("[describe] ignoring host-async emit-patch(): describe() must be pure");
    }
}

#[cfg(test)]
impl actor_bindings::semio::framework::host_async::HostWithStore<DescribeHostState> for wasmtime::component::HasSelf<DescribeHostState> {
    async fn storage_read(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::StorageReadParams) -> Result<Option<Vec<u8>>, Vec<u8>> {
        Err(describe_must_be_pure("storage-read"))
    }

    async fn storage_write(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::StorageWriteParams) -> Result<(), Vec<u8>> {
        Err(describe_must_be_pure("storage-write"))
    }

    async fn storage_delete(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::StorageDeleteParams) -> Result<(), Vec<u8>> {
        Err(describe_must_be_pure("storage-delete"))
    }

    async fn blob_load(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::BlobLoadParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("blob-load"))
    }

    async fn blob_write(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::BlobWriteParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("blob-write"))
    }

    async fn blob_read(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _hash: String) -> Result<wasmtime::component::StreamReader<u8>, Vec<u8>> {
        Err(describe_must_be_pure("blob-read"))
    }

    async fn http_fetch(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::HttpParams) -> Result<actor_bindings::semio::framework::host_async::HttpResponse, Vec<u8>> {
        Err(describe_must_be_pure("http-fetch"))
    }

    async fn artifact_read(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::ArtifactReadParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("artifact-read"))
    }

    async fn artifact_write(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::ArtifactWriteParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("artifact-write"))
    }

    async fn link_resolve(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _link: Vec<u8>) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("link-resolve"))
    }

    async fn registry_query(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::RegistryQueryParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("registry-query"))
    }

    async fn io_compose(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::IoComposeParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("io-compose"))
    }

    async fn io_run(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::IoRunParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("io-run"))
    }

    async fn cache_derive(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::CacheDeriveParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("cache-derive"))
    }

    async fn cache_read(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::CacheReadParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("cache-read"))
    }

    async fn invoke_extension(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::InvokeExtensionParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("invoke-extension"))
    }

    async fn open_window(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::OpenWindowParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("open-window"))
    }

    async fn open_dialog(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::OpenDialogParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("open-dialog"))
    }

    async fn dispatch_action(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::DispatchActionParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("dispatch-action"))
    }

    async fn spawn_plugin_instance(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::SpawnPluginInstanceParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("spawn-plugin-instance"))
    }

    async fn request_file_open(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::RequestFileOpenParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("request-file-open"))
    }

    async fn request_media_frames(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::RequestMediaFramesParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("request-media-frames"))
    }

    async fn request_capability(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _params: actor_bindings::semio::framework::effects::RequestCapabilityParams) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("request-capability"))
    }

    async fn spawn_job(_accessor: &wasmtime::component::Accessor<DescribeHostState, Self>, _job: u64, _kind: String, _input: Vec<u8>, _placement: actor_bindings::semio::framework::effects::JobPlacement) -> Result<Vec<u8>, Vec<u8>> {
        Err(describe_must_be_pure("spawn-job"))
    }
}
//#endregion 🚫️host-async is refused, on purpose
//#endregion 🔖️ActorBindings

//#region 🔖️Describe
/// ⛽️ Fuel cap for the single `describe()` call, bounded so a malformed or hostile `describe()`
/// cannot hang the build. This call happens once, at build time, and does no IO/UI/effect work.
///
/// 🐛️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (D0/registrar): was `5_000_000`, described as
/// "generous for a pure struct-building function" — an estimate made against the *shape* of the
/// function, never against a real component. `🗒️note`'s own `describe()` measured **92_327_773**
/// fuel on an unoptimized `wasm32-wasip2` build: 18× the old cap, so every real plugin trapped
/// mid-`AppBuilder::try_build_definition` with a bare "error while executing" and no mention of
/// fuel. Debug wasm is the build the describe step actually consumes, so it is the build the cap
/// must be sized against; `semio-s-plugin-gis` exhausted **4_000_000_000** fuel at ~1_024_604 ms
/// (2026-09-17), so `8_000_000_000` was the next measured step. `🏛️architect` (the program artifact
/// hosted over the whole `stdio-semio` member set) exhausted it at `opt-level = 1` on 2026-10-12 and then
/// completed at **22_659_514_423** fuel (≈ 490 s), so `32_000_000_000` is the next measured step. Re-measure,
/// do not re-estimate, if a larger plugin trips it.
const DESCRIBE_FUEL_BUDGET: u64 = 32_000_000_000;

/// ⏳️ The descriptor tool root authors one absolute microsecond deadline from this duration and its program clock.
const DESCRIBE_DEADLINE_MS: u32 = 1_800_000;

/// 🎟️ The one fixed turn a descriptor emission runs under: a describe call retains nothing, so its five-axis grant stays small and explicit.
fn describe_budget() -> semio_framework_kernel_identity::Budget {
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4_096, maximum_capacity_bytes: 4_096, maximum_release_bytes: 4_096, maximum_depth: 8 };
    let deadline_us = semio_framework_job::default_now_us().expect("descriptor root clock is available").checked_add(u64::from(DESCRIBE_DEADLINE_MS)*1_000).expect("descriptor deadline fits the original clock");
    let work = semio_framework_actor::OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: deadline_us, fuel: DESCRIBE_FUEL_BUDGET };
    semio_framework_kernel_identity::Budget { retained: semio_framework_actor::RetainedTurnInput { operation: 1, generation: 1, epoch: 1, work, grant }, retained_policy: grant, work_fuel: DESCRIBE_FUEL_BUDGET, fuel: DESCRIBE_FUEL_BUDGET, deadline_us, max_effects: 0, max_patch_bytes: 0, max_frames: 0 }
}

/// 🛡️ Ceiling for the one artifact the emitter reads: a `wasm32-wasip2` component built either as the
/// shipped `wasm-release` bytes (bounded at 1 GiB by `SHIPPED_COMPONENT_MAX_BYTES`) or as the local-only
/// `wasm-prototype` bytes of the single plugin being edited (bounded at 512 MiB by `ITERATE_COMPONENT_MAX_BYTES`):
/// the larger of the two profile bounds. It is deliberately NOT the runtime ceiling a served component meets.
pub const DESCRIBE_ARTIFACT_MAX_BYTES: u64 = 1024 * 1024 * 1024;

/// 🧱 Fixed-size IO keeps hashing and publication memory/work bounded and observable.
pub const DESCRIBE_IO_CHUNK_BYTES: usize = 64 * 1024;

/// 🚨️ Every way `describe_component` can fail, rendered as a plain message for the CLI's stderr.
#[derive(Debug)]
pub struct DescribeError(pub String);

impl std::fmt::Display for DescribeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// 📄 Reads exactly one bounded regular non-symlink artifact in fixed-size chunks.
fn read_artifact(path: &Path, label: &str) -> Result<(Vec<u8>, [u8; 32]), DescribeError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| DescribeError(format!("reading {label} metadata {}: {error}", path.display())))?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
        return Err(DescribeError(format!("{label} {} must be a regular non-symlink file", path.display())));
    }
    if metadata.len() > DESCRIBE_ARTIFACT_MAX_BYTES {
        return Err(DescribeError(format!("{label} {} exceeds {DESCRIBE_ARTIFACT_MAX_BYTES} bytes", path.display())));
    }
    let mut file = File::open(path).map_err(|error| DescribeError(format!("opening {label} {}: {error}", path.display())))?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    let mut hash = semio_framework_hash::Sha256::new();
    let mut chunk = [0_u8; DESCRIBE_IO_CHUNK_BYTES];
    loop {
        let read = file.read(&mut chunk).map_err(|error| DescribeError(format!("reading {label} {}: {error}", path.display())))?;
        if read == 0 {
            break;
        }
        if bytes.len().saturating_add(read) > DESCRIBE_ARTIFACT_MAX_BYTES as usize {
            return Err(DescribeError(format!("{label} {} changed while reading or exceeds {DESCRIBE_ARTIFACT_MAX_BYTES} bytes", path.display())));
        }
        hash.update(&chunk[..read]);
        bytes.extend_from_slice(&chunk[..read]);
    }
    if bytes.len() as u64 != metadata.len() {
        return Err(DescribeError(format!("{label} {} changed while reading", path.display())));
    }
    Ok((bytes, hash.finalize()))
}

fn transaction_path(out_dir: &Path, name: &str, role: &str) -> PathBuf {
    out_dir.join(format!(".{name}.{role}.{}", std::process::id()))
}

fn write_synced_new(path: &Path, bytes: &[u8]) -> Result<(), DescribeError> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path).map_err(|error| DescribeError(format!("creating {}: {error}", path.display())))?;
    file.write_all(bytes).map_err(|error| DescribeError(format!("writing {}: {error}", path.display())))?;
    file.sync_all().map_err(|error| DescribeError(format!("syncing {}: {error}", path.display())))
}

/// 🧩 Publishes the canonical pack/JSON pair as one rollback-safe transaction.
fn write_descriptor_pair_atomic(out_dir: &Path, pack: &[u8], json: &[u8]) -> Result<(), DescribeError> {
    fs::create_dir_all(out_dir).map_err(|error| DescribeError(format!("creating {}: {error}", out_dir.display())))?;
    let metadata = fs::symlink_metadata(out_dir).map_err(|error| DescribeError(format!("reading output directory {}: {error}", out_dir.display())))?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
        return Err(DescribeError(format!("output {} must be a regular non-symlink directory", out_dir.display())));
    }
    let pack_path = out_dir.join("🛂️.descriptor.semio");
    let json_path = out_dir.join("🔣️.json");
    let pack_temp = transaction_path(out_dir, "descriptor", "pack-new");
    let json_temp = transaction_path(out_dir, "descriptor", "json-new");
    let pack_backup = transaction_path(out_dir, "descriptor", "pack-old");
    let json_backup = transaction_path(out_dir, "descriptor", "json-old");
    for path in [&pack_temp, &json_temp, &pack_backup, &json_backup] {
        let _ = fs::remove_file(path);
    }
    if let Err(error) = write_synced_new(&pack_temp, pack).and_then(|_| write_synced_new(&json_temp, json)) {
        let _ = fs::remove_file(&pack_temp);
        let _ = fs::remove_file(&json_temp);
        return Err(error);
    }
    let had_pack = pack_path.exists();
    let had_json = json_path.exists();
    let result = (|| {
        if had_pack {
            fs::rename(&pack_path, &pack_backup).map_err(|error| DescribeError(format!("retiring {}: {error}", pack_path.display())))?;
        }
        if had_json {
            if let Err(error) = fs::rename(&json_path, &json_backup) {
                if had_pack {
                    let _ = fs::rename(&pack_backup, &pack_path);
                }
                return Err(DescribeError(format!("retiring {}: {error}", json_path.display())));
            }
        }
        if let Err(error) = fs::rename(&pack_temp, &pack_path) {
            if had_pack {
                let _ = fs::rename(&pack_backup, &pack_path);
            }
            if had_json {
                let _ = fs::rename(&json_backup, &json_path);
            }
            return Err(DescribeError(format!("publishing {}: {error}", pack_path.display())));
        }
        if let Err(error) = fs::rename(&json_temp, &json_path) {
            let _ = fs::remove_file(&pack_path);
            if had_pack {
                let _ = fs::rename(&pack_backup, &pack_path);
            }
            if had_json {
                let _ = fs::rename(&json_backup, &json_path);
            }
            return Err(DescribeError(format!("publishing {}: {error}", json_path.display())));
        }
        Ok(())
    })();
    for path in [&pack_temp, &json_temp, &pack_backup, &json_backup] {
        let _ = fs::remove_file(path);
    }
    result
}

/// 🐎️ The independent describe oracle: the shipped component bytes, unmodified, under Wasmtime's own component host.
#[cfg(test)]
async fn execute_describe_wasmtime(wasm_bytes: &[u8], source: &Path) -> Result<Vec<u8>, DescribeError> {
    let mut config = wasmtime::Config::new();
    config.wasm_component_model_async(true);
    config.consume_fuel(true);
    let engine = wasmtime::Engine::new(&config).map_err(|error| DescribeError(format!("building wasmtime engine: {error}")))?;
    let mut linker = wasmtime::component::Linker::<DescribeHostState>::new(&engine);
    actor_bindings::Actor::add_to_linker::<DescribeHostState, wasmtime::component::HasSelf<DescribeHostState>>(&mut linker, |state: &mut DescribeHostState| state).map_err(|error| DescribeError(format!("linking `world actor` imports: {error}")))?;
    wasmtime_wasi::p2::add_to_linker_async(&mut linker).map_err(|error| DescribeError(format!("linking wasi preview 2: {error}")))?;
    let component = wasmtime::component::Component::from_binary(&engine, wasm_bytes).map_err(|error| DescribeError(format!("parsing {} as a wasm component: {error}", source.display())))?;
    let mut store = wasmtime::Store::new(&engine, DescribeHostState { wasi_ctx: wasmtime_wasi::WasiCtxBuilder::new().build(), resource_table: wasmtime::component::ResourceTable::new() });
    store.set_fuel(DESCRIBE_FUEL_BUDGET).map_err(|error| DescribeError(format!("setting fuel budget: {error}")))?;
    let bindings = actor_bindings::Actor::instantiate_async(&mut store, &component, &linker).await.map_err(|error| DescribeError(format!("instantiating {}: {error}", source.display())))?;
    use actor_bindings::exports::semio::framework::reactor as wit_reactor;
    let grant = || wit_reactor::RetainedGrant { maximum_items: 1 << 20, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 64 };
    let (fuel, deadline_us) = (1u64 << 24, 1u64 << 52);
    let budget = wit_reactor::ActorContextBudget { input: wit_reactor::RetainedTurnInput { operation: 1, generation: 1, epoch: 1, work: wit_reactor::OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: deadline_us, fuel }, grant: grant() }, retained_policy: grant(), fuel, deadline_us, cancelled: false };
    store
        .run_concurrent(async |accessor| {
            bindings.semio_framework_reactor().call_stage_actor_context_budget(accessor, budget).await?;
            bindings.semio_framework_describe().call_describe(accessor).await
        })
        .await
        .map_err(|error| DescribeError(format!("calling describe() on {}: {error}", source.display())))?
        .map_err(|error| DescribeError(format!("calling describe() on {}: {error}", source.display())))
}

async fn execute_describe_owned(wasm_bytes: &[u8], source: &Path) -> Result<(Vec<u8>, OwnedRuntime, OwnedCompiledGuest), DescribeError> {
    let started = std::time::Instant::now();
    eprintln!("[describe] owned phase=compile bytes={} elapsed_ms=0", wasm_bytes.len());
    let runtime = OwnedRuntime::new(semio_framework_job::default_now_us);
    let compiled = runtime.compile_component(wasm_bytes).map_err(|error| DescribeError(format!("compiling {} with the owned interpreter: {error}", source.display())))?;
    eprintln!("[describe] owned phase=execute fuel=0 elapsed_ms={}", started.elapsed().as_millis());
    let (descriptor, compiled) = runtime
        .describe_with_codec_origin_observed(
            &compiled,
            describe_budget(),
            |fuel, elapsed| eprintln!("[describe] owned phase=execute fuel={fuel} elapsed_ms={}", elapsed.as_millis()),
        )
        .await
        .map_err(|error| DescribeError(format!("calling owned describe() on {}: {error}", source.display())))?;
    Ok((descriptor, runtime, compiled))
}

/// 🪪️ One app's kind-identity projection: its surface id, the artifact its `io` presents (`ArtifactPresentation.id` and
/// `io.artifact_schema`), and the `(id, schema)` of every ArtifactKindSpec it or its plugin declares.
pub struct KindIdentityApp<'a> {
    pub app_id: &'a str,
    pub presented_kind: &'a str,
    pub presented_schema: &'a str,
    pub declared: Vec<(&'a str, &'a str)>,
}

/// 🪪️ The static kind-identity law: an app whose `io` presents a document artifact declares that kind with the ONE schema
/// its `io.artifact_schema` names — the identity the hub's codec rows, document-open targets and genesis, the MCP
/// workspace store and host-media contributions all key on (ticket 26/09/23 W4: nine packages carried a distinct
/// "media schema", owned no codec, and the trusted catalog refused them). An app presenting no artifact is not judged.
pub fn kind_identity_faults(apps: &[KindIdentityApp<'_>]) -> Vec<String> {
    apps.iter()
        .filter(|app| !app.presented_kind.is_empty())
        .filter_map(|app| match app.declared.iter().find(|(kind, _)| *kind == app.presented_kind) {
            None => Some(format!("{}: io presents artifact kind {:?} that no ArtifactKindSpec declares", app.app_id, app.presented_kind)),
            Some((_, schema)) if *schema != app.presented_schema => Some(format!("{}: artifact kind {:?} declares schema {schema:?}, its io names {:?}", app.app_id, app.presented_kind, app.presented_schema)),
            Some(_) => None,
        })
        .collect()
}

/// 🪪️ [`KindIdentityApp`] rows of one described package — each app's own specs followed by the plugin-level ones.
pub fn descriptor_kind_identity_apps(descriptor: &PackageDescriptor) -> Vec<KindIdentityApp<'_>> {
    let manifest = &descriptor.manifest;
    manifest
        .apps
        .iter()
        .map(|app| KindIdentityApp {
            app_id: &app.id,
            presented_kind: &app.io.artifact.id,
            presented_schema: &app.io.artifact_schema,
            declared: app.artifact_kinds.iter().chain(manifest.artifact_kinds.iter()).map(|kind| (kind.id.as_str(), kind.schema.as_str())).chain(manifest.hosted_artifact_kinds.iter().map(|kind| (kind.id.as_str(), kind.schema.as_str()))).collect(),
        })
        .collect()
}

/// 🗂️ Every `(kind, schema)` one described package declares — plugin-level specs first, then each app's, deduplicated
/// by kind id in declaration order (the same union the trusted-catalog publish asks the component about).
pub fn declared_artifact_kind_pairs(descriptor: &PackageDescriptor) -> Vec<(String, String)> {
    let manifest = &descriptor.manifest;
    let mut pairs: Vec<(String, String)> = Vec::new();
    for kind in manifest.artifact_kinds.iter().chain(manifest.apps.iter().flat_map(|app| app.artifact_kinds.iter())) {
        if !pairs.iter().any(|(id, _)| *id == kind.id) {
            pairs.push((kind.id.clone(), kind.schema.clone()));
        }
    }
    pairs
}

/// 🧬️ Whether the compiled component owns a codec for at least one of `pairs` — the `codec.pack-schema-hash` probe
/// [`component_codec_rows`] asks, on the instance `describe` already compiled, stopping at the first owned kind (one
/// throwaway instance for almost every package; a full census of a large bundle would cost minutes per describe).
/// Unowned kinds are expected (inputs, companions); the faults of every kind probed before the first owned one are
/// returned so a refusal names them.
async fn first_owned_codec(runtime: &OwnedRuntime, compiled: &OwnedCompiledGuest, pairs: &[(String, String)]) -> Result<(), Vec<String>> {
    let budget = describe_budget();
    let mut faults = Vec::new();
    for (kind, schema) in pairs {
        match observe_codec_hash(runtime, compiled, schema, budget).await {
            Ok(hash) if hash != [0; 32] => return Ok(()),
            Ok(_) => faults.push(format!("{kind}={schema}: no structural record specification")),
            Err(TurnFault::Guest(fault)) if fault.message == UNOWNED_ARTIFACT_CODEC_SCHEMA => faults.push(format!("{kind}={schema}: unowned")),
            Err(error) => faults.push(format!("{kind}={schema}: {error}")),
        }
    }
    Err(faults)
}

async fn observe_codec_hash(runtime: &OwnedRuntime, compiled: &OwnedCompiledGuest, schema: &str, budget: semio_framework_kernel_identity::Budget) -> Result<[u8; 32], TurnFault> {
    eprintln!("[describe] owned phase=codec schema={schema:?} fuel=0 elapsed_ms=0");
    runtime.codec_pack_schema_hash_observed(compiled, schema, budget, |fuel, elapsed| {
        eprintln!("[describe] owned phase=codec schema={schema:?} fuel={fuel} elapsed_ms={}", elapsed.as_millis());
    }, &GuestCallCancellation::default()).await
}

/// 📦️ The pack bytes of a descriptor: its canonical value through the wire value encoder.
pub fn descriptor_pack(value: &CanonicalDescriptorValue) -> Vec<u8> {
    store::pack_rt::encode_wire_value(value.value())
}

/// 🛂️ Instantiates `wasm_path` once (fuel-capped, `pure`-only imports), calls its `describe()`
/// export and writes its canonical semantic pair under `out_dir` — only after the kind-identity law
/// and the codec census pass on the same compiled component ([`kind_identity_faults`],
/// [`first_owned_codec`]). A guest never binds byte identity, so a `describe()` answer that carries
/// `hashes` is refused. Returns the semantic descriptor and its pack bytes.
///
/// 🛡️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (registrar): refuse to write a descriptor whose
/// assembly failed. `plugin_manifest()` mints a `pluginId: "assembly-failed"` stub when
/// `PLUGIN_ASSEMBLY_ERROR` is set, carrying the real error in `label` — a shape that looks like a
/// descriptor, passes JSON parsing, and feeds the generated registry catalog with fabricated
/// contributions. Three were committed this session by packets that emitted and then stalled
/// before verifying: the "never commit a placeholder" rule held only while an agent reached its
/// verification step, and enforced nothing when it did not. Failing at the writer makes the
/// invalid state unrepresentable instead of relying on every caller to remember.
pub async fn describe_component(wasm_path: &Path, out_dir: &Path) -> Result<(PackageDescriptor, Vec<u8>), DescribeError> {
    describe_model_component(wasm_path, out_dir, false).await
}

async fn describe_model_component(wasm_path: &Path, out_dir: &Path, prepare_actor: bool) -> Result<(PackageDescriptor, Vec<u8>), DescribeError> {
    let (wasm_bytes, component_sha256) = read_artifact(wasm_path, "component")?;
    let (descriptor_bytes, runtime, mut compiled) = execute_describe_owned(&wasm_bytes, wasm_path).await?;

    let decoded = store::pack_rt::decode_wire_value(&descriptor_bytes).map_err(|error| DescribeError(format!("decoding describe() output as a pack: {error}")))?;
    let descriptor: PackageDescriptor = semio_framework_value::FromValue::from_value(decoded).map_err(|error| DescribeError(format!("decoding describe() output as a PackageDescriptor: {error}")))?;

    let final_value = semio_framework_value::ToValue::to_value(&descriptor);
    let final_json = CanonicalDescriptorValue::catalog_json(&final_value);
    let final_bytes = descriptor_pack(&CanonicalDescriptorValue::new(final_value));

    if descriptor.manifest.plugin_id == ASSEMBLY_FAILED_PLUGIN_ID {
        return Err(DescribeError(format!("refusing to write a placeholder descriptor for {}: plugin assembly failed — {}", wasm_path.display(), descriptor.manifest.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En))));
    }
    let identity_faults = kind_identity_faults(&descriptor_kind_identity_apps(&descriptor));
    if !identity_faults.is_empty() {
        return Err(DescribeError(format!("refusing to write the descriptor of {}: {}", wasm_path.display(), identity_faults.join("; "))));
    }
    descriptor.manifest.validate_action_sets().map_err(|fault| DescribeError(format!("refusing to write the descriptor of {}: {fault}", wasm_path.display())))?;
    let pairs = declared_artifact_kind_pairs(&descriptor);
    if !pairs.is_empty() {
        if let Err(faults) = first_owned_codec(&runtime, &compiled, &pairs).await {
            return Err(DescribeError(format!("refusing to write the descriptor of {}: none of its {} declared artifact kinds is owned by an app of the bundle, so no hub can create or open its documents ({})", wasm_path.display(), pairs.len(), faults.join("; "))));
        }
    }
    write_descriptor_pair_atomic(out_dir, &final_bytes, final_json.as_bytes())?;
    if prepare_actor {
        write_prepared_actor(&mut compiled, component_sha256, out_dir)?;
    }

    Ok((descriptor, final_bytes))
}

fn write_prepared_actor(compiled: &mut OwnedCompiledGuest, component_sha256: [u8; 32], out_dir: &Path) -> Result<(), DescribeError> {
    const IMAGE: &str = "📦️actor.semio";
    const MAXIMUM_BYTES: usize = 512 * 1024 * 1024;
    let began = std::time::Instant::now();
    let deadline = std::time::Duration::from_millis(u64::from(DESCRIBE_DEADLINE_MS));
    let mut next_report = 0;
    let prepared = compiled.prepare_actor(DESCRIBE_FUEL_BUDGET, |fuel| {
        if fuel >= next_report {
            eprintln!("[describe] owned phase=prepare fuel={fuel} elapsed_ms={}", began.elapsed().as_millis());
            next_report = fuel + 25_000_000;
        }
        began.elapsed() < deadline
    }).map_err(|error| DescribeError(error.to_string()))?;
    if !prepared {
        return Ok(());
    }
    let temporary = transaction_path(out_dir, IMAGE, "prepare");
    let result = (|| {
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|error| DescribeError(error.to_string()))?;
        compiled.write_actor_preparation(component_sha256, MAXIMUM_BYTES, |bytes| {
            if began.elapsed() >= deadline {
                return Err(std::io::Error::other("actor image publication deadline exceeded"));
            }
            file.write_all(bytes)
        }).map_err(|error| DescribeError(error.to_string()))?;
        file.sync_all().map_err(|error| DescribeError(error.to_string()))?;
        drop(file);
        fs::rename(&temporary, out_dir.join(IMAGE)).map_err(|error| DescribeError(error.to_string()))
    })();
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}
//#endregion 🔖️Describe

//#region 🔖️Cli
/// 🧬️ One document kind a built component answers `world actor`'s `codec` interface for.
pub struct ComponentCodecRow {
    pub artifact_kind: String,
    pub artifact_schema: String,
    pub pack_schema_hash: String,
}

/// 🪪️ The exact guest fault `plugin_artifact_codec` (`🔌️plugin/🦀️.rs`) answers when no app of the bundle
/// owns a document schema: a kind a package DECLARES (an input it reads, a companion it lists) without owning its
/// codec. The emitter reports such a kind as unowned instead of failing, because the codec belongs to another package.
pub const UNOWNED_ARTIFACT_CODEC_SCHEMA: &str = "artifact codec schema is owned by no app of this bundle";

/// 🧾️ A component's answer for every requested kind: the fingerprint of each kind one of its apps owns, and the
/// declared kinds it owns no codec for.
pub struct ComponentCodecRows {
    pub owned: Vec<ComponentCodecRow>,
    pub unowned: Vec<(String, String)>,
}

/// 🧬️ Asks a built component itself for each document kind's structural snapshot fingerprint, so a
/// catalog builder never has to transcribe a plugin's pack record specification by hand. The answer
/// comes out of the same hash-identified component bytes the caller is about to publish, through
/// `codec.pack-schema-hash` on a throwaway instance.
///
/// `pairs` are `<artifact-kind>=<document-schema>` as the package's own compiled descriptor spells
/// them (`ArtifactKindSpec { id, schema }`). The component is asked by SCHEMA — the primary key
/// `plugin_artifact_codec` resolves on, and the exact key the hub's own
/// `VerifiedTrustedCatalog` pin (`codec_pack_schema_hash(&compiled, &expected.artifact_schema, …)`)
/// uses — so this probe walks the identical guest path the server will, and a package that answers
/// here is a package the server can pin. The kind travels in the row as the catalog's own kind id.
///
/// A kind the bundle owns no app for is answered as UNOWNED ([`UNOWNED_ARTIFACT_CODEC_SCHEMA`]), never silently omitted;
/// every other fault is an error.
pub async fn component_codec_rows(wasm_path: &Path, pairs: &[(String, String)]) -> Result<ComponentCodecRows, DescribeError> {
    let (wasm_bytes, _) = read_artifact(wasm_path, "raw component")?;
    let runtime = OwnedRuntime::new(semio_framework_job::default_now_us);
    let compiled = runtime.compile_component(&wasm_bytes).map_err(|error| DescribeError(format!("compiling {} with the owned interpreter: {error}", wasm_path.display())))?;
    let budget = describe_budget();
    let mut rows = ComponentCodecRows { owned: Vec::with_capacity(pairs.len()), unowned: Vec::new() };
    for (kind, schema) in pairs {
        if kind.is_empty() || schema.is_empty() || kind.len() > 256 || schema.len() > 256 {
            return Err(DescribeError("component codec pair is not a bounded kind and schema".to_string()));
        }
        let hash = match observe_codec_hash(&runtime, &compiled, schema, budget).await {
            Ok(hash) => hash,
            Err(TurnFault::Guest(fault)) if fault.message == UNOWNED_ARTIFACT_CODEC_SCHEMA => {
                rows.unowned.push((kind.clone(), schema.clone()));
                continue;
            }
            Err(error) => return Err(DescribeError(format!("codec.pack-schema-hash({schema}) on {}: {error}", wasm_path.display()))),
        };
        if hash == [0; 32] {
            return Err(DescribeError(format!("document schema {schema} has no structural record specification")));
        }
        rows.owned.push(ComponentCodecRow { artifact_kind: kind.clone(), artifact_schema: schema.clone(), pack_schema_hash: semio_framework_hash::hex_lower(&hash) });
    }
    Ok(rows)
}

/// ⌨️ Handles `capabilities`, `describe <component.wasm> --out <dir>`, and
/// `codecs <component.wasm> --kinds <kind=schema,…> --out <file.json>`.
/// Returns 0 on success, 1 on failure, or 2 for invalid usage.
pub async fn run(args: Vec<String>) -> i32 {
    let mut rest = args.into_iter();
    match rest.next().as_deref() {
        Some("capabilities") if rest.next().is_none() => {
            println!("{}", r#"{"version":1,"prepareActor":true}"#);
            0
        }
        Some("capabilities") => {
            eprintln!("usage: semio-plugin-describe capabilities");
            2
        }
        Some("describe") => run_describe(rest.collect()).await,
        Some("codecs") => run_codecs(rest.collect()).await,
        Some(other) => {
            eprintln!("semio-plugin-describe: unknown command {other:?} (expected \"capabilities\", \"describe\", or \"codecs\")");
            2
        }
        None => {
            eprintln!("usage: semio-plugin-describe capabilities | describe <component.wasm> --out <dir> | codecs <component.wasm> --kinds <kind=schema,…> --out <file.json>");
            2
        }
    }
}

async fn run_codecs(args: Vec<String>) -> i32 {
    let mut wasm_path: Option<PathBuf> = None;
    let mut kinds: Vec<(String, String)> = Vec::new();
    let mut out_path: Option<PathBuf> = None;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--kinds" => {
                kinds = iter
                    .next()
                    .map(|value| {
                        value
                            .split(',')
                            .filter(|part| !part.is_empty())
                            .map(|part| part.split_once('=').map(|(kind, schema)| (kind.to_string(), schema.to_string())).unwrap_or_else(|| (part.to_string(), part.to_string())))
                            .collect()
                    })
                    .unwrap_or_default();
            }
            "--out" => out_path = iter.next().map(PathBuf::from),
            _ if wasm_path.is_none() => wasm_path = Some(PathBuf::from(arg)),
            other => {
                eprintln!("semio-plugin-describe codecs: unexpected argument {other:?}");
                return 2;
            }
        }
    }
    let (Some(wasm_path), Some(out_path)) = (wasm_path, out_path) else {
        eprintln!("usage: semio-plugin-describe codecs <component.wasm> --kinds <kind=schema,…> --out <file.json>");
        return 2;
    };
    if kinds.is_empty() {
        eprintln!("semio-plugin-describe codecs: --kinds must name at least one <kind>=<schema> pair");
        return 2;
    }
    match component_codec_rows(&wasm_path, &kinds).await {
        Ok(rows) => {
            let body = rows
                .owned
                .iter()
                .map(|row| format!("{{\"artifactKind\":\"{}\",\"artifactSchema\":\"{}\",\"packSchemaHash\":\"{}\"}}", row.artifact_kind, row.artifact_schema, row.pack_schema_hash))
                .collect::<Vec<_>>()
                .join(",");
            let unowned = rows.unowned.iter().map(|(kind, schema)| format!("{{\"artifactKind\":\"{kind}\",\"artifactSchema\":\"{schema}\"}}")).collect::<Vec<_>>().join(",");
            let document = format!("{{\"schema\":\"semio.plugin.component-codec-rows/v1\",\"rows\":[{body}],\"unowned\":[{unowned}]}}\n");
            if let Some(parent) = out_path.parent() {
                if let Err(error) = fs::create_dir_all(parent) {
                    eprintln!("semio-plugin-describe codecs: creating {}: {error}", parent.display());
                    return 1;
                }
            }
            match fs::write(&out_path, document.as_bytes()) {
                Ok(()) => {
                    println!("codecs {} -> {} ({} rows, {} unowned)", wasm_path.display(), out_path.display(), rows.owned.len(), rows.unowned.len());
                    0
                }
                Err(error) => {
                    eprintln!("semio-plugin-describe codecs: writing {}: {error}", out_path.display());
                    1
                }
            }
        }
        Err(error) => {
            eprintln!("semio-plugin-describe codecs: {error}");
            1
        }
    }
}

async fn run_describe(args: Vec<String>) -> i32 {
    let mut wasm_path: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut prepare_actor = false;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => out_dir = iter.next().map(PathBuf::from),
            "--prepare-actor" => prepare_actor = true,
            _ if wasm_path.is_none() => wasm_path = Some(PathBuf::from(arg)),
            other => {
                eprintln!("semio-plugin-describe describe: unexpected argument {other:?}");
                return 2;
            }
        }
    }
    let (Some(wasm_path), Some(out_dir)) = (wasm_path, out_dir) else {
        eprintln!("usage: semio-plugin-describe describe <component.wasm> --out <dir>");
        return 2;
    };
    match describe_model_component(&wasm_path, &out_dir, prepare_actor).await {
        Ok((descriptor, pack)) => {
            println!("described {} ({:?}, role={:?}) -> {}/🛂️.descriptor.semio + 🔣️.json (semantic_descriptor_sha256={})", wasm_path.display(), descriptor.manifest.plugin_id, descriptor.role, out_dir.display(), semio_framework_hash::sha256_hex(&pack));
            0
        }
        Err(error) => {
            eprintln!("semio-plugin-describe describe: {error}");
            1
        }
    }
}
//#endregion 🔖️Cli

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
