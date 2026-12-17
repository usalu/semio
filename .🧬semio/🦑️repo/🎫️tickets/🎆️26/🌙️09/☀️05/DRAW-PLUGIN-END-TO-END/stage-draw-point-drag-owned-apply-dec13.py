"""📦 Transfer the already owned path replacement into Draw's mutation candidate."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-point-drag-sparse-diff-dec13.zip"
peer=root/"draw-point-drag-owned-apply-peer-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="02860e25bd7a6723c9c6741c4250eae02cfadb02db70c4c2cdcdbf84c6228ee3"
assert sha256(peer.read_bytes()).hexdigest()=="a21487ec751df0d543c2f948e4a0b8fc54315bc0c90f937e61958fe62f11f3b1"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
guards=json.loads((root/"draw-mounted-static-path-cache-guards-dec13.json").read_text())

with ZipFile(peer) as archive:
    evidence=json.loads(archive.read("manifest.json"))
    heads=dict(evidence["entries"])
    heads.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
    path,=set(evidence["live"])-set(guards)
    assert path.endswith("/🧩️mutation-candidate/🦀️.rs") and path not in stage["bases"]
    guards[path]=stage["bases"][path]="4a8253ae00f4cbc1bd6af4767a366e41b4288945fc7e0ff062ba85e580daca37"
    assert set(guards)==set(evidence["live"])
    for file,expected in guards.items():
        row=heads.get(file,{})
        current=row.get("sha256") if row.get("operation")=="put" else None
        assert current==expected,(file,current,expected)
        if current is not None:
            assert sha256(archive.read("peer/"+current)).hexdigest()==expected
    old=archive.read("peer/"+guards[path]).decode()

before="""        for entry in outcome.diff().layers.iter().flat_map(|delta| delta.modified.iter()) {
            let mut fault = None;
            let found = semio_s_artifact_draw_drawing_model::update_layer_in_tree(&mut source.layers, &entry.id, &mut |layer| {
                if let Some(transform) = entry.patch.transform.as_ref() {
                    semio_s_artifact_draw_drawing_model::layer_base_mut(layer).transform = transform.clone();
                }
                if let Some(segments) = entry.patch.path_segments.as_ref() {
                    match layer {
                        DrawingLayerNode::Path(path) => retired.push(std::mem::replace(&mut path.segments, segments.clone())),
"""
after="""        let (diff, _) = outcome.into_parts();
        for entry in diff.layers.into_iter().flat_map(|delta| delta.modified) {
            let mut patch = entry.patch;
            let mut fault = None;
            let found = semio_s_artifact_draw_drawing_model::update_layer_in_tree(&mut source.layers, &entry.id, &mut |layer| {
                if let Some(transform) = patch.transform.take() {
                    semio_s_artifact_draw_drawing_model::layer_base_mut(layer).transform = transform;
                }
                if let Some(segments) = patch.path_segments.take() {
                    match layer {
                        DrawingLayerNode::Path(path) => retired.push(std::mem::replace(&mut path.segments, segments)),
"""
assert old.count(before)==1
entries["tree/"+path]=old.replace(before,after).encode()
stage["id"]="draw-point-drag-owned-apply-dec13"
stage["title"]="Adopt Owned Draw Path Replacements Without Cloning"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
assert len(stage["bases"])==47 and len(guards)==66
(root/"draw-point-drag-owned-apply-guards-dec13.json").write_text(json.dumps(guards,ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"]),
    "owner":sha256(entries["tree/"+path]).hexdigest(),"guards":len(guards),"events":evidence["eventCount"]}))
