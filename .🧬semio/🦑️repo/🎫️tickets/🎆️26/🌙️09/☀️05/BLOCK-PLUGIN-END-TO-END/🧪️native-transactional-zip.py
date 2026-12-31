"""🧪 Exercise the current native byte-file stream against the real folder and tree codec."""
import json
import os
from pathlib import Path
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
retained_fixture = json.loads(Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🔣️.json').read_bytes())
budget = retained_fixture['storedBudget']
case = next(row for row in fixture["files"] if row["name"] == "three chunks")

rust = r"""
extern crate self as replication;
extern crate self as semio_framework_blob_port;
extern crate self as semio_framework_deflate;
extern crate self as semio_framework_io_base64;
#[path = BASE64_PATH] mod base64_source;
pub use base64_source::{base64_standard_decode, base64_standard_encode};
pub mod zip_archive { ZIP_CONSTANTS #[path = ZIP_STREAM_PATH] pub mod stream; #[path = ZIP_BUNDLE_PATH] pub mod bundle; }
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
#[path = PLAN_PATH]
mod native_retained_zip_plan;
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
fn block_on<F: std::future::Future>(future: F) -> F::Output {
 let mut future=std::pin::pin!(future); let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
 loop { if let std::task::Poll::Ready(value)=std::future::Future::poll(future.as_mut(),&mut cx) { return value; } }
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
 let directory = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap()).join("zip-stage");
 std::fs::create_dir_all(&directory).unwrap();
 let mut reported=Vec::new();
 let staged = native_stored_zip::stage_stored_zip(&directory, &entries, scope, &|| Some(scope), &[root], 1_000_000, 1_100_000, 32, &|| false, &mut |n,t| reported.push((n,t))).unwrap();
 assert!(staged.size() > 196630); assert_eq!(reported.last(), Some(&(196630,196630)));
 let staged_path=staged.path().to_path_buf(); std::fs::copy(&staged_path, directory.join("out.zip")).unwrap(); drop(staged); assert!(!staged_path.exists());
 let failed=native_stored_zip::stage_stored_zip(&directory, &entries, scope, &|| Some(scope), &[root], 1_000_000, 10, 32, &|| false, &mut |_,_| {});
 assert!(failed.is_err()); assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
 let checks=std::cell::Cell::new(0);
 let failed=native_stored_zip::stage_stored_zip(&directory, &entries, scope, &|| Some(scope), &[root], 1_000_000, 1_100_000, 32, &|| { checks.set(checks.get()+1); checks.get()>10 }, &mut |_,_| {});
 assert!(failed.is_err()); assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
 let failed=native_stored_zip::stage_stored_zip(&directory, &entries, scope, &|| Some(scope), &[], 1_000_000, 1_100_000, 32, &|| false, &mut |_,_| {});
 assert!(failed.is_err()); assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
 let valid_glb: [u8;24] = [103,108,84,70,2,0,0,0,24,0,0,0,4,0,0,0,74,83,79,78,123,125,32,32];
 let valid = [assembly::StoredDownloadEntry { path: "ok.glb", content: assembly::StoredDownloadContent::Bytes(&valid_glb) }];
 let staged = native_stored_zip::stage_stored_zip(&directory, &valid, scope, &|| Some(scope), &[root], 1_000_000, 1_100_000, 32, &|| false, &mut |_,_| {}).unwrap(); drop(staged);
 assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
 let invalid_glb = [assembly::StoredDownloadEntry { path: "invalid.glb", content: assembly::StoredDownloadContent::Bytes(&[0; 24]) }];
 let failed=native_stored_zip::stage_stored_zip(&directory, &invalid_glb, scope, &|| Some(scope), &[root], 1_000_000, 1_100_000, 32, &|| false, &mut |_,_| {});
 assert!(failed.is_err()); assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
 let calls=std::cell::Cell::new(0); let revision="04".repeat(32);
 let result=block_on(native_stored_zip::stage_current_stored_zip(&directory,&entries,scope,&||Some(scope),1_000_000,1_100_000,32,&||false,&mut |_,_|{},|payload| {
   calls.set(calls.get()+1); let refs=if payload=="identity" { vec![] } else { vec![payload.strip_prefix("semio-blob:").unwrap().to_string()] };
   let data=serde_json::to_vec(&serde_json::json!({"version":1,"generation":"3","incarnation":"5","revision":revision,"references":refs})).unwrap(); async move { Ok(data) }
 }));
 assert!(result.is_ok()); drop(result); assert_eq!(calls.get(),3); assert_eq!(std::fs::read_dir(&directory).unwrap().count(),1);
 let calls=std::cell::Cell::new(0);
 let result=block_on(native_stored_zip::stage_current_stored_zip(&directory,&entries,scope,&||Some(scope),1_000_000,1_100_000,32,&||false,&mut |_,_|{},|payload| {
   calls.set(calls.get()+1); let refs=if payload=="identity" { vec![] } else { vec![payload.strip_prefix("semio-blob:").unwrap().to_string()] };
   let generation=if calls.get()==3 { "4" } else { "3" };
   let data=serde_json::to_vec(&serde_json::json!({"version":1,"generation":generation,"incarnation":"5","revision":revision,"references":refs})).unwrap(); async move { Ok(data) }
 }));
 assert!(result.is_err()); assert_eq!(std::fs::read_dir(&directory).unwrap().count(),1);
 let result=block_on(native_stored_zip::stage_current_stored_zip(&directory,&entries,scope,&||Some(scope),1_000_000,1_100_000,32,&||false,&mut |_,_|{},|_| {
   let data=serde_json::to_vec(&serde_json::json!({"version":1,"generation":"3","incarnation":"5","revision":revision,"references":[]})).unwrap(); async move { Ok(data) }
 }));
 assert!(result.is_err()); assert_eq!(std::fs::read_dir(&directory).unwrap().count(),1);
 let plan_json=serde_json::json!({"version":1,"revision":revision,"entries":[{"path":"manifest.json","text":"{}"},{"path":"models/item.bin","reference":url},{"path":"inline.bin","base64":"AQID"}]}).to_string();
 let plan=native_retained_zip_plan::NativeRetainedZipPlan::parse(&plan_json,"catalog.zip","application/zip").unwrap();
 let staged=block_on(plan.stage(&directory,scope,&||Some(scope),&||false,&mut |_,_|{},|payload| {
   let refs=if payload=="identity" { vec![] } else { vec![payload.strip_prefix("semio-blob:").unwrap().to_string()] };
   let data=serde_json::to_vec(&serde_json::json!({"version":1,"generation":"3","incarnation":"5","revision":revision,"references":refs})).unwrap(); async move { Ok(data) }
 })).unwrap(); drop(staged); assert_eq!(std::fs::read_dir(&directory).unwrap().count(),1);
 let invalid=serde_json::json!({"version":1,"revision":revision,"entries":[{"path":"A","text":"x"},{"path":"a/b","text":"y"}]}).to_string();
 assert!(native_retained_zip_plan::NativeRetainedZipPlan::parse(&invalid,"catalog.zip","application/zip").is_err());
 let invalid=serde_json::json!({"version":1,"revision":revision,"entries":[{"path":"CON.txt","text":"x"}]}).to_string();
 assert!(native_retained_zip_plan::NativeRetainedZipPlan::parse(&invalid,"catalog.zip","application/zip").is_err());
 let invalid=serde_json::json!({"version":1,"revision":revision,"entries":[{"path":"x","base64":"AB=="}]}).to_string();
 assert!(native_retained_zip_plan::NativeRetainedZipPlan::parse(&invalid,"catalog.zip","application/zip").is_err());
 let extent: usize = LARGE_GLB_FIXTURE;
 let mut mesh = vec![0x74; extent];
 mesh[..4].copy_from_slice(b"glTF");
 mesh[4..8].copy_from_slice(&2u32.to_le_bytes());
 mesh[8..12].copy_from_slice(&(extent as u32).to_le_bytes());
 mesh[12..16].copy_from_slice(&4u32.to_le_bytes());
 mesh[16..24].copy_from_slice(b"JSON{}  ");
 mesh[24..28].copy_from_slice(&((extent - 32) as u32).to_le_bytes());
 mesh[28..32].copy_from_slice(b"BIN\0");
 let large_url = staging::stage_validated_model(&mesh, extent as u64, &|| false, &mut |_, _| {}).unwrap();
 let large_plan = |url: &str| serde_json::json!({"version":1,"revision":revision,"entries":[
   {"path":"catalog.json","text":"{}"},{"path":"meshes/0.glb","reference":url}
 ]}).to_string();
 let allowance = ARCHIVE_FIXTURE - DIRECTORY_END_FIXTURE -
   2 * NATIVE_OVERHEAD_FIXTURE - 2 * ("meshes/0.glb".len() + "catalog.json".len()) - 2;
 assert!(native_retained_zip_plan::NativeRetainedZipPlan::parse(&large_plan(&format!("semio-blob:{}:{allowance}b","a".repeat(64))),"catalog.zip","application/zip").is_ok());
 assert!(native_retained_zip_plan::NativeRetainedZipPlan::parse(&large_plan(&format!("semio-blob:{}:{}b","a".repeat(64),allowance + 1)),"catalog.zip","application/zip").is_err());
 let plan = native_retained_zip_plan::NativeRetainedZipPlan::parse(&large_plan(&large_url),"catalog.zip","application/zip").unwrap();
 let mut zip_progress = Vec::new();
  let staged = block_on(plan.stage(&directory,scope,&||Some(scope),&||false,&mut |done,total| zip_progress.push((done,total)),|payload| {
   let refs=if payload=="identity" { vec![] } else { assert_eq!(payload, large_url); vec![payload.strip_prefix("semio-blob:").unwrap().to_string()] };
   let data=serde_json::to_vec(&serde_json::json!({"version":1,"generation":"3","incarnation":"5","revision":revision,"references":refs})).unwrap(); async move { Ok(data) }
 })).unwrap();
 std::fs::copy(staged.path(), directory.join("large.zip")).unwrap();
 drop(staged);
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
encoding = retained_fixture["textEncoding"]
rust = rust.replace("UNICODE_TEXT_FIXTURE", json.dumps(encoding["value"], ensure_ascii=False))
rust = rust.replace("UNICODE_INVALID_FIXTURE", ", ".join(json.dumps(escape) for escape in encoding["invalidJSONEscapes"]))
for marker, key in [
    ("LARGE_GLB_FIXTURE", "largeGlbBytes"),
    ("ARCHIVE_FIXTURE", "archiveBytes"),
    ("DIRECTORY_END_FIXTURE", "directoryEndBytes"),
    ("NATIVE_OVERHEAD_FIXTURE", "nativeRecordOverhead"),
]:
    rust = rust.replace(marker, str(budget[key]))

def rust_path(path):
    return json.dumps(str(path.resolve()), ensure_ascii=False)

rust = rust.replace("manifest.json", plan_fixture["textPath"]).replace("models/item.bin", plan_fixture["referencePath"]).replace("inline.bin", plan_fixture["inlinePath"]).replace("../escape", plan_fixture["unsafePath"]).replace("196_625usize", str(plan_fixture["referenceSize"]) + "usize").replace("196630", str(plan_fixture["totalBytes"]))
zip_root = Path("🧰️framework/🔨️modules/🗜️deflate/🎒️zip")
zip_source = (zip_root / "🦀️.rs").read_text()
zip_constants = zip_source[zip_source.index("const LOCAL_HEADER"):zip_source.index("/// 🚨️ Why an archive")]
zip_constants += zip_source[zip_source.index("/// 🧮️ The 256-entry"):zip_source.index("fn get_u16")]
rust = rust.replace("BASE64_PATH", rust_path(Path("🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs"))).replace("PLAN_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📋️native-retained-zip-plan.rs")))
rust = rust.replace("RECEIPT_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/🔐️native-current-byte-receipt.rs")))
rust = rust.replace("ZIP_CONSTANTS", zip_constants).replace("ZIP_STREAM_PATH", rust_path(zip_root / "🧵️stream/🦀️.rs")).replace("ZIP_BUNDLE_PATH", rust_path(zip_root / "📚️bundle/🦀️.rs")).replace("ZIP_ADAPTER_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📦️native-stored-zip.rs")))
rust = rust.replace("SCOPE_PATH", rust_path(Path("🧰️framework/🔨️modules/🫙️blob-port/🔐️scoped-byte-read.rs"))).replace("ASSEMBLY_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📤️native-stored-download.rs")))
rust = rust.replace("STAGE_PATH", rust_path(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📥️native-byte-staging.rs"))).replace("FOLDER_PATH", rust_path(folder)).replace("STREAM_PATH", rust_path(stream)).replace(
    "CASE_SOURCE", f"({case['byteSize']}usize, {case['seed']}usize, {json.dumps(case['root'])})",
)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
build = Path(os.environ.get("SEMIO_NATIVE_ZIP_RUST_BUILD", ".cache/b/r/m/u/l/pf7885/debug/build")).resolve()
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
    serde = next((build / "serde").glob("*/*/libserde-*.rlib"))
    jsonlib = next((build / "serde_json").glob("*/*/libserde_json-*.rlib"))
    subprocess.run(["repo", "capacity", "run", "--memory=512", "--", "repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-O", "-L", f"dependency={libs}", "--extern", f"serde={serde}", "--extern", f"serde={serde.with_suffix('.rmeta')}", "--extern", f"serde_json={jsonlib}", "--extern", f"serde_json={jsonlib.with_suffix('.rmeta')}",
                    "--extern", f"semio_framework_hash={artifact}", "--extern",
                    f"semio_framework_hash={artifact.with_suffix('.rmeta')}", source, "-o", executable], check=True)
    subprocess.run([executable, str((work / "mount").resolve())],
                   env={**os.environ, "S_DATA_DIR": str((work / "staging").resolve())}, check=True)
    with zipfile.ZipFile(work / "mount/zip-stage/out.zip") as check:
        assert check.namelist() == ["manifest.json", "models/item.bin", "inline.bin"]
        assert check.read("manifest.json") == b"{}"
        assert check.read("models/item.bin") == bytes(i % 251 for i in range(196625))
        assert check.read("inline.bin") == bytes([1, 2, 3])
    with zipfile.ZipFile(work / "mount/zip-stage/unicode.zip") as check:
        assert check.read("catalog.json") == bytes(encoding["utf8"])
        assert check.testzip() is None
    with zipfile.ZipFile(work / "mount/zip-stage/large.zip") as check:
        import struct
        size = budget["largeGlbBytes"]
        exact = struct.pack("<4sIII4s4sI4s", b"glTF", 2, size, 4, b"JSON", b"{}  ", size - 32, b"BIN\0") + b"t" * (size - 32)
        assert check.namelist() == ["catalog.json", "meshes/0.glb"]
        assert check.getinfo("meshes/0.glb").flag_bits & 8
        assert check.read("meshes/0.glb") == exact
        assert check.testzip() is None
print("native transactional ZIP and Python zipfile verified")
