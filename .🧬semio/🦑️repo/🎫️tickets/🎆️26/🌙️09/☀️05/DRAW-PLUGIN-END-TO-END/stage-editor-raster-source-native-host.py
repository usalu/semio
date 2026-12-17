from pathlib import Path
import difflib,sys
ticket=Path(sys.argv[1])
wgpu=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu")
changes={}
def edit(path,replacements):
 old=path.read_text()
 new=changes.get(path,old)
 for before, after in replacements:
  assert new.count(before)==1,(str(path),before,new.count(before))
  new=new.replace(before,after,1)
 changes[path]=new
edit(wgpu/"🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs",[
 ('pub struct CanvasImageFieldJson {\n    #[serde(default)]\n    pub src: Option<String>,','pub struct CanvasImageFieldJson {\n    #[serde(default)]\n    pub asset_id: Option<String>,\n    #[serde(default)]\n    pub src: Option<String>,'),
])
edit(wgpu/"🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs",[
 ('    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.layers_json).unwrap_or_default();','''    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.layers_json).unwrap_or_default();
    #[derive(serde::Deserialize)]
    struct RasterSource<'a>(#[serde(borrow)] std::borrow::Cow<'a, str>, #[serde(borrow)] std::borrow::Cow<'a, str>);
    let raster_sources: Vec<RasterSource<'_>> = canvas.raster_sources_json.as_deref()
        .and_then(|json| serde_json::from_str(json).ok()).unwrap_or_default();
    let mut sources = std::collections::BTreeMap::new();
    for RasterSource(asset, source) in raster_sources {
        if sources.insert(asset, source).is_some() {
            sources.clear();
            break;
        }
    }'''),
 ('            render_canvas_scene_node(scene, layer, &viewport, inner, &mut order, ctx);','''            let image_source = layer.image.as_ref().and_then(|image| match image.asset_id.as_deref() {
                Some(asset) => sources.get(asset).map(std::borrow::Cow::as_ref),
                None => image.src.as_deref(),
            });
            render_canvas_scene_node(scene, layer, image_source, &viewport, inner, &mut order, ctx);'''),
])
edit(wgpu/"🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs",[
 ('|| layer.image.as_ref().and_then(|image| image.src.as_deref()).is_some_and(|src| !src.is_empty())','|| layer.image.as_ref().is_some_and(|image| image.asset_id.is_some() || image.src.as_deref().is_some_and(|src| !src.is_empty()))'),
 ('fn render_canvas_scene_node(scene: &UiComponentSceneNode, layer: &CanvasLayer, viewport:','fn render_canvas_scene_node(scene: &UiComponentSceneNode, layer: &CanvasLayer, image_source: Option<&str>, viewport:'),
 ('    if let Some(src) = layer.image.as_ref().and_then(|image| image.src.as_deref()).filter(|src| src.starts_with("data:")) {','    if let Some(src) = image_source.filter(|src| src.starts_with("data:")) {'),
])
parts=[]
for p, new in changes.items():
 old=p.read_text()
 assert old != new and len(str(p).encode("utf-16-le"))//2 < 256,p
 parts.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
(ticket/"editor-raster-source-native-host.patch").write_text("".join(parts))
print("staged",len(changes),"files")
