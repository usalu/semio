"""👁️ Stage Viewer delivery of one mounted generation through the paired Canvas2d adapter."""
import hashlib
import json
from pathlib import Path
import zipfile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=generated/"draw-viewer-consumer-peer-dec12.zip"
sha=lambda data: hashlib.sha256(data).hexdigest()
assert sha(source.read_bytes())=="aed9de04998f7b9a39a4d156d601fa1f26cf62cc88042504f7d2a4d2e8c678ca"

with zipfile.ZipFile(source) as archive:
    manifest=json.loads(archive.read("manifest.json"))
    entries=dict(manifest["entries"])
    for row in sorted(manifest["matches"],key=lambda row:row["hlc"]):
        entries[row["path"]]=row
    canvas_path,app_path=sorted(manifest["live"])
    assert canvas_path.endswith("/🖼️canvas/🦀️.rs") and app_path.endswith("/👁️viewer/🦀️.rs")
    local_canvas,local_app=(archive.read("live/0"),archive.read("live/1"))
    bases={canvas_path:"1645310ea0ee1d9959049e4b947a2026b90103844bac240ccf98663b72b9edd9",app_path:"88c41a2b060f620a2ff44b7ea5f42fb0f4a3d737d0b74ecf51030af2172260b3"}
    for path, digest in bases.items():
        assert entries[path]["sha256"]==digest and sha(archive.read("peer/"+digest))==digest
    peer_canvas=archive.read("peer/"+bases[canvas_path]).decode()
assert sha(local_canvas)==manifest["live"][canvas_path]=="9bfafe6fa4d6d294e36cbd69a0fd05e909bb0acee3a3673933555372522fdcbf"
assert sha(local_app)==manifest["live"][app_path]=="9fc21bf9d9ba14d2cebf82b317e517a4f816e5c82d0a3bf2c17e9dac769c326a"
app=local_app.decode()
first=app.index("semio_s_artifact_draw_drawing_scene_mounted::with_viewer_lane(")
last=app.index("\n                });",first)
call=(ticket/"draw-viewer-paired-consumer-call-dec12.rs").read_text().rstrip()
app=app[:first]+call+app[last:]
canvas=local_canvas.decode()
first=canvas.index("/// 🚚 Projects the exact mounted lane")
last=canvas.index("/// 👁️ Read-only scene with measured initial fitting",first)
canvas=canvas[:first]+(ticket/"draw-viewer-paired-consumer-canvas-dec12.rs").read_text()+canvas[last:]
signature="pub fn render_with_camera("
start=canvas.index(signature)
end=canvas.index("\n}",start)+2
peer_start=peer_canvas.index(signature)
peer_end=peer_canvas.index("\n}",peer_start)+2
canvas=canvas[:start]+peer_canvas[peer_start:peer_end]+canvas[end:]
identity="draw-viewer-paired-consumer-dec12"
target=generated/(identity+".zip")
with zipfile.ZipFile(target,"x") as archive:
    for path,value in ((canvas_path,canvas),(app_path,app)):
        archive.writestr(zipfile.ZipInfo("tree/"+path),value.encode(),compress_type=zipfile.ZIP_DEFLATED)
    archive.writestr("stage.json",json.dumps({"version":1,"id":identity,"title":"Render Viewer Layers With Paired Raster Sources","bases":bases,"deletes":[]},ensure_ascii=False))
print(sha(target.read_bytes()),manifest["eventCount"])
