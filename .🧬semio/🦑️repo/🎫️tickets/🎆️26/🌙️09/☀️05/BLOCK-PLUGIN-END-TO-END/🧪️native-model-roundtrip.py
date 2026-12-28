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
case = next(row for row in fixture["files"] if row["name"] == "three chunks")

rust = r"""
extern crate self as replication;
extern crate self as semio_framework_replication_mutation;
extern crate self as semio_framework_blob_folder;
extern crate self as semio_framework_async;

#[path = FOLDER_PATH]
mod folder;
#[path = STREAM_PATH]
mod adapter;
#[path = STAGE_PATH]
mod staging;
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
fn main() {
    let mut bytes = vec![0u8; (1 << 20) + 128];
    let len = bytes.len() as u32;
    bytes[..4].copy_from_slice(b"glTF");
    bytes[4..8].copy_from_slice(&2u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&len.to_le_bytes());
    let json = br#"{"asset":{"version":"2.0"}} "#;
    let json_len = (json.len() + 3) & !3;
    bytes[12..16].copy_from_slice(&(json_len as u32).to_le_bytes());
    bytes[16..20].copy_from_slice(&0x4e4f534au32.to_le_bytes());
    bytes[20..20+json.len()].copy_from_slice(json);
    for value in &mut bytes[20+json.len()..20+json_len] { *value = b' '; }
    let bin = 20 + json_len;
    let bin_len = (bytes.len()-bin-8) as u32;
    bytes[bin..bin+4].copy_from_slice(&bin_len.to_le_bytes());
    bytes[bin+4..bin+8].copy_from_slice(&0x004e4942u32.to_le_bytes());
    for index in bin+8..bytes.len() { bytes[index] = (index % 251) as u8; }
    let mut progress = Vec::new();
    let url = staging::stage_validated_model(&bytes, bytes.len() as u64, &|| false, &mut |done, total| progress.push((done, total))).unwrap();
    assert!(parse_byte_file_url(&url).is_some());
    let (result, pages) = run(url.clone(), usize::MAX);
    result.unwrap(); assert_eq!(pages.concat(), bytes);
    assert_eq!(progress.last(), Some(&(bytes.len() as u64, bytes.len() as u64)));
    let cancelled = staging::stage_validated_model(&bytes, bytes.len() as u64, &|| true, &mut |_, _| {});
    assert!(cancelled.is_err());
    let checks = std::cell::Cell::new(0);
    let cancelled = staging::stage_validated_model(&bytes, bytes.len() as u64, &|| { checks.set(checks.get() + 1); checks.get() > 8 }, &mut |_, _| {});
    assert!(cancelled.is_err());
    let (result, pages) = run(url, usize::MAX);
    result.unwrap(); assert_eq!(pages.concat(), bytes);
    println!("real native staging and renderer round trip passed");
}
"""
def rust_path(path):
    return json.dumps(str(path.resolve()), ensure_ascii=False)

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
