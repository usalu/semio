"""🛡️ Stage exact gate retirement with the GPU dispatch uncertainty marker."""
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-present-gate-custody-dec13"
parent = "wgpu-mounted-canvas-live-presentation-witness-dec13"
parent_sha = "806e5ce0277aba0e6e86308643cfec4c3a4335abb1670ad3d29801c869eb8065"
marker_base = "wgpu-mounted-canvas-routed-retirement-and-input-seal-current-dec13"
marker_base_sha = "8b5becf305e0477527eb9b6f93ac2e480c766daf36f1a8a56fa119dc7b10a331"
marker = "wgpu-mounted-canvas-present-unwind-marker-dec13"
marker_sha = "1efbe4440ca483579581b9b23c910a34dd3328246f71ef6c1ec489dc2e53c855"

def sha(data):
    return sha256(data).hexdigest()

def verified(filename,digest):
    path = generated / (filename + ".zip")
    assert sha(path.read_bytes()) == digest
    return ZipFile(path)

def once(code, old, new):
    assert code.count(old) == 1, (old,code.count(old))
    return code.replace(old,new,1)

edits = {}
with verified(parent,parent_sha) as source, verified(marker,marker_sha) as lower, verified(marker_base,marker_base_sha) as common, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    lower_manifest = json.loads(lower.read("stage.json"))
    common_manifest = json.loads(common.read("stage.json"))
    assert lower_manifest["bases"] == common_manifest["bases"] == manifest["bases"]
    assert lower_manifest["outputs"].keys() == common_manifest["outputs"].keys() == manifest["outputs"].keys()

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path,data.decode()

    for path,digest in lower_manifest["outputs"].items():
        body = lower.read("tree/" + path)
        assert sha(body) == digest
        if digest != common_manifest["outputs"][path]:
            assert common_manifest["outputs"][path] == manifest["outputs"][path]
            assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
            edits[path] = body
    assert len(edits) == 2

    path, code = read("🛡️presentation-gate/🦀️.rs")
    code = once(code, """    pub fn pending_presented(&self, witness: &PreparedPresenterWitness) -> Option<&PreparedRenderPacket> {""",
    """    /// ♻️ Returns the pending packet only to the transaction holding its presenter witness.
    pub fn abort_presented(&mut self, witness: &PreparedPresenterWitness) -> Option<PreparedRenderPacket> {
        self.pending_presented(witness)?;
        self.abort_pending()
    }

    pub fn pending_presented(&self, witness: &PreparedPresenterWitness) -> Option<&PreparedRenderPacket> {""")
    edits[path] = code.encode()

    path, code = read("🎬️present-step-inner/🦀️.rs")
    code, removed = re.subn(r"^ +cursor\.frame\.packet = self\.gate\.abort_pending\(\);\n(?: +cursor\.witness = None;\n)?","",code,flags=re.M)
    assert removed == 19, removed
    code = once(code, """            AppPresentPhase::Aborted => {
                if !self.engine.close_active_candidate_step(&mut self.gpu)? {
                    return Ok(AppPresentStep::Pending);
                }
                if let Some(gpu_cursor) = cursor.gpu_cursor.as_mut() {
                    gpu_cursor.begin_close();
                    if !gpu_cursor.close_step() {
                        return Ok(AppPresentStep::Pending);
                    }
                    cursor.gpu_cursor = None;
                    return Ok(AppPresentStep::Pending);
                }""", """            AppPresentPhase::Aborted => {
                if let Some(gpu_cursor) = cursor.gpu_cursor.as_mut() {
                    gpu_cursor.begin_close();
                    if !gpu_cursor.close_step() {
                        return Ok(AppPresentStep::Pending);
                    }
                    cursor.gpu_cursor = None;
                    return Ok(AppPresentStep::Pending);
                }
                if let Some(witness) = cursor.witness.as_ref() {
                    if cursor.frame.packet.is_some() && self.gate.pending_presented(witness).is_some() {
                        return Err("aborted presentation has two packet owners".to_owned());
                    }
                    if let Some(packet) = self.gate.abort_presented(witness) {
                        cursor.frame.packet = Some(packet);
                    }
                    cursor.witness = None;
                }
                if !self.engine.close_active_candidate_step(&mut self.gpu)? {
                    return Ok(AppPresentStep::Pending);
                }""")
    for where in ("submit","acknowledgement"):
        code = once(code,f'                let raster_witness = cursor.raster_witness.ok_or_else(|| "raster operation witness was missing before {where}".to_string())?;',
                          f'''                let Some(raster_witness) = cursor.raster_witness else {{
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("raster operation witness was missing before {where}".to_owned());
                }};''')
    edits[path] = code.encode()

    final = {**manifest,"id":name,"parent":{"name":parent+".zip","sha256":parent_sha}}
    final["dispatch_stage"] = {"name":marker+".zip","sha256":marker_sha}
    final["outputs"] = {**manifest["outputs"],**{path:sha(body) for path,body in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result,"x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(final,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")]
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(edits))
