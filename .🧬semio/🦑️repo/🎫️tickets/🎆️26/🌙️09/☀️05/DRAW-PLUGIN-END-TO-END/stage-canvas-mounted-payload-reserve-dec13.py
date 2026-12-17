from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-payload-reservation-dec13"
parent=generated/"wgpu-canvas-prepaint-original-loan-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="a852951ebe5e8a21ead8cada319ab9ebc7a51565e434ebcdfef1527bf8447961"
with ZipFile(parent) as archive:
    index=json.loads(archive.read("stage.json"))
    path,=[p for p in index["bases"] if p.endswith("scene-interaction/🦀️.rs")]
    original=archive.read("tree/"+path)
source=original.decode()
def replace(text,old,new):
    assert text.count(old)==1,(old,text.count(old))
    return text.replace(old,new,1)
anchor="pub struct CanvasGroupedMountedScene {"
at=source.index(anchor)
if source[:at].endswith("\n"):
    at=source.rfind("\n/// ",0,at)
    if at<0: at=source.index(anchor)-1
    assert source[at:source.index(anchor)].count("\n")<=2
source=source[:at]+"\n"+(ticket/"canvas-mounted-payload-reserve-dec13.rs").read_text()+source[at:]
anchor="pub use canvas_mounted_frame_effects::{CanvasMountedInstallStep, install_mounted_canvas_payload};"
source=replace(source,anchor,anchor+"\npub use canvas_mounted_frame_effects::{CanvasMountedPainterSlot,reserve_canvas_mounted_container};")
bases={path:index["bases"][path]}
stage=dict(version=1,id=name,lane="agent",title="Reserve Canvas Payload Backing Before Installation",bases=bases,
    dependencies={path:dict(stage=parent.stem,sha256=sha256(original).hexdigest())})
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),"tree/"+path:source.encode()}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as archive:
    for p,data in sorted(entries.items()):
        archive.writestr(ZipInfo(p),data,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(sha256(destination.read_bytes()).hexdigest())
