"""📦 Connect typed download custody to the funded reactor and job guest."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-guest-dec13"
packed = generated / "wgpu-typed-download-custody-dec13.zip"
capture = generated / "wgpu-mounted-draw-scene-identity-batched-dec13-typed-download-guest-dependencies-peer.zip"
root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
parent_hash = "d9eaf1d3dcce798e95b328260cb97d1a4c9dbc3ecfdd48b100df9c4168476453"

def digest(data):
    return sha256(data).hexdigest()

def one(text, previous, updated):
    assert text.count(previous) == 1, previous
    return text.replace(previous, updated, 1)

assert digest(packed.read_bytes()) == parent_hash
with ZipFile(packed) as source, ZipFile(capture) as peer:
    final = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    final["id"] = name
    final["parent"] = {"name": packed.name, "sha256": parent_hash}
    staged = {}
    unified = []

    def edit(relative, transform):
        path = root + relative
        peer_hash = guard["effective"][path]["sha256"]
        if path in final["bases"]:
            assert final["bases"][path] == peer_hash
            before = source.read("tree/" + path)
            assert digest(before) == final["outputs"][path]
        else:
            before = peer.read("peer/" + peer_hash)
            assert digest(before) == peer_hash
        previous = before.decode()
        updated = transform(previous)
        assert updated != previous
        staged[path] = updated.encode()
        final["bases"][path] = peer_hash
        final["outputs"][path] = digest(staged[path])
        unified.extend(difflib.unified_diff(previous.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path))

    def actor_trait(text):
        marker = "    async fn take_segmented_download_chunk("
        return one(text, marker, """    /// 📥 Reads one paid chunk from the exact published typed result.
    fn take_typed_download_chunk(&mut self, _origin: TypedDownloadToken, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<TypedDownloadRead, semio_framework_job::OriginalTurnFailure> {
        Ok(TypedDownloadRead::Unknown)
    }

    /// 🧺 Enrolls the exact unread output in funded maintenance.
    fn retire_typed_download(&mut self, _origin: TypedDownloadToken, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<TypedDownloadRetirement, semio_framework_job::OriginalTurnFailure> {
        Ok(TypedDownloadRetirement::Unknown)
    }

""" + marker)

    edit("⚛️reactor/🔌️app/🦀️.rs", lambda text: one(
        actor_trait(text),
        "use semio_plugin_job::TypedOperationResultToken;",
        "pub use semio_plugin_decl_media::{TypedDownloadRead, TypedDownloadRetirement, TypedDownloadToken};\nuse semio_plugin_job::TypedOperationResultToken;",
    ))

    def app_forward(text):
        marker = "    async fn take_segmented_download_chunk("
        text = one(text, marker, """    fn take_typed_download_chunk(&mut self, origin: semio_plugin_decl_media::TypedDownloadToken, cx: &mut StepContext<'_>) -> Result<semio_plugin_decl_media::TypedDownloadRead, OriginalTurnFailure> {
        self.media.take_typed_download_chunk(origin, cx)
    }

    fn retire_typed_download(&mut self, origin: semio_plugin_decl_media::TypedDownloadToken, cx: &mut StepContext<'_>) -> Result<semio_plugin_decl_media::TypedDownloadRetirement, OriginalTurnFailure> {
        self.media.retire_typed_download(origin, cx)
    }

""" + marker)
        return one(text,
            "    fn mounted_deferred_retirement_pending(&self,instance_id:u32)->bool{self.tools.live_runtime_instance_id==Some(instance_id)&&A::mounted_deferred_retirement_pending(instance_id)}",
            """    fn mounted_deferred_retirement_pending(&self, instance_id: u32) -> bool {
        self.tools.live_runtime_instance_id == Some(instance_id)
            && (!self.media.segmented_closures.is_empty() || A::mounted_deferred_retirement_pending(instance_id))
    }""")
    edit("🧵️instance/🔌️plugin-app-impl/🦀️.rs", app_forward)

    def runtime_ops(text):
        marker = "/// 🧵️ Takes one already-produced bounded action-download chunk"
        return one(text, marker, """/// 📥 Delivers a paid chunk or enrolls the exhausted typed owner in deferred retirement.
pub fn plugin_read_typed_download<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    origin: semio_plugin_decl_media::TypedDownloadToken,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<semio_plugin_decl_media::TypedDownloadRead, semio_framework_job::OriginalTurnFailure> {
    use semio_plugin_decl_media::TypedDownloadRead;
    let cell = runtime_instance_cell(runtime, origin.receiver)?;
    let mut instance = cell.host_instance().ok_or_else(|| plugin_internal_fault("typed download original instance is busy or poisoned"))?;
    let outcome = instance.app.take_typed_download_chunk(origin, cx)?;
    if matches!(outcome, TypedDownloadRead::Complete) {
        cell.maintenance_starved.store(false, std::sync::atomic::Ordering::Relaxed);
        cell.deferred_retirement.observe(true, true);
    }
    Ok(outcome)
}

/// 🧺 Transfers the exact typed output to the live original maintenance owner.
pub fn plugin_retire_typed_download<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    origin: semio_plugin_decl_media::TypedDownloadToken,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<semio_plugin_decl_media::TypedDownloadRetirement, semio_framework_job::OriginalTurnFailure> {
    use semio_plugin_decl_media::TypedDownloadRetirement;
    let cell = runtime_instance_cell(runtime, origin.receiver)?;
    let mut instance = cell.host_instance().ok_or_else(|| plugin_internal_fault("typed download original instance is busy or poisoned"))?;
    let outcome = instance.app.retire_typed_download(origin, cx)?;
    if outcome == TypedDownloadRetirement::Accepted {
        cell.maintenance_starved.store(false, std::sync::atomic::Ordering::Relaxed);
        cell.deferred_retirement.observe(true, true);
    }
    Ok(outcome)
}

""" + marker)
    edit("⚛️reactor/🏃️runtime/🧰️ops/🎞️media/🦀️.rs", runtime_ops)
    edit("🦀️.rs", lambda text: one(text,
        "plugin_take_media_export_chunk, plugin_take_segmented_download_chunk,",
        "plugin_take_media_export_chunk, plugin_take_segmented_download_chunk, plugin_read_typed_download, plugin_retire_typed_download,"))

    def wit_jobs(text):
        text = one(text, "  use types.{plugin-error};", "  use types.{plugin-error};\n  use effects.{typed-operation-result-token};")
        marker = "  /// 🧵 Takes one sealed operation-owned download segment."
        return one(text, marker, """  /// 🧺 Accepted moves ownership to paid live maintenance. Pending keeps it resident.
  enum typed-download-retirement { accepted, pending, unknown }
  variant typed-download-read { chunk(list<u8>), complete, pending, unknown }
  record typed-download-retire-call {
    input: retained-turn-input,
    spent: retained-progress,
    work-units-spent: u64,
    outcome: typed-download-retirement,
    refusal: option<actor-call-failure>,
  }
  record typed-download-read-call {
    input: retained-turn-input,
    spent: retained-progress,
    work-units-spent: u64,
    outcome: typed-download-read,
    refusal: option<actor-call-failure>,
  }
  read-typed-download: async func(origin: typed-operation-result-token) -> typed-download-read-call;
  retire-typed-download: async func(origin: typed-operation-result-token) -> typed-download-retire-call;
""" + marker)
    edit("🧬️schema/📜️jobs.wit", wit_jobs)

    def abi_export(text):
        marker = "pub fn close_jobs_wit("
        additions = (ticket / "typed-download-funded-job-exports-dec13.rs").read_text()
        return one(text, marker, additions + "\n" + marker)
    edit("⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs", abi_export)

    def guest_macro(text):
        marker = "            async fn take_segmented_download_chunk("
        return one(text, marker, """            async fn read_typed_download(origin: $crate::component::wasip2::semio::framework::effects::TypedOperationResultToken) -> $crate::component::wasip2::exports::semio::framework::jobs::TypedDownloadReadCall {
                let _call = $crate::guest_fault::enter("jobs.read-typed-download");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $runtime.with(|runtime| $crate::reactor::original_actor_context::exports::read_typed_download_wit(runtime, origin, budget))
            }

            async fn retire_typed_download(origin: $crate::component::wasip2::semio::framework::effects::TypedOperationResultToken) -> $crate::component::wasip2::exports::semio::framework::jobs::TypedDownloadRetireCall {
                let _call = $crate::guest_fault::enter("jobs.retire-typed-download");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $runtime.with(|runtime| $crate::reactor::original_actor_context::exports::retire_typed_download_wit(runtime, origin, budget))
            }

""" + marker)
    edit("📣️macros/⚛️wp4-reactor/🦀️.rs", guest_macro)

    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = staged[part] if part in staged else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "typed-download-funded-guest-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(unified)
print(digest(result.read_bytes()), len(final["outputs"]))
