from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-mounted-payload-install-dec13"
parent=generated/"wgpu-twelve-stage-composed-dec13.zip"
parent_hash="d309c6a9c9b72b4486274a651600863646cd6e05f9898e734f39708b2c39813e"
assert sha256(parent.read_bytes()).hexdigest()==parent_hash
with ZipFile(parent) as z:
    index=json.loads(z.read("stage.json"))
    paths=[next(p for p in index["bases"] if p.endswith(suffix)) for suffix in
           ("🎁️frame-output/🦀️.rs", "scene-interaction/🦀️.rs")]
    original={p:z.read("tree/"+p) for p in paths}

def replace(text, old, new):
    assert text.count(old)==1, (old,text.count(old))
    return text.replace(old,new,1)

out, host=paths
output=original[out].decode()
output=replace(output, '''    /// 📥 Transfers a paid paint payload into the frame.
    pub fn install(&mut self, payload: Box<dyn SceneFrameEffects>) -> Result<(), Box<dyn SceneFrameEffects>> {
        if self.sealed || self.retiring || self.payload.is_some() {''','''    pub fn can_install(&self) -> bool {
        !self.sealed && !self.retiring && self.payload.is_none()
    }

    /// 📥 Transfers a paid paint payload into the frame.
    pub fn install(&mut self, payload: Box<dyn SceneFrameEffects>) -> Result<(), Box<dyn SceneFrameEffects>> {
        if !self.can_install() {''')
anchor="    pub fn get_mut<T: SceneFrameEffects>"
output=replace(output,anchor,'''    /// 🤲 Transfers an admitted typed owner from its original slot.
    pub fn install_from<T: SceneFrameEffects>(&mut self, payload: &mut Option<Box<T>>) -> bool {
        if !self.can_install() { return false; }
        let Some(payload) = payload.take() else { return false; };
        self.payload = Some(payload);
        true
    }

'''+anchor)

interaction=original[host].decode()
anchor="    /// 📥 Admits one already-owned scene or returns it untouched."
interaction=replace(interaction,anchor,'''    fn can_push(&self) -> bool {
        !self.closing && !self.prepared && !self.failed && self.preparing == 0 && self.len < CANVAS_FRAME_SLOTS
    }

'''+anchor)
interaction=replace(interaction,
    "if self.closing || self.prepared || self.failed || self.preparing != 0 || self.len == CANVAS_FRAME_SLOTS { return Err(payload); }",
    "if !self.can_push() { return Err(payload); }")
anchor="impl SceneFrameEffects for CanvasMountedFrameEffects {"
interaction=replace(interaction,anchor,(ticket/"canvas-mounted-payload-install-dec13.rs").read_text()+"\n"+anchor)
anchor="pub use canvas_mounted_frame_effects::{CanvasMountedFrameEffects,"
interaction=replace(interaction,anchor,"pub use canvas_mounted_frame_effects::{CanvasMountedInstallStep, install_mounted_canvas_payload};\n"+anchor)

sources={out:output.encode(),host:interaction.encode()}
bases={p:index["bases"][p] for p in paths}
manifest=dict(version=1,id=name,lane="agent",title="Install Funded Mounted Canvas Payloads Atomically",
    bases=bases, dependencies={p:dict(stage=parent.stem,sha256=sha256(original[p]).hexdigest()) for p in paths})
entries={"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),
         **{"tree/"+p:data for p,data in sources.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as z:
    for key,value in sorted(entries.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as z:
    assert z.testzip() is None
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=paths),ensure_ascii=False))
print(sha256(destination.read_bytes()).hexdigest())
