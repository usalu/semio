"""🧪 Exercise the current native byte-file stream against the real folder and tree codec."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import zipfile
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
extern crate self as semio_framework_deflate;
pub mod zip_archive { ZIP_CONSTANTS #[path = ZIP_STREAM_PATH] pub mod stream; }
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
pub mod assembly;
pub use assembly as native_stored_download;
#[path = RECEIPT_PATH]
mod native_current_byte_receipt;
#[path = ZIP_ADAPTER_PATH]
mod native_stored_zip;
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
 let manifest=std::fs::read_to_string(std::env::var_os("NATIVE_CATALOG").unwrap()).unwrap();
 let bytes=std::fs::read(std::env::var_os("NATIVE_GLB").unwrap()).unwrap();
 let names=std::env::var("NATIVE_NAMES").unwrap();
 let url=staging::stage_validated_model(&bytes, bytes.len() as u64, &|| false, &mut |_,_| {}).unwrap();
 let root=parse_byte_file_url(&url).unwrap();
 let scope=scoped_byte_read::ByteReadScope { instance:1, operation:2, generation:3, revision:[4;32] };
 let mut entries=vec![assembly::StoredDownloadEntry { path:"catalog.json", content:assembly::StoredDownloadContent::Text(&manifest) }];
 for name in names.split('|').filter(|name| !name.is_empty()) { entries.push(assembly::StoredDownloadEntry { path:name, content:assembly::StoredDownloadContent::Reference(root) }); }
 let directory=std::path::PathBuf::from(std::env::args_os().nth(1).unwrap()).join("zip-stage"); std::fs::create_dir_all(&directory).unwrap();
 let staged=native_stored_zip::stage_stored_zip(&directory,&entries,scope,&||Some(scope),&[root],268_435_456,268_435_456,2048,&||false,&mut |_,_|{}).unwrap();
 std::fs::copy(staged.path(),std::env::var_os("NATIVE_ARCHIVE").unwrap()).unwrap();
}
"""
def rust_path(path):
    return json.dumps(str(path.resolve()), ensure_ascii=False)

rust = rust.replace("manifest.json", plan_fixture["textPath"]).replace("models/item.glb", plan_fixture["referencePath"]).replace("inline.bin", plan_fixture["inlinePath"]).replace("../escape", plan_fixture["unsafePath"]).replace("196_625usize", str(plan_fixture["referenceSize"]) + "usize").replace("196630", str(plan_fixture["totalBytes"]))
zip_root = Path("🧰️framework/🔨️modules/🗜️deflate/🎒️zip")
zip_source = (zip_root / "🦀️.rs").read_text()
zip_constants = zip_source[zip_source.index("const LOCAL_HEADER"):zip_source.index("/// 🚨️ Why an archive")]
zip_constants += zip_source[zip_source.index("/// 🧮️ The 256-entry"):zip_source.index("fn get_u16")]
rust = rust.replace("RECEIPT_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/🔐️native-current-byte-receipt.rs")))
rust = rust.replace("ZIP_CONSTANTS", zip_constants).replace("ZIP_STREAM_PATH", rust_path(zip_root / "🧵️stream/🦀️.rs")).replace("ZIP_ADAPTER_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📦️native-stored-zip.rs")))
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
    serde = next((build / "serde").glob("*/*/libserde-*.rlib"))
    jsonlib = next((build / "serde_json").glob("*/*/libserde_json-*.rlib"))
    subprocess.run([rustc, "--edition=2024", "-O", "-L", f"dependency={libs}", "--extern", f"serde={serde}", "--extern", f"serde={serde.with_suffix('.rmeta')}", "--extern", f"serde_json={jsonlib}", "--extern", f"serde_json={jsonlib.with_suffix('.rmeta')}",
                    "--extern", f"semio_framework_hash={artifact}", "--extern",
                    f"semio_framework_hash={artifact.with_suffix('.rmeta')}", source, "-o", executable], check=True)
    subprocess.run([executable, str((work / "mount").resolve())],
                   env={**os.environ, "S_DATA_DIR": str((work / "staging").resolve())}, check=True)
print("native authored catalog staged")
