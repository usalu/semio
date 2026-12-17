from pathlib import Path
from difflib import unified_diff
import runpy
import re
import subprocess

ticket = Path(__file__).resolve().parent
result = runpy.run_path(str(ticket / "stage-native-media-folder.py"))
updates = result["updates"]
picker = result["picker"]
entry = result["bridge"] / "🌉️program-bridge-entry/🦀️.rs"

def edit(path, old, new):
    original, source = updates[path]
    assert source.count(old) == 1, (path, old)
    updates[path] = (original, source.replace(old, new))

edit(picker,
"""                    let reply=native_blob_worker::handle(semio_renderer_wgpu_host_base::renderer_worker_pool(),store,publication,owner,effect,cancel.clone()).await?;
                    if cancel.is_cancelled_now() || program.read_app_document_identity(instance).await.map_err(|error|error.to_string())?!=identity{return Err("original-media.stale-document".to_owned())}
                    Ok(Some(reply))""",
"""                    let reply=native_blob_worker::handle(semio_renderer_wgpu_host_base::renderer_worker_pool(),store.clone(),publication.clone(),owner.clone(),effect,cancel.clone()).await?;
                    if cancel.is_cancelled_now() || program.read_app_document_identity(instance).await.map_err(|error|error.to_string())?!=identity{return Err("original-media.stale-document".to_owned())}
                    let completed = {
                        let held = publication.lock().map_err(|_| "original-media.native-blob-state-unavailable".to_owned())?;
                        match held.as_ref() {
                            Some(state) => state.durable_reference(&owner, &|_| !cancel.is_cancelled_now(), &|| cancel.is_cancelled_now()).map_err(|error| error.to_string())?,
                            None => None,
                        }
                    };
                    if let Some((digest, size, pages)) = completed {
                        program.remember_native_snapshot_root(&owner, store, digest, size, pages)?;
                    }
                    Ok(Some(reply))""")
edit(entry,
"    pub async fn read_app_document_archive(&self, instance_id: u32) -> Result<protocol::DocumentArchivePack, ProgramFault> {",
"""    /// 🔐️ Enrolls only a page chain produced by the held original-media completion.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn remember_native_snapshot_root(
        &self, owner: &super::NativeOriginalMediaEffectOwner, store: Arc<protocol::sync::FolderEventLogStorage>,
        digest: [u8; 32], size: u64, pages: u32,
    ) -> Result<(), String> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        client.remember_native_snapshot_root(owner.loan().instance_id, store, digest, size, pages)
            .map_err(|error| error.to_string())
    }

    pub async fn read_app_document_archive(&self, instance_id: u32) -> Result<protocol::DocumentArchivePack, ProgramFault> {""")

page = result["base"] / "native-blob-page.rs"
original, source = updates[page]
source, removed = re.subn(r"(?m)^pub struct NativePageRead<S>[^\n]*\n", "", source)
assert removed == 1
start = source.index("/// 📥️ Offloads one document-authorized page read")
end = source.index("fn invalid", start)
source = source[:start] + source[end:]
start = source.index("impl<S:Eq> NativePageRead<S> {")
end = source.index("impl<S:Eq> NativePagePublication<S> {", start)
updates[page] = (original, source[:start] + source[end:])

package = "semio-renderer-wgpu-shell-doc-open"
dependency = "semio-framework-hash"
files = subprocess.check_output(["rg", "-l", f'name = "{package}"', "-g", "Cargo.lock", "."], text=True)
for path in map(Path, files.splitlines()):
    original = path.read_text()
    assert f'name = "{dependency}"' in original
    pattern = re.compile(r'(?m)^name = "' + package + r'"\n[^\[]+dependencies = \[\n([^\]]*)\]')
    match, = pattern.finditer(original)
    lines = match[1].splitlines(keepends=True)
    row = f' "{dependency}",\n'
    if row not in lines:
        updates[path] = (original, original[:match.start(1)] + "".join(sorted([*lines,row])) + original[match.end(1):])

patch = ""
for path, (original, source) in updates.items():
    assert len(str(path.resolve()).encode("utf-16-le")) // 2 <= 256, path
    patch += "".join(unified_diff(original.splitlines(keepends=True), source.splitlines(keepends=True),
        fromfile=f"a/{path}", tofile=f"b/{path}"))
(ticket / "native-snapshot-media-registration.DRAFT.patch").write_text(patch)
print(f"{len(updates)} staged native original-media paths")
