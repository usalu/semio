"""🖌️ Stage atomic transient layer composition in the native Canvas renderer."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
capture=generated/"editor-vector-transport-peer-dec13.zip"
with ZipFile(capture) as archive:
    manifest=json.loads(archive.read("manifest.json"))
    heads=dict(manifest["entries"])
    heads.update((row["path"],row) for row in sorted(manifest["matches"],key=lambda row:row["hlc"]))
    path,=(path for path in heads if path.endswith("/🔷️shape-fills-and-render/🦀️.rs"))
    base=heads[path]["sha256"]
    source=archive.read("peer/"+base)
assert sha256(source).hexdigest()==base
body=source.decode()

a='    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default();'
assert body.count(a)==1
body=body.replace(a,'''    let layers: Vec<CanvasLayer> = match canvas.overlay_layers_json.as_deref().filter(|text| text.trim_start().starts_with('{')) {
        Some(frame) => {
            let committed = serde_json::from_str(&canvas.layers_json).unwrap_or_default();
            let hash = canvas.lanes.iter()
                .find(|lane| lane.lane == "layers" && lane.bytes as usize == canvas.layers_json.len())
                .map(|lane| lane.hash.as_str());
            if let Some(hash) = hash.filter(|hash| *hash == semio_ui_scene::scene_lane_hash(&canvas.layers_json)) {
                canvas_frame_layers(committed, frame, hash)
            } else {
                committed
            }
        }
        None => serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default(),
    };''')
a='//#region Canvas2d'
assert body.count(a)==1
body=body.replace(a,'''#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CanvasFrame {
    kind: String,
    base_hash: String,
    leading: Vec<CanvasLayer>,
    patches: Vec<CanvasFramePatch>,
    trailing: Vec<CanvasLayer>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CanvasFramePatch {
    id: String,
    #[serde(default, deserialize_with = "present_frame_field")]
    transform: Option<[f64; 6]>,
    #[serde(default, deserialize_with = "present_frame_field")]
    segments: Option<Vec<crate::canvas2d_paint::ScenePathSegment>>,
}

fn present_frame_field<'de, D, T>(source: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    T::deserialize(source).map(Some)
}

fn canvas_frame_layers(mut committed: Vec<CanvasLayer>, frame: &str, hash: &str) -> Vec<CanvasLayer> {
    let Ok(CanvasFrame { kind, base_hash, mut leading, patches, mut trailing }) = serde_json::from_str(frame)
        else { return committed };
    if kind != "canvas-frame-v1" || base_hash != hash
        || leading.iter().chain(&trailing).any(|record| record.id.is_empty()) {
        return committed;
    }
    if !patches.is_empty() {
        let mut by_id = std::collections::BTreeMap::new();
        for (index, record) in committed.iter().enumerate() {
            if record.id.is_empty() || by_id.insert(record.id.as_str(), index).is_some() {
                return committed;
            }
        }
        let mut unique = std::collections::BTreeSet::new();
        let indices = patches.iter().map(|patch| {
            if !unique.insert(patch.id.as_str()) || patch.transform.is_none() && patch.segments.is_none()
                || patch.transform.is_some_and(|matrix| matrix.iter().any(|value| !value.is_finite())) {
                return None;
            }
            by_id.get(patch.id.as_str()).copied()
        }).collect::<Option<Vec<_>>>();
        let Some(indices) = indices else { return committed };
        for (index, patch) in indices.into_iter().zip(patches) {
            let record = &mut committed[index];
            if let Some(transform) = patch.transform { record.transform = Some(transform.into()); }
            if let Some(segments) = patch.segments { record.segments = Some(segments); }
        }
    }
    leading.reserve(committed.len() + trailing.len());
    leading.append(&mut committed);
    leading.append(&mut trailing);
    leading
}

'''+a)
stage={"id":"wgpu-canvas-gesture-frame-dec13","title":"Compose Digest-Bound Canvas Gesture Frames in Paint Order","bases":{path:base},"deletes":[]}
output=generated/(stage["id"]+".zip")
with ZipFile(output,"w",ZIP_DEFLATED) as archive:
    archive.writestr(ZipInfo("stage.json"),json.dumps(stage,ensure_ascii=False),compress_type=ZIP_DEFLATED)
    archive.writestr(ZipInfo("tree/"+path),body,compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(output.read_bytes()).hexdigest(),"renderer":sha256(body.encode()).hexdigest(),"base":base}))
