#!/usr/bin/env python3
"""🩹️ Small fixes of the first-wave review (notes-review-first-wave-2026-12-23.md). `--check` writes nothing."""
import sys
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
A = ROOT / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
E = A / "✏️editor"
C = E / "🎮️commands"
SURFACE = ROOT / "🧰️framework/🔨️modules/🗺️surface/🎨️paint"
RENDERER = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
WGPU = RENDERER / "⚙️EngineCanvas/🎯️targets/🧊️wgpu"
EDITS = []


def edit(path, old, new, count=1):
    EDITS.append((path, old, new, count))


delete = C / "🗑️delete-layer/🦀️.rs"
edit(delete, "use semio_s_artifact_raster_raster_mutations::RasterMutation;\n", "use semio_s_artifact_raster_raster_mutations::RasterMutation;\nuse semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset;\n")
edit(delete, "use semio_s_artifact_raster_raster_model::find_layer;\n", "use semio_s_artifact_raster_raster_model::{find_layer, layer_node_id, RasterLayerNode};\nuse std::collections::BTreeSet;\n")
edit(delete, "/// 🕹️ Deletes the layer; framework", """/// 🔎️ Collects the image keys the layers and masks of `layers` show, leaving out the subtree of `skipped`.
fn image_keys<'a>(layers: &'a [RasterLayerNode], skipped: Option<&str>, keys: &mut BTreeSet<&'a str>) {
    for layer in layers.iter().filter(|layer| Some(layer_node_id(layer)) != skipped) {
        let (image, mask, children) = match layer {
            RasterLayerNode::Pixel { image_key, mask, .. } => (image_key.as_deref(), mask.as_ref(), None),
            RasterLayerNode::Group { children, mask, .. } => (None, mask.as_ref(), Some(children)),
            RasterLayerNode::Adjustment { .. } => (None, None, None),
        };
        keys.extend(image.into_iter().chain(mask.and_then(|mask| mask.image_key.as_deref())));
        if let Some(children) = children {
            image_keys(children, skipped, keys);
        }
    }
}

/// 🧹️ Removes `layer_id` and then the images only its subtree showed, so they stop counting against the document.
fn removal(document: &RasterSnapshot, layer: &RasterLayerNode) -> Vec<RasterMutation> {
    let layer_id = layer_node_id(layer);
    let (mut shown, mut kept) = (BTreeSet::new(), BTreeSet::new());
    image_keys(std::slice::from_ref(layer), None, &mut shown);
    image_keys(&document.layers, Some(layer_id), &mut kept);
    let mut mutations = vec![RasterMutation::DeleteLayer(layer_delete::mutation::DeleteLayer { layer_id: layer_id.to_string() })];
    mutations.extend(shown.difference(&kept).filter(|key| document.assets.contains_key(key)).map(|key| RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id: (*key).to_string() })));
    mutations
}

/// 🕹️ Deletes the layer; framework""")
edit(delete, """    if find_layer(&document.layers, &payload.layer_id).is_none() {
        return Ok(Emit::default());
    }
    Ok(Emit { artifact_mutations: vec![RasterMutation::DeleteLayer(layer_delete::mutation::DeleteLayer { layer_id: payload.layer_id.clone() })], ..Default::default() })
""", """    let Some(layer) = find_layer(&document.layers, &payload.layer_id) else {
        return Ok(Emit::default());
    };
    Ok(Emit { artifact_mutations: removal(document, layer), ..Default::default() })
""")

for name in ("➕️add-layer", "📥️drop-layer-kind"):
    path = C / name / "🦀️.rs"
    edit(path, "    let layer = create_layer_of_kind(&payload.kind);\n", """    let mut layer = create_layer_of_kind(&payload.kind);
    if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { width, height, .. } = &mut layer {
        (*width, *height) = (Some(document.canvas.width), Some(document.canvas.height));
    }
""")

