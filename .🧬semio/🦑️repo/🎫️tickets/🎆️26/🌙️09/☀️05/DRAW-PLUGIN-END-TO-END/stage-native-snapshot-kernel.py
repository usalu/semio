from pathlib import Path
import re
import subprocess
import difflib
import os

ticket = Path(__file__).resolve().parent
modules = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
target = modules / "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu"
client = target / "🧊️renderer/📦️kernel-runtime/📬️kernel-replay-client/🦀️.rs"
manifest = target / "🏊️kernel-pool/📦️packages/🦀️rust/Cargo.toml"
store_manifest = modules / "🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust"
staged = {}

def put(path, original, changed):
    assert len(str(path.resolve()).encode("utf-16-le")) // 2 <= 256, path
    assert path not in staged
    staged[path] = (original, changed)

source_files = {
    "scope": "🗺️scope.rs",
    "folder": "📂️folder.rs",
    "route": "📬️route.rs",
    "actor": "🪪️actor.rs",
    "kernel-adapter": "🔁️kernel.rs",
}
declarations = []
for name, path in source_files.items():
    relative = Path("🖼️snapshot-raster") / path
    output = client.parent / relative
    assert not output.exists()
    module = "native_snapshot_" + name.replace("-", "_")
    declarations.append(f'#[path = "{relative.as_posix()}"]\nmod {module};\n')
    put(output, "", (ticket / f"native-snapshot-{name}.rs").read_text())
declarations.append("pub use native_snapshot_scope::Root as NativeSnapshotRoot;\n")
for name, filename in (("raster_archive", "📦️archive.rs"), ("kernel_adapter", "📥️archive-io.rs"), ("kernel_drive", "🚚️archive-drive.rs")):
    relative = Path("🖼️snapshot-raster") / filename
    output = client.parent / relative
    assert not output.exists()
    declarations.append(f'#[path = "{relative.as_posix()}"]\nmod native_portable_{name};\n')
    put(output, "", (ticket / f"native-portable-{name.replace('_', '-')}.rs").read_text())
declarations.append("""pub use native_portable_kernel_adapter::NativeArchiveTransfer;
pub use native_portable_kernel_drive::NativeArchiveContinuation;
pub use native_portable_raster_archive::{decode_roster as decode_native_portable_archive_roster, extent as native_portable_archive_extent, write as write_native_portable_archive};
""")


original = client.read_text()
source = original
def replace_once(before, after):
    global source
    assert source.count(before) == 1, before
    source = source.replace(before, after)

replace_once("use super::*;\n", "use super::*;\n\n" + "".join(declarations))
replace_once("    close_submissions: Arc<KernelCloseSubmissionRegistry>,",
    "    close_submissions: Arc<KernelCloseSubmissionRegistry>,\n"
    "    native_snapshot_actors: Arc<std::sync::Mutex<native_snapshot_actor::NativeSnapshotActors>>,")
replace_once("close_submissions: Arc::new(KernelCloseSubmissionRegistry::new()) }",
    "close_submissions: Arc::new(KernelCloseSubmissionRegistry::new()), native_snapshot_actors: Arc::default() }")
a = 'match self.submit(KernelRequest::CreateApp { owner, purpose }).await {\n            KernelOutcome::Created(result) => result,'
replace_once(a, a.replace("=> result,", """=> {
                let instance = result?;
                self.native_snapshot_actors.lock().map_err(|_| "native snapshot actor registry is unavailable".to_string())?
                    .open(instance).map_err(|error| error.to_string())?;
                Ok(instance)
            },"""))
prefix = "        reservation.commit()?;\n        let handle = KernelCloseHandle { owner };"
app = source.index("    pub fn begin_destroy_app")
realm = source.index("    pub fn begin_close_realm")
end = source.index("    pub fn destroy_app", realm)
def prepare_close(segment, retirement):
    assert segment.count(prefix) == 1
    return segment.replace(prefix, prefix.replace("        let handle", retirement + "\n        let handle"))
source = source[:app] + prepare_close(source[app:realm],
    '''        self.native_snapshot_actors.lock().map_err(|_| "native snapshot actor registry is unavailable".to_string())?
            .retire_instance(instance).map_err(|error| error.to_string())?;''') + prepare_close(source[realm:end],
    '''        *self.native_snapshot_actors.lock().map_err(|_| "native snapshot actor registry is unavailable".to_string())? = Default::default();''') + source[end:]

for item in ("exchange_commands", "exchange_original_media", "advance_retained"):
    start = source.index(f"    pub async fn {item}(")
    next_fn = source.index("\n    }", start)
    segment = source[start:next_fn]
    outcome = "KernelOutcome::Exchanged(result) => result,"
    assert segment.count(outcome) == 1
    source = source[:start] + segment.replace(outcome,
        "KernelOutcome::Exchanged(result) => self.settle_native_snapshot_effects(instance, result?).await,") + source[next_fn:]

a = '    pub async fn exchange_events(&self, instance: u32, events: Vec<Event>) -> Result<ExchangeOutcome, ProgramFault> {'
b = a + """
        let outcome = self.exchange_events_on_actor(instance, events).await?;
        self.settle_native_snapshot_effects(instance, outcome).await
    }

    async fn exchange_events_on_actor(&self, instance: u32, events: Vec<Event>) -> Result<ExchangeOutcome, ProgramFault> {"""
replace_once(a, b)
put(client, original, source)

original = manifest.read_text()
a = 'semio-framework-async = { workspace = true, features = ["entrypoint"] }\n'
assert original.count(a) == 1
store_path = Path(os.path.relpath(store_manifest, manifest.parent)).as_posix()
source = original.replace(a, a + f'semio-framework-async-sync = {{ workspace = true }}\nsemio-framework-value = {{ workspace = true }}\nsemio-os-store-sync-native = {{ path = "{store_path}" }}\n')
put(manifest, original, source)

facade = target / "🧠️kernel-runtime/🦀️.rs"
original = facade.read_text()
anchor = "pub use semio_renderer_wgpu_kernel_pool::KernelClient;"
assert original.count(anchor) == 1
put(facade, original, original.replace(anchor, "pub use semio_renderer_wgpu_kernel_pool::{KernelClient, NativeSnapshotRoot};"))

package = "semio-renderer-wgpu-kernel-pool"
dependencies = ("semio-framework-async-sync", "semio-framework-value", "semio-os-store-sync-native")
files = subprocess.check_output(["rg", "-l", f'name = "{package}"', "-g", "Cargo.lock", "."], text=True)
for path in map(Path, files.splitlines()):
    original = path.read_text()
    for dependency in dependencies:
        assert f'name = "{dependency}"' in original, (path, dependency)
    package_block = re.compile(r'(?m)^name = "' + package + r'"\n[^\[]+dependencies = \[\n([^\]]*)\]')
    match, = package_block.finditer(original)
    lines = match[1].splitlines(keepends=True)
    for dependency in dependencies:
        row = f' "{dependency}",\n'
        if row not in lines:
            lines.append(row)
    changed = original[:match.start(1)] + "".join(sorted(lines)) + original[match.end(1):]
    if changed != original:
        put(path, original, changed)

patch = ""
for path, (original, source) in staged.items():
    patch += "".join(difflib.unified_diff(original.splitlines(keepends=True), source.splitlines(keepends=True),
        fromfile=f"a/{path}", tofile=f"b/{path}"))
(ticket / "native-snapshot-kernel.DRAFT.patch").write_text(patch)
print(f"{len(staged)} staged native kernel paths")
