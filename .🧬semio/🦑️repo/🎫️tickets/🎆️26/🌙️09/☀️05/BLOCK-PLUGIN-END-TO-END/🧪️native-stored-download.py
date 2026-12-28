"""🧪 Exercise the current native byte-file stream against the real folder and tree codec."""
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

site = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference")
tree_source = (site / "🦀️.rs").read_text()
folder = Path("🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs")
stream = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🎨️presentation-raster/🌐️native-asset-stream/🔗️byte-file/🦀️.rs')
constants = tree_source[tree_source.index("/// 🧱️ Bytes of one chunk"):tree_source.index("/// 🗂️ One stored thing")]
address = tree_source[tree_source.index("/// 🔡️ The 64 lower case hex digits"):tree_source.index("/// 📎️ What a plugin document")]
tree = tree_source[tree_source.index("/// 🗺️ What one blob"):tree_source.index("#[cfg(test)]")]
fixture = json.loads((site / "🧪️tests/🧫️fixtures/🔣️.json").read_bytes())
plan_fixture = json.loads((Path(__file__).parent / "🧫️native-stored-download.json").read_text())
case = next(row for row in fixture["files"] if row["name"] == "three chunks")

rust = r"""
extern crate self as replication;
extern crate self as semio_framework_blob_port;
extern crate self as semio_framework_replication_mutation;
extern crate self as semio_framework_blob_folder;
extern crate self as semio_framework_async;

#[path = FOLDER_PATH]
mod folder;
#[path = STREAM_PATH]
mod adapter;
#[path = STAGE_PATH]
mod staging;
#[path = SCOPE_PATH]
pub mod scoped_byte_read;
#[path = ASSEMBLY_PATH]
mod assembly;
pub use folder::{guest_read_bounded, guest_staging, BlobError, BlobFolder};

const WORLD_ASSET_RESPONSE_PAGE_BYTES: usize = 1 << 14;
const WORLD_ASSET_RESPONSE_BYTE_CAPACITY: usize = 1 << 24;
struct WorldAssetResponsePage(Vec<u8>);
impl WorldAssetResponsePage {
    fn try_from_owned(bytes: Vec<u8>) -> Result<Self, ()> {
        if (1..=WORLD_ASSET_RESPONSE_PAGE_BYTES).contains(&bytes.len()) { Ok(Self(bytes)) } else { Err(()) }
    }
}
#[derive(Default)]
struct Response(Vec<WorldAssetResponsePage>, usize);
impl Response {
    fn push_page(&mut self, page: WorldAssetResponsePage) -> Result<(), ()> {
        let next = self.1 + page.0.len();
        if next > WORLD_ASSET_RESPONSE_BYTE_CAPACITY { return Err(()); }
        self.0.push(page);
        self.1 = next;
        Ok(())
    }
}
struct RendererAssetFetchOwner { url: String, owner: Response }
impl RendererAssetFetchOwner {
    fn url(&self) -> &str { &self.url }
    fn owner_mut(&mut self) -> &mut Response { &mut self.owner }
    fn received_bytes(&self) -> usize { self.owner.1 }
}
trait MailboxRuntime {}
impl MailboxRuntime for () {}
struct RuntimeMailbox<R>(R, usize);
impl<R> RuntimeMailbox<R> {
    fn renderer_asset_cancelled(&self, fetch: &RendererAssetFetchOwner) -> bool { fetch.received_bytes() >= self.1 }
}
#[derive(Debug)]
enum NativeAssetStreamFailure { Cancelled, Unavailable { detail: String, retryable: bool } }
impl From<&str> for NativeAssetStreamFailure {
    fn from(detail: &str) -> Self { Self::Unavailable { detail: detail.into(), retryable: false } }
}
async fn yield_once() {
    let mut paused = false;
    std::future::poll_fn(|cx| {
        if std::mem::replace(&mut paused, true) { return std::task::Poll::Ready(()); }
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }).await;
}
fn run(url: String, stop: usize) -> (Result<(), NativeAssetStreamFailure>, Vec<Vec<u8>>) {
    let mailbox = RuntimeMailbox((), stop);
    let mut response = RendererAssetFetchOwner { url, owner: Response::default() };
    let answer = {
        let mut future = std::pin::pin!(adapter::stream_native_byte_file(&mailbox, &mut response));
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        loop {
            match std::future::Future::poll(future.as_mut(), &mut context) {
                std::task::Poll::Ready(value) => break value,
                std::task::Poll::Pending => {}
            }
        }
    };
    (answer, response.owner.0.into_iter().map(|page| page.0).collect())
}
#[derive(Default)] struct Sink { files: Vec<(String, Vec<u8>)> }
impl assembly::StoredDownloadSink for Sink {
 fn begin(&mut self, path: &str, _: u64) -> Result<(), String> { self.files.push((path.into(), Vec::new())); Ok(()) }
 fn write(&mut self, bytes: &[u8]) -> Result<(), String> { assert!(bytes.len() <= BYTE_CHUNK_BYTES); self.files.last_mut().unwrap().1.extend_from_slice(bytes); Ok(()) }
 fn end(&mut self) -> Result<(), String> { Ok(()) }
}
fn main() {
 let bytes: Vec<u8> = (0..196_625usize).map(|i| (i % 251) as u8).collect();
 let url = staging::stage_validated_model(&bytes, bytes.len() as u64, &|| false, &mut |_, _| {}).unwrap();
 let root = parse_byte_file_url(&url).unwrap();
 let scope = scoped_byte_read::ByteReadScope { instance: 1, operation: 2, generation: 3, revision: [4;32] };
 let entries = [assembly::StoredDownloadEntry { path: "manifest.json", content: assembly::StoredDownloadContent::Text("{}") }, assembly::StoredDownloadEntry { path: "models/item.bin", content: assembly::StoredDownloadContent::Reference(root) }, assembly::StoredDownloadEntry { path: "inline.bin", content: assembly::StoredDownloadContent::Bytes(&[1,2,3]) }];
 let mut sink = Sink::default(); let mut progress = Vec::new();
 assembly::assemble_stored_download(&entries, scope, &|| Some(scope), &[root], 1_000_000, 32, &|| false, &mut |n,t| progress.push((n,t)), &mut sink).unwrap();
 assert_eq!(sink.files[0].1,b"{}"); assert_eq!(sink.files[1].1,bytes); assert_eq!(sink.files[2].1,[1,2,3]); assert_eq!(progress.last(),Some(&(196630,196630)));
 let mut refused = Sink::default(); assert!(assembly::assemble_stored_download(&entries, scope, &|| Some(scope), &[], 1_000_000, 32, &|| false, &mut |_,_| {}, &mut refused).is_err()); assert!(refused.files.is_empty());
 let bad = [assembly::StoredDownloadEntry { path: "../escape", content: assembly::StoredDownloadContent::Text("bad") }];
 assert!(assembly::assemble_stored_download(&bad, scope, &|| Some(scope), &[root], 1_000_000, 32, &|| false, &mut |_,_| {}, &mut refused).is_err()); assert!(refused.files.is_empty());
 let checks=std::cell::Cell::new(0); let mut cancelled=Sink::default();
 assert!(assembly::assemble_stored_download(&entries, scope, &|| Some(scope), &[root], 1_000_000, 32, &|| { checks.set(checks.get()+1); checks.get()>8 }, &mut |_,_| {}, &mut cancelled).is_err());
 let mut stale=scope; stale.generation+=1; let mut refused=Sink::default();
 assert!(assembly::assemble_stored_download(&entries, scope, &|| Some(stale), &[root], 1_000_000, 32, &|| false, &mut |_,_| {}, &mut refused).is_err()); assert!(refused.files.is_empty());
 let folder = guest_staging().unwrap();
 let root_bytes = guest_read_bounded(&root.root).unwrap();
 let child = byte_links(&byte_link(&root).unwrap(), &root_bytes).unwrap()[0];
 std::fs::write(folder.path(&child.hash), [0u8]).unwrap();
 let mut corrupt = Sink::default();
 assert!(assembly::assemble_stored_download(&entries, scope, &|| Some(scope), &[root], 1_000_000, 32, &|| false, &mut |_,_| {}, &mut corrupt).is_err());
 assert_eq!(sink.files[1].1, bytes);
 println!("native stored download fixture passed");
}
"""
def rust_path(path):
    return json.dumps(str(path.resolve()), ensure_ascii=False)

