"""🎟️ Stage responsive, disjoint grants for the native Canvas paint and producer turns."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-managed-grant-liveness-dec13"
parent = "wgpu-mounted-canvas-raster-order-and-cleanup-dec13"
expected = "9167d67439c38bd6470f7e0e6ba77fd88e713ac733b4dae525d914695d09a0ea"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes()) == expected
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    path, = (p for p in manifest["bases"] if p.endswith("📄️retained-document-consumer/🦀️.rs"))
    assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
    data = source.read("tree/" + path)
    assert sha(data) == manifest["outputs"][path]
    code = data.decode()
    code = once(code, "/// 🧮 Divides one turn between the retained frame and its original producer.",
                      "/// 🧮 Gives one lane the turn above the retained frame's quoted minimum.")
    code = once(code, """    let split=|whole:usize,required:usize| { let half=whole/2+usize::from(favor_frame && whole%2!=0); required.max(half) };
    let frame=G { maximum_items:split(total.maximum_items,quoted_frame.maximum_items), maximum_copy_bytes:split(total.maximum_copy_bytes,quoted_frame.maximum_copy_bytes),
        maximum_capacity_bytes:split(total.maximum_capacity_bytes,quoted_frame.maximum_capacity_bytes), maximum_release_bytes:split(total.maximum_release_bytes,quoted_frame.maximum_release_bytes), maximum_depth:total.maximum_depth };""",
              """    let frame = if favor_frame { total } else { G { maximum_depth: total.maximum_depth, ..quoted_frame } };""")
    code = once(code, """                        Ok(_) => cursor.native_favor_frame=!favor,""",
              """                        Ok(CanvasPartitionedFrameTurn::Complete)
                            if matches!(cursor.native_frame_paint, Some(semio_ui_wgpu_engine_surface::UiFrameStep::Pending))
                                && engine.paint_frame_progress(window_id) == progress_before =>
                        {
                            cursor.native_favor_frame = !favor;
                        }
                        Ok(_) => {},""")
    updated = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected}}
    updated["outputs"] = {**manifest["outputs"], path: sha(code.encode())}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(updated,ensure_ascii=False,sort_keys=True).encode()
            elif record == "tree/" + path:
                value = code.encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()))