edit(C / "👣️nudge-layer/🦀️.rs", "require_layer_edit(&snapshot.layers, layer_id, false)?;", "require_layer_edit(&snapshot.layers, layer_id, true)?;")
edit(C / "🔀️transform-layer/🦀️.rs", "require_layer_edit(&snapshot.layers, &payload.layer_id, false)?;", "require_layer_edit(&snapshot.layers, &payload.layer_id, true)?;")

edit(C / "🖌️set-paint-tool/🦀️.rs", '"gradientDither" => tools.gradient_dither = payload.value.as_bool()?,', '"gradientDither" => tools.gradient_dither = payload.value.as_bool().or_else(|| match payload.value.as_str()? {\n            "on" => Some(true),\n            "off" => Some(false),\n            _ => None,\n        })?,')

bridge = E / "🔁️action-bridge/🦀️.rs"
for name, variant in (("setFillTolerance", "SetFillTolerance"), ("setSelectionRadius", "SetSelectionRadius")):
    edit(bridge, f'"{name}" => RasterCommand::{variant}(decode(action, number_input(action, args)?)?),', f'"{name}" => RasterCommand::{variant}(decode(action, integral(number_input(action, args)?))?),')

edit(C / "🎯️select-pixels/🦀️.rs", 'if !descriptor.visible{return Err(refused("raster-selection-source-changed"));}', 'if !descriptor.visible{return Err(refused("raster.paint.layer-hidden"));}')

edit(E / "📋️clipboard/🗜️compressed/🦀️.rs", '"compressed clipboard PNG exceeds its output limit"', '"raster.clipboard.selection-too-large"')
edit(E / "📋️clipboard/📦️paged-output/🦀️.rs", '"compressed clipboard exceeds its output limit"', '"raster.clipboard.selection-too-large"')

pixel = C / "🖼️pixel-edit/🦀️.rs"
edit(pixel, 'invalid("Raster pixel selection extent changed")', 'invalid("raster.selection.extent-changed")')
edit(pixel, "8=>{let data=self.owned.as_mut().unwrap();data.rows.push(data.leaf.take().unwrap());let config_mutations=if matches!(self.route,Route::Fill|Route::Selection){crate::config::used_color(config)}else{Vec::new()};", "8=>{let data=self.owned.as_mut().unwrap();let leaf=data.leaf.take().unwrap();let config_mutations=published_config(self.route,&leaf,config);data.rows.push(leaf);")
edit(pixel, "fn holds_content(", """/// 🎚️ What one pixel edit changes in the session besides the document: a fill remembers its colour, an applied filter ends
/// the staged draft so it is not previewed twice, and a transform drops the pixel selection of the layer it reshaped.
fn published_config(route:Route,leaf:&RasterMutation,config:&RasterConfig)->Vec<RasterConfigMutation>{
 match(route,leaf){
  (Route::Fill|Route::Selection,_)=>crate::config::used_color(config),
  (Route::Filter,_)if crate::config::filter_draft_active(&config.filter_kind,config.filter_params())=>vec![RasterConfigMutation::SetFilterOptions(crate::config::SetFilterOptionsEdit{filter:config.filter_kind.clone(),params:crate::config::initial_filter_params(&config.filter_kind)})],
  (Route::Transform,RasterMutation::TransformImage(value))if config.pixel_selection.as_ref().is_some_and(|selection|selection.layer_id==value.layer_id&&selection.target=="pixels")=>vec![RasterConfigMutation::SetPixelSelection(crate::config::SetPixelSelectionEdit{selection:None})],
  _=>Vec::new(),
 }
}
fn holds_content(""")

retained = E / "🧵️retained-commands/🦀️.rs"
for tool in ("applyFilter", "transformImage"):
    edit(retained, f'ArtifactToolPublicationContract{{tool_id:"{tool}",lanes:&[ArtifactToolPublicationLane::Artifact]}},', f'ArtifactToolPublicationContract{{tool_id:"{tool}",lanes:&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config]}},')
