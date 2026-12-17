"""🖼️ Stage Canvas raster order and clip cleanup for failed admissions."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-order-and-cleanup-dec13"
parent = "wgpu-mounted-canvas-retained-scene-clip-candidate-dec13"
expected = "a193f8f45c8cd5b88a29b45d3e0628505affe37a9d3c778898c114cd9751afa5"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes()) == expected
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    peer_path = generated / (parent + "-member-decode-1810-dependencies-peer.zip")
    with ZipFile(peer_path) as current:
        comparison = json.loads(current.read("manifest.json"))
        lane, = comparison["guardFailures"]
        assert lane.endswith("🎬️scene/🛤️lanes/🟦️.ts")
        original, revised = comparison["guardFailures"][lane]
        assert original == manifest["bases"][lane] == manifest["outputs"][lane]
        assert sha(source.read("tree/" + lane)) == original
        lane_code = current.read("peer/" + revised).decode()
        assert sha(lane_code.encode()) == revised
        assert "sceneOverlayLaneWire" in lane_code
        edits[lane] = lane_code
    bases = {**manifest["bases"], lane: revised}

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path,data.decode()

    path, code = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    code = once(code, '    if let Some(src) = image_source.filter(|src| src.starts_with("data:")) {',
                      '    let raster_result = image_source.filter(|src| src.starts_with("data:")).map_or(Ok(()), |src| {')
    code = once(code, """        }
    }
    if clip_bands.is_some() {
        ctx.draw.end_clip();
    }
    if let Some(clipped) = clipped {
        clipped.close(ctx.draw);
        order.vectors = false;
    }
    Ok(())
}""", """        }
        Ok(())
    });
    if clip_bands.is_some() {
        ctx.draw.end_clip();
    }
    if let Some(clipped) = clipped {
        clipped.close(ctx.draw);
        order.vectors = false;
    }
    raster_result
}""")
    edits[path] = code

    path, code = read("🔷️shape-fills-and-render/🦀️.rs")
    old = """                    let h = layer.height as f32 * viewport.zoom;
                    ctx.draw.push_raster_quad(&key,"""
    new = """                    let h = layer.height as f32 * viewport.zoom;
                    order.quad(ctx.draw);
                    ctx.draw.push_raster_quad(&key,"""
    assert code.count(old) == 2
    code = code.replace(old, new)
    assert code.count("""                    order.quad(ctx.draw);
                    ctx.draw.push_raster_quad(&key,""")==2
    code = once(code, "                let mut order = self.order.take().ok_or(CanvasCandidatePaintError::InvalidPlan)?;\n                for _ in 0..1 {",
                      "                let order = self.order.as_mut().ok_or(CanvasCandidatePaintError::InvalidPlan)?;\n                for _ in 0..1 {")
    code = once(code, "viewport, inner, &mut order, ctx, requests, isolated_node).map_err", "viewport, inner, order, ctx, requests, isolated_node).map_err")
    code = once(code, "                self.order = Some(order);\n            }", "            }")
    edits[path] = code

    updated = {**manifest, "bases": bases, "id": name, "parent": {"name": packed.name, "sha256": expected}}
    updated["outputs"] = {**manifest["outputs"], **{path: sha(code.encode()) for path,code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(updated,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")].encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(edits))
