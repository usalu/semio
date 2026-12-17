"""📷 Stage mounted camera work guarded by the original Canvas source claim."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-canvas-mounted-camera-prepare-dec13"
parent, checksum = sys.argv[1:]
archive = generated / (parent + ".zip")
assert sha256(archive.read_bytes()).hexdigest() == checksum
with ZipFile(archive) as base:
    manifest = json.loads(base.read("stage.json"))
    pointer, = (p for p in manifest["bases"] if p.endswith("🪪️pointer/🦀️.rs") and "source-acquire" in p)
    preparation, = (p for p in manifest["bases"] if p.endswith("🎬️canvas-frame-acceptance/🧰️preparation/🦀️.rs"))
    acceptance, = (p for p in manifest["bases"] if p.endswith("🎭️scene-state/🎬️canvas-frame-acceptance/🦀️.rs"))
    scene_state, = (p for p in manifest["bases"] if p.endswith("🎯️targets/🧊️wgpu/🎭️scene-state/🦀️.rs"))
    parents = {p: base.read("tree/" + p) for p in (pointer, preparation, acceptance, scene_state)}
    assert all(sha256(data).hexdigest() == manifest["outputs"][p] for p, data in parents.items())

def replace(data, old, new):
    assert data.count(old) == 1, old
    return data.replace(old, new)

module = pointer.removesuffix("🦀️.rs") + "📷️camera/🦀️.rs"
assert module not in manifest["bases"] and len(module.encode("utf-16-le")) // 2 <= 256
begin_marker = b"    /// \xf0\x9f\x93\xb8 Captures the accepted base"
source = parents[preparation]
start = source.index(begin_marker)
end = source.index(b"        use CanvasScenePrepareBegin", start)
source = source[:start] + "    /// 🪪 Borrows the identity of this unpublished update.\n    pub fn owner(&self) -> Option<&ScenePointerTarget> {\n        self.update.as_ref().map(|update| &update.owner)\n    }\n\n    /// 📌 Returns the mounted candidate revisions captured at admission.\n    pub fn source_stamp(&self) -> Option<CanvasScenePrepareStamp> {\n        self.source_stamp\n    }\n\n    /// 📸 Captures the accepted base for an ordinary preparation.\n    pub fn begin_original(owner:&mut Option<ScenePointerTarget>,scene:&UiComponentSceneNode,inner:Rect,\n        effect:&mut RetainedAllocationEffect<'_>)\n        -> Result<(CanvasScenePrepareBegin,RetainedCloneProgress),ValueError> {\n        Self::begin_with_source_original(owner,scene,inner,None,effect)\n    }\n\n    /// 🪪 Seals a mounted candidate revision together with the privately owned camera base.\n    pub fn begin_with_source_original(owner:&mut Option<ScenePointerTarget>,scene:&UiComponentSceneNode,inner:Rect,\n        source_stamp:Option<CanvasScenePrepareStamp>,effect:&mut RetainedAllocationEffect<'_>)\n        -> Result<(CanvasScenePrepareBegin,RetainedCloneProgress),ValueError> {\n".encode() + source[end:]
stamp_marker = b"const PREPARE_FIELDS:"
source = replace(source, stamp_marker, "/// 🪪 Pins a camera draft to the exact mounted candidate revision.\n#[derive(Clone, Copy, PartialEq, Eq)]\npub struct CanvasScenePrepareStamp {\n    pub document_generation: u64,\n    pub content_revision: u64,\n}\n\n".encode()+stamp_marker)
source = replace(source, b"    controller_source: Option<(usize,usize)>,", b"    source_stamp: Option<CanvasScenePrepareStamp>,\n    controller_source: Option<(usize,usize)>,")
source = replace(source, b"update:Some(update), controller_source, field", b"update:Some(update), source_stamp, controller_source, field")
acceptance_source=replace(parents[acceptance],b"CanvasScenePrepareBegin,CanvasScenePrepareStep,CanvasSceneUpdatePrepare",b"CanvasScenePrepareBegin,CanvasScenePrepareStamp,CanvasScenePrepareStep,CanvasSceneUpdatePrepare")
root_marker=b"pub use canvas_frame_acceptance::{CanvasScenePrepareBegin,CanvasScenePrepareStep,CanvasSceneUpdatePrepare};"
root=replace(parents[scene_state],root_marker,
    b"pub use canvas_frame_acceptance::{CanvasScenePrepareBegin,CanvasScenePrepareStamp,CanvasScenePrepareStep,CanvasSceneUpdatePrepare};")
body = {
    pointer: parents[pointer] + '\n#[path = "📷️camera/🦀️.rs"]\npub mod camera;\n'.encode(),
    preparation: source,
    acceptance: acceptance_source,
    scene_state: root,
    module: (ticket / "canvas-mounted-camera-prepare-dec13.rs").read_bytes(),
}
index = dict(version=1, id=name, lane="agent",
             parent=dict(name=parent+".zip", sha256=checksum),
             bases={**{p:manifest["bases"][p] for p in parents}, module:None},
             dependencies={p:manifest["outputs"][p] for p in parents},
             requires=["original mounted pointer and private painter assembly"])
entries = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/"+p:source for p,source in body.items()}}
parse = "\n".join(f"mod source_{k} {{\n{text.decode()}\n}}" for k, text in enumerate(body.values()))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
               input=parse,text=True,check=True)
result = generated / (name + ".zip")
with ZipFile(result, "w") as stage:
    for key, data in sorted(entries.items()):
        stage.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
with ZipFile(result) as stage:
    assert stage.testzip() is None
print(name, sha256(result.read_bytes()).hexdigest())
