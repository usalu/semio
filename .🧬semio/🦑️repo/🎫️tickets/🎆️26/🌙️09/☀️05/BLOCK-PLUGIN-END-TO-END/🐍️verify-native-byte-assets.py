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
tree = tree_source[tree_source.index("/// 🗺️ What one blob"):tree_source.index("/// ✍️ Builds a byte tree")]
fixture = json.loads((site / "🧪️tests/🧫️fixtures/🔣️.json").read_bytes())
case = next(row for row in fixture["files"] if row["name"] == "three chunks")

rust = r"""
extern crate self as replication;
extern crate self as semio_framework_blob_folder;
extern crate self as semio_framework_async;

#[path = FOLDER_PATH]
mod folder;
#[path = STREAM_PATH]
mod adapter;
pub use folder::{guest_read_bounded, BlobError, BlobFolder};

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
    let case = CASE_SOURCE;
    let folder = BlobFolder::at(std::env::args_os().nth(1).expect("mount"));
    folder::mount(&folder);
    let bytes: Vec<u8> = (0..case.0).map(|i| ((i + case.1 + (i / BYTE_CHUNK_BYTES) * 7) % 251) as u8).collect();
    let mut node = Vec::new();
    for chunk in bytes.chunks(BYTE_CHUNK_BYTES) {
        let hash = folder.write_content(chunk).unwrap();
        node.extend_from_slice(&parse_address_text(&hash).unwrap());
    }
    let root = folder.write_content(&node).unwrap();
    assert_eq!(root, case.2);
    let url = format!("semio-blob:{root}:{}b", bytes.len());
    let (result, pages) = run(url.clone(), usize::MAX);
    result.unwrap();
    assert_eq!(pages.concat(), bytes);
    assert!(pages.iter().all(|page| page.len() == WORLD_ASSET_RESPONSE_PAGE_BYTES));
    let (cancelled, pages) = run(url.clone(), WORLD_ASSET_RESPONSE_PAGE_BYTES);
    assert!(matches!(cancelled, Err(NativeAssetStreamFailure::Cancelled)));
    assert_eq!(pages.concat(), bytes[..WORLD_ASSET_RESPONSE_PAGE_BYTES]);
    let (oversized, pages) = run(format!("semio-blob:{root}:{}b", WORLD_ASSET_RESPONSE_BYTE_CAPACITY + 1), usize::MAX);
    assert!(matches!(oversized, Err(NativeAssetStreamFailure::Unavailable { retryable: false, .. })));
    assert!(pages.is_empty());
    let (missing, pages) = run(format!("semio-blob:{}:16b", "0".repeat(64)), usize::MAX);
    assert!(matches!(missing, Err(NativeAssetStreamFailure::Unavailable { retryable: true, .. })));
    assert!(pages.is_empty());
    let first: [u8; 32] = node[..32].try_into().unwrap();
    std::fs::write(folder.path(&first), [80; 1]).unwrap();
    let (corrupt, pages) = run(url.clone(), usize::MAX);
    assert!(matches!(corrupt, Err(NativeAssetStreamFailure::Unavailable { retryable: false, .. })));
    assert!(pages.is_empty());
    std::fs::write(folder.path(&first), vec![21; folder::GUEST_BLOB_MAXIMUM_BYTES * 8]).unwrap();
    assert_eq!(guest_read_bounded(&first), Err(BlobError::Extent(folder::GUEST_BLOB_MAXIMUM_BYTES + 1)));
    let (oversized_blob, pages) = run(url, usize::MAX);
    assert!(matches!(oversized_blob, Err(NativeAssetStreamFailure::Unavailable { detail, retryable: false }) if detail.contains("65537")));
    assert!(pages.is_empty());
}
"""
def rust_path(path):
    return json.dumps(str(path.resolve()), ensure_ascii=False)

rust = rust.replace("FOLDER_PATH", rust_path(folder)).replace("STREAM_PATH", rust_path(stream)).replace(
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
print("Native asset pages, cancellation, exact fitted size, missing and corrupt blobs passed")
