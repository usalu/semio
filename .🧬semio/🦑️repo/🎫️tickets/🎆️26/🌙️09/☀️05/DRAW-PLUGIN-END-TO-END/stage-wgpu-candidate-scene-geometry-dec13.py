"""🔎 Validate nested Canvas geometry using its exact primary paint walk."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).parent/"🗑️generated"
name="wgpu-canvas-candidate-scene-geometry-dec13"
parent="wgpu-mounted-canvas-dock-present-validation-candidate-dec13"
expected="821a0b8c60a7dfdfa387ec979b2690a2ae198992177b3d22b5d107a5e0e4804f"
packed=generated/(parent+".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code,before,after):
    assert code.count(before)==1,(before,code.count(before))
    return code.replace(before,after,1)

bases,dependencies,edits={},{},{}
assert sha(packed.read_bytes())==expected
with ZipFile(packed) as stage, ZipFile(generated/(parent+"-final-peer.zip")) as capture:
    manifest=json.loads(stage.read("stage.json"))
    guard=json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    def read(suffix):
        path,=(p for p in manifest["bases"] if p.endswith(suffix))
        bases[path]=manifest["bases"][path]
        assert guard["effective"].get(path,{}).get("sha256")==bases[path]
        data=stage.read("tree/"+path)
        dependencies[path]=sha(data)
        assert dependencies[path]==manifest["outputs"][path]
        return path,data.decode()

    path,code=read("⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs")
    code=once(code,"// #region engine", """/// 🎯 Replays the primary paint origin from the mounted root to the scene.
fn primary_scene_paint_rect(tree: &UiTree, id: NodeId, viewport: semio_ui_theme::geometry::Rect) -> Option<semio_ui_theme::geometry::Rect> {
    use semio_ui_wgpu_engine_surface::RETAINED_PAINT_DEPTH_CREDITS;

    let root = tree.root?;
    let mut ancestors = [None; RETAINED_PAINT_DEPTH_CREDITS - 1];
    let mut count = 0;
    let mut child = id;
    while child != root {
        if tree.overlay_walk_origin(child).is_some() { return None; }
        let parent = tree.node(child)?.parent?;
        *ancestors.get_mut(count)? = Some(parent);
        count += 1;
        child = parent;
    }
    let mut origin = (0.0, 0.0);
    for ancestor in ancestors[..count].iter().rev().copied() {
        let ancestor = ancestor?;
        if !tree.disclosure_open(ancestor).unwrap_or(true) { return None; }
        origin = tree.child_walk_origin(ancestor, origin)?;
    }
    let slot = semio_ui_wgpu_hosting::scene_slots::scene_slot_for_node(tree, id, origin.0 + viewport.x, origin.1 + viewport.y)?;
    let rect = slot.rect;
    (rect.w > 0.0 && rect.h > 0.0 && [rect.x, rect.y, rect.x + rect.w, rect.y + rect.h].into_iter().all(f32::is_finite)).then_some(rect)
}

// #region engine""")
    start=code.index("    /// 🪪 Checks the mounted source against the sealed candidate tree itself.")
    end=code.index("    /// 📄 Returns the revision",start)
    method=code[start:end]
    method=once(method,"Checks the mounted source against the sealed candidate tree itself.","Checks the mounted source and resolves its primary paint rect in the sealed candidate tree.")
    method=once(method,"candidate_component_scene_content_matches(","candidate_component_scene_primary_rect(")
    method=once(method,"painted_extent: (f32, f32),","viewport: semio_ui_theme::geometry::Rect,")
    method=once(method,") -> bool {",") -> Option<semio_ui_theme::geometry::Rect> {")
    method=once(method,"window.viewport == painted_extent","window.viewport == (viewport.w, viewport.h)")
    assert method.count("else { return false };")==3
    method=method.replace("else { return false };","else { return None };")
    method=once(method,"layout_publication_epoch() != layout_epoch { return false }","layout_publication_epoch() != layout_epoch { return None }")
    method=once(method,"        node.key.borrowed() == source.key","        if node.key.borrowed() == source.key")
    method=once(method,"&& scene.surface_id == source.surface_id\n    }",
        "&& scene.surface_id == source.surface_id {\n            return primary_scene_paint_rect(&window.tree, node_id, viewport);\n        }\n        None\n    }")
    edits[path]=code[:start]+method+code[end:]

    path,code=read("🖱️scene-interaction/🦀️.rs")
    assert code.count("matches_primary_document_rect")==3
    code=code.replace("matches_primary_document_rect","matches_primary_scene_rect")
    code=once(code,"Accepts only a primary full-viewport payload with a proved paint route.","Accepts only the primary payload whose painted bounds match its current scene slot.")
    code=once(code,"            if !matches_dock_viewport(viewport, &owner.window_id) || !payload.matches_primary_scene_rect(viewport.rect()) { return false }",
        "            if !matches_dock_viewport(viewport, &owner.window_id) { return false }")
    code=once(code,"            if !engine.candidate_component_scene_content_matches(witness, &source, (viewport.rect().w, viewport.rect().h), claim.node, claim.document_generation, claim.content_revision, claim.source_stamp, claim.tree_incarnation, claim.layout_epoch) { return false }",
        """            let Some(rect) = engine.candidate_component_scene_primary_rect(witness, &source, viewport.rect(), claim.node, claim.document_generation, claim.content_revision, claim.source_stamp, claim.tree_incarnation, claim.layout_epoch) else { return false; };
            if !payload.matches_primary_scene_rect(rect) { return false }""")
    edits[path]=code

index=dict(version=1,id=name,lane="agent",parent=dict(name=packed.name,sha256=expected),
    bases=bases,dependencies=dependencies,
    requires=["exercise nested primary Scene geometry against presented GPU output and account final bounded validation work"])
out=generated/(name+".zip")
with ZipFile(out,"x") as archive:
    entries={"stage.json":json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),
        **{"tree/"+p:code.encode() for p,code in edits.items()}}
    for key,value in sorted(entries.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(name,sha(out.read_bytes()),len(edits))