edit(E / "🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs", '"fillRegion"|"fillSelection"=>&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config][..],_=>&[ArtifactToolPublicationLane::Artifact][..]};assert!(RasterPixelEditJobFactory', '_=>&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config][..]};assert!(RasterPixelEditJobFactory')

notices = A / "🧬️schema/📢️fault-notices/🦀️.rs"
edit(notices, '            ("raster.paint.alpha-locked",', '            ("raster.selection.extent-changed", LocalizedLabel::native("The selection no longer fits the image because its size changed. Deselect and select again.", "Die Auswahl passt nicht mehr zum Bild, weil sich dessen Größe geändert hat. Auswahl aufheben und neu auswählen.")),\n            ("raster.paint.alpha-locked",')

storage = E / "🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs"
edit(storage, """    if let Some(RasterLayerNode::Pixel { width: Some(old_width), height: Some(old_height), .. }) = find_layer(&snapshot.layers, layer_id) {
        if area(width, height) <= area(*old_width, *old_height) {
            return Ok(());
        }
    }
    admit_new_image(snapshot, width, height, locale).map(|_| ())
""", """    let mut replaced = 0;
    if let Some(RasterLayerNode::Pixel { width: Some(old_width), height: Some(old_height), image_key, .. }) = find_layer(&snapshot.layers, layer_id) {
        if area(width, height) <= area(*old_width, *old_height) {
            return Ok(());
        }
        replaced = image_key.as_deref().and_then(|key| snapshot.assets.get(key)).and_then(|child| child.local_owner::<SemioImageSnapshot>()).map_or(0, |image| image_bytes(&image));
    }
    let raw = (width as usize).saturating_mul(height as usize).saturating_mul(4);
    admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| ())
""")

gesture = SURFACE / "✍️gesture/🦀️.rs"
edit(gesture, "        self.command.points=std::mem::take(&mut self.points);\n        Some(self.command)\n    }\n\n    /// 🧯️", """        self.command.points=std::mem::take(&mut self.points);
        if matches!(self.command.params,EditParams::Retouch{..}){self.command.points=fit_points(self.command.points,RETOUCH_POINT_CAP);}
        Some(self.command)
    }

    /// 🧯️""")
edit(gesture, "impl PaintGesture {\n", """/// ✉️ The samples one released retouch stroke may carry: its action holds 256 nodes, nine for the other arguments and two
/// per sample.
const RETOUCH_POINT_CAP:usize=120;

/// 🪢️ `points` simplified until at most `limit` remain: Ramer–Douglas–Peucker with a tolerance that doubles from a quarter
/// pixel, both ends kept.
fn fit_points(points:Vec<[f64;2]>,limit:usize)->Vec<[f64;2]>{
    if points.len()<=limit{return points;}
    let mut tolerance=0.25;
    loop{
        let fitted=simplified(&points,tolerance);
        if fitted.len()<=limit{return fitted;}
        tolerance*=2.0;
    }
}

/// 📐️ `points` without those closer than `tolerance` to the segment that replaces them.
fn simplified(points:&[[f64;2]],tolerance:f64)->Vec<[f64;2]>{
    let last=points.len()-1;
    let mut kept=vec![false;points.len()];
    (kept[0],kept[last])=(true,true);
    let mut spans=vec![(0,last)];
    while let Some((start,end))=spans.pop(){
        let (mut far,mut distance)=(start,0.0);
        for index in start+1..end{
            let ([x,y],[ax,ay],[bx,by])=(points[index],points[start],points[end]);
            let (dx,dy)=(bx-ax,by-ay);
            let along=if dx==0.0&&dy==0.0{0.0}else{(((x-ax)*dx+(y-ay)*dy)/(dx*dx+dy*dy)).clamp(0.0,1.0)};
            let away=(x-ax-along*dx).hypot(y-ay-along*dy);
            if away>distance{(far,distance)=(index,away);}
        }
        if distance>tolerance{kept[far]=true;spans.push((start,far));spans.push((far,end));}
    }
    points.iter().zip(kept).filter_map(|(point,keep)|keep.then_some(*point)).collect()
}

impl PaintGesture {
""")

