"""🪟 Join the Editor pair owner, caller, borrowed adapter and native frame renderer."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
inputs={
    "draw-editor-stable-pair-dec13.zip":"581a20f01a53ca44a57f0dc13dfcb36ea79826db498383a7ffa0b27ff1edb511",
    "draw-editor-gesture-frame-dec13.zip":"0be3992dd1f259cbd05f5e999717d2e5a5ec297dc9f06af2fb9856a7f55fa283",
    "canvas-borrowed-lanes-r2-dec12.zip":"af8a48620538622a8159898f688a075dbcaa503971dd8963a43cebd93c2dbbb1",
    "wgpu-canvas-gesture-frame-dec13.zip":"1f2567c5cf9ea599c1d7921d49965436f8c13e1b1510b7c15dd6d3275a075dc5",
}
def load(name):
    file=generated/name
    assert sha256(file.read_bytes()).hexdigest()==inputs[name]
    with ZipFile(file) as archive:
        stage=json.loads(archive.read("stage.json"))
        assert not stage["deletes"]
        return stage,{"tree/"+path:archive.read("tree/"+path) for path in stage["bases"]}

owner,entries=load("draw-editor-stable-pair-dec13.zip")
sender,bodies=load("draw-editor-gesture-frame-dec13.zip")
canvas,=(name for name in bodies if "/✏️editor/" in name and name.endswith("/🖼️canvas/🦀️.rs"))
assert owner["bases"][canvas[5:]]==sender["bases"][canvas[5:]]
assert sha256(entries[canvas]).hexdigest()=="dd00df94aa484751234a148b9ce6afccd56d608a058ee5146f5be92bdfb83305"
entries[canvas]=bodies[canvas]
app,=(name for name in entries if "/✏️editor/" in name and name.endswith("/🖥️play-app/🦀️.rs"))
body=entries[app].decode()
line,=(line for line in body.splitlines() if "DRAWING_PLAY_BODY_COMPOSITE =>" in line)
updated="""        DRAWING_PLAY_BODY_COMPOSITE => semio_s_artifact_draw_drawing_scene_mounted::with_editor_visual(
            doc.render_operation(),
            |plan, revision, fresh, pair, artboard| {
                let idle = DrawingGesturePreview::default();
                let (layers, sources) = pair.map_or((None, None), |pair| (Some(pair.layers), Some(pair.raster_sources)));
                canvas_window::render_with_layers(
                    plan, revision, document, config, if fresh { preview } else { &idle }, active_utility,
                    if fresh { selection } else { &[] }, if fresh { point_selection } else { &[] },
                    layers, sources, artboard, view_state,
                )
            },
        ),"""
assert "drawing_scene_mounted::with_visual(" in line
entries[app]=body.replace(line,updated).encode()
for name in ("canvas-borrowed-lanes-r2-dec12.zip","wgpu-canvas-gesture-frame-dec13.zip"):
    stage,bodies=load(name)
    assert not (set(stage["bases"]) & set(owner["bases"]))
    owner["bases"].update(stage["bases"])
    entries.update(bodies)

owner["id"]="draw-editor-paired-gesture-frame-dec13"
owner["title"]="Paint Stable Editor Layers With Digest-Bound Gesture Frames"
entries["stage.json"]=json.dumps(owner,ensure_ascii=False).encode()
output=generated/(owner["id"]+".zip")
with ZipFile(output,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(output.read_bytes()).hexdigest(),"app":sha256(entries[app]).hexdigest(),"paths":len(owner["bases"])}))
