"""🧷 Stage exact typed download custody against a captured coordinator cut."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json

t = Path(__file__).parent
g = t / "🗑️generated"
source = g / "wgpu-mounted-draw-scene-identity-batched-dec13.zip"
capture = g / "wgpu-mounted-draw-scene-identity-batched-dec13-typed-native-dependencies-peer.zip"
assert sha256(source.read_bytes()).hexdigest() == "0881b35f31edb3d63023274a712eb025361df3e5d563ddb2ac271d1e42ced6b5"
with ZipFile(source) as z:
    data = {n:z.read(n) for n in z.namelist()}
manifest = json.loads(data.pop("stage.json"))
with ZipFile(capture) as z:
    cut = json.loads(z.read("manifest.json"))
    assert not cut["guardFailures"]
    paths = json.loads((t / "typed-download-native-paths-dec13.json").read_text())
    original = {p:z.read("peer/" + cut["effective"][p]["sha256"]).decode() for p in paths}

def replace(s, before, after):
    assert s.count(before) == 1, (before, s.count(before))
    return s.replace(before, after)

decl = next(p for p in paths if "/📜️declaration/🎞️media/" in p)
component = next(p for p in paths if "/📥️staging/🧱️components/" in p)
ack = next(p for p in paths if "/🧾️typed-operation-results/" in p)
s = original[decl]
marker = "/// ⬇️ Segmented action output retained by the live app until the host takes every chunk."
types = """/// 🪪 Exact acknowledged typed download result-page authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct TypedDownloadToken {
    pub receiver: u32,
    pub operation: u64,
    pub generation: u64,
    pub sequence: u32,
    pub attempt: u8,
}

/// 🧹 Admission result for a funded original-owner transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedDownloadRetirement { Accepted, Pending, Unknown }

/// 📥 One exact typed download read outcome.
#[derive(Debug, PartialEq, Eq)]
pub enum TypedDownloadRead { Chunk(Vec<u8>), Complete, Pending, Unknown }

"""
s = replace(s, marker, types + marker)
s = replace(s, "    pub media_export_handle: Option<ArtifactMediaExportHandle>,", "    pub typed_download_origin: Option<TypedDownloadToken>,\n    pub media_export_handle: Option<ArtifactMediaExportHandle>,")
s = replace(s, "encoding, chunks, media_export_handle: None,media_export_metadata:None", "encoding, chunks, typed_download_origin: None, media_export_handle: None,media_export_metadata:None")
s = replace(s, "encoding:None,chunks:result.chunks,media_export_handle:handle.take()", "encoding:None,chunks:result.chunks,typed_download_origin:None,media_export_handle:handle.take()")
original[decl] = s

s = original[ack]
marker = "        let Some(operation) = self.tools.tool_operations.get_mut(token.operation) else { return Ok(false) };"
check = """        if download_ack {
            let Some(ArtifactToolCompletionValue::Download(Ok(output), _)) = self.tools.tool_operations.get(token.operation).and_then(|operation| operation.publication.as_ref()) else { return Ok(false) };
            if output.media_export_handle.is_some() || output.typed_download_origin.is_some() { return Ok(false) }
        }
"""
s = replace(s, marker, check + marker)
s = replace(s, "let ArtifactToolCompletionValue::Download(Ok(download), ephemeral) = publication", "let ArtifactToolCompletionValue::Download(Ok(mut download), ephemeral) = publication")
s = replace(s, "        self.media.segmented_downloads.insert_admitted(token.operation, download);", """        download.typed_download_origin = Some(semio_plugin_decl_media::TypedDownloadToken { receiver: token.receiver, operation: token.operation, generation: token.generation, sequence: token.sequence, attempt: token.attempt });
        self.media.segmented_downloads.insert_admitted(token.operation, download);""")
original[ack] = s

s = original[component]
marker = "    pub async fn take_media_export_chunk("
method = """    /// 📥 Reads one original typed chunk or funds its terminal retirement.
    pub fn take_typed_download_chunk(&mut self, token: semio_plugin_decl_media::TypedDownloadToken, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_decl_media::TypedDownloadRead, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin_decl_media::{TypedDownloadRead, TypedDownloadRetirement};
        cx.original_source_parent()?;
        let Some(output) = self.segmented_downloads.get(token.operation) else { return Ok(TypedDownloadRead::Unknown) };
        if output.media_export_handle.is_some() || output.typed_download_origin != Some(token) { return Ok(TypedDownloadRead::Unknown) }
        if output.terminal_is_empty() {
            return Ok(match self.retire_typed_download(token, cx)? {
                TypedDownloadRetirement::Accepted => TypedDownloadRead::Complete,
                TypedDownloadRetirement::Pending => TypedDownloadRead::Pending,
                TypedDownloadRetirement::Unknown => TypedDownloadRead::Unknown,
            });
        }
        let mut receiver = None;
        let mut terminal = false;
        if !output.chunks.take_chunk_original(&mut receiver, &mut terminal, cx)? { return Ok(TypedDownloadRead::Pending) }
        if let Some(chunk) = receiver { return Ok(TypedDownloadRead::Chunk(chunk)) }
        Ok(TypedDownloadRead::Pending)
    }

    /// 🧹 Transfers the exact typed owner into funded physical retirement.
    pub fn retire_typed_download(&mut self, token: semio_plugin_decl_media::TypedDownloadToken, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_decl_media::TypedDownloadRetirement, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin_decl_media::TypedDownloadRetirement;
        cx.original_source_parent()?;
        let Some(output) = self.segmented_downloads.get(token.operation) else { return Ok(TypedDownloadRetirement::Unknown) };
        if output.media_export_handle.is_some() || output.typed_download_origin != Some(token) { return Ok(TypedDownloadRetirement::Unknown) }
        let grant = cx.retained_grant();
        let bytes = size_of::<ArtifactDownloadOutput>() + size_of::<semio_plugin_document_media::media_export::MediaDownloadRetirement>();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || !self.segmented_closures.can_insert(token.operation) { return Ok(TypedDownloadRetirement::Pending) }
        let output = self.segmented_downloads.remove(token.operation).expect("checked typed download owner");
        self.segmented_closures.insert_admitted(token.operation, semio_plugin_document_media::media_export::MediaDownloadRetirement::pending(output));
        cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(TypedDownloadRetirement::Accepted)
    }

"""
s = replace(s, marker, method + marker)
original[component] = s
for p in (decl, component, ack):
    assert p not in manifest["bases"]
    manifest["bases"][p] = cut["effective"][p]["sha256"]
    data["tree/" + p] = original[p].encode()
    manifest["outputs"][p] = sha256(data["tree/" + p]).hexdigest()
manifest["id"] = "wgpu-typed-download-custody-dec13"
manifest["title"] = "Retain Exact Typed Download Custody"
manifest["parent"] = {"name": source.name, "sha256": sha256(source.read_bytes()).hexdigest()}
data["stage.json"] = json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
out = g / "wgpu-typed-download-custody-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED,compresslevel=3) as z:
    for name,value in sorted(data.items()): z.writestr(name,value)
with ZipFile(out) as z: assert z.testzip() is None
print(json.dumps({"archive":str(out),"sha256":sha256(out.read_bytes()).hexdigest(),"bases":len(manifest["bases"])}))