paint2d = WGPU / "🖌️paint2d/🦀️.rs"
edit(paint2d, """    write_paint2d_edit(scene, &edit, input)?;
    with_raster_host_mut(&scene.host_id, |host| host.take_paint_edit());
    Ok(true)""", """    let published = write_paint2d_edit(scene, &edit, input);
    if !matches!(published, Err(semio_ui_action::BoundedActionFault::ItemCredits | semio_ui_action::BoundedActionFault::ByteCredits)) {
        with_raster_host_mut(&scene.host_id, |host| host.take_paint_edit());
    }
    published?;
    Ok(true)""")

attach = WGPU / "🧩️engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs"
edit(attach, """        for (key, bytes) in paint2d_asset_bytes(&paint.assets_json) {
            let _ = host.begin_upload_image_key(&key, &bytes);
        }
""", """        let previous = paint2d_asset_rows(cache.assets_json.as_deref().unwrap_or_default());
        let next = paint2d_asset_rows(&paint.assets_json);
        for key in previous.keys().filter(|key| !next.contains_key(*key)) {
            host.release_image_key(key);
        }
        for (key, row) in next.iter().filter(|(key, row)| previous.get(*key) != Some(*row)) {
            if let Some(bytes) = paint2d_asset_bytes(row) {
                let _ = host.begin_upload_image_key(key, &bytes);
            }
        }
""")
edit(attach, """/** 🖼️ `Paint2dScene.assets_json`'s `{ key: { mime, data } }` rows decoded to raw bytes — the wgpu
 * twin of `base64ToBytes(asset.data)` in `syncAll`'s asset loop. */
fn paint2d_asset_bytes(assets_json: &str) -> Vec<(String, Vec<u8>)> {
    let Ok(Value::Object(rows)) = serde_json::from_str::<Value>(assets_json) else {
        return Vec::new();
    };
    rows.into_iter()
        .filter_map(|(key, row)| {
            let data = row.get("data").and_then(Value::as_str)?;
            let payload = data.rsplit_once("base64,").map_or(data, |(_, tail)| tail);
            semio_framework_io_base64::base64_standard_decode(payload).ok().map(|bytes| (key, bytes))
        })
        .collect()
}
""", """/** 🖼️ `Paint2dScene.assets_json`'s `{ key: { mime, data } }` rows by key; empty when there are none. */
fn paint2d_asset_rows(assets_json: &str) -> serde_json::Map<String, Value> {
    match serde_json::from_str::<Value>(assets_json) {
        Ok(Value::Object(rows)) => rows,
        _ => serde_json::Map::new(),
    }
}

/** 🧊️ The raw bytes of one asset row — the wgpu twin of `base64ToBytes(asset.data)` in `syncAll`'s asset loop. */
fn paint2d_asset_bytes(row: &Value) -> Option<Vec<u8>> {
    let data = row.get("data").and_then(Value::as_str)?;
    let payload = data.rsplit_once("base64,").map_or(data, |(_, tail)| tail);
    semio_framework_io_base64::base64_standard_decode(payload).ok()
}
""")


def main():
    check = "--check" in sys.argv
    texts, failed = {}, []
    for path, old, new, count in EDITS:
        text = texts.get(path)
        if text is None:
            text = path.read_text(encoding="utf-8")
        if new in text:
            texts[path] = text
            continue
        if text.count(old) != count:
            failed.append(f"{path.relative_to(ROOT)}: {text.count(old)}x (want {count}): {old[:90]!r}")
            continue
        texts[path] = text.replace(old, new)
    for line in failed:
        print("FAIL", line)
    changed = [path for path, text in texts.items() if text != path.read_text(encoding="utf-8")]
    print(f"{len(changed)} files {'would change' if check else 'changed'}")
    for path in changed:
        print(" ", path.relative_to(ROOT))
        if not check and not failed:
            path.write_text(texts[path], encoding="utf-8")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