rust = rust.replace("manifest.json", plan_fixture["textPath"]).replace("models/item.bin", plan_fixture["referencePath"]).replace("inline.bin", plan_fixture["inlinePath"]).replace("../escape", plan_fixture["unsafePath"]).replace("196_625usize", str(plan_fixture["referenceSize"]) + "usize").replace("196630", str(plan_fixture["totalBytes"]))
rust = rust.replace("SCOPE_PATH", rust_path(Path("🧰️framework/🔨️modules/🫙️blob-port/🔐️scoped-byte-read.rs"))).replace("ASSEMBLY_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📤️native-stored-download.rs")))
rust = rust.replace("STAGE_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📥️native-byte-staging.rs"))).replace("FOLDER_PATH", rust_path(folder)).replace("STREAM_PATH", rust_path(stream)).replace(
    "CASE_SOURCE", f"({case['byteSize']}usize, {case['seed']}usize, {json.dumps(case['root'])})",
)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
build = Path(".cache/b/r/m/u/l/pf7885/debug/build").resolve()
with TemporaryDirectory(prefix="native-byte-assets-", dir=generated) as work_dir:
    work = Path(work_dir)
    libs = work / "lib"
    libs.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = libs / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    candidates = sorted((build / "semio-framework-hash").glob("*/*/libsemio_framework_hash-*.rlib"), reverse=True)
    artifact = next(candidate for candidate in candidates if candidate.with_suffix(".rmeta").exists())
    source = work / "asset.rs"
    source.write_text(constants + address + tree + rust)
    executable = work / "asset"
    rustc = shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
    subprocess.run([rustc, "--edition=2024", "-O", "-L", f"dependency={libs}",
                    "--extern", f"semio_framework_hash={artifact}", "--extern",
                    f"semio_framework_hash={artifact.with_suffix('.rmeta')}", source, "-o", executable], check=True)
    subprocess.run([executable, str((work / "mount").resolve())],
                   env={**os.environ, "S_DATA_DIR": str((work / "staging").resolve())}, check=True)
print("Real staging and native reader checks passed")
