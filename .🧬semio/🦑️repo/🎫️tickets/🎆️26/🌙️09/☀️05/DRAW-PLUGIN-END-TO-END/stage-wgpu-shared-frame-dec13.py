"""🧩 Stage shared WGPU frame composition without editing live sources."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from hashlib import sha256
import json

ticket = Path(__file__).parent
source = ticket / "🗑️generated/draw-canvas-frame-validation-parity-dec13.zip"
out = ticket / "🗑️generated/wgpu-shared-frame-dec13.zip"
with ZipFile(source) as z:
    data = {n: z.read(n) for n in z.namelist()}
manifest = json.loads(data["stage.json"])
manifest["id"] = "wgpu-shared-frame-dec13"
manifest["title"] = "Share WGPU Canvas Frame Validation with Input"
base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
scenes = base + "🎞️Scenes/🎯️targets/🧊️wgpu/"
host = base + "📐️Canvas2dHost/🎯️targets/🧊️wgpu/🦀️.rs"
painter = scenes + "🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs"
state = scenes + "🗃️scene-state/🦀️.rs"
wire = scenes + "🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs"
gestures = scenes + "🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs"
input_file = scenes + "⌨️scene-input/🦀️.rs"
def read(path):
    return data.get("tree/"+path, Path(path).read_bytes()).decode()
def write(path, text):
    if path not in manifest["bases"]:
        manifest["bases"][path] = sha256(Path(path).read_bytes()).hexdigest()
    data["tree/"+path] = text.encode()
def replace(s, a, b):
    assert s.count(a) == 1, (a, s.count(a))
    return s.replace(a,b)
paint = read(painter)
a = paint.index("#[derive(serde::Deserialize)]")
b = paint.index("//#region Canvas2d", a)
validator = paint[a:b]
paint = paint[:a] + paint[b:]
start = paint.index("    let layers: Vec<CanvasLayer> = match canvas.overlay_layers_json")
end = paint.index("    #[derive(serde::Deserialize)]", start)
paint = paint[:start] + "    let layers = semio_renderer_wgpu_scene_state::canvas_scene_layers(scene);\n" + paint[end:]
paint = paint.replace("semio_renderer_wgpu_canvas2d_host::paint(scene, inner,", "semio_renderer_wgpu_canvas2d_host::paint(scene, &layers, inner,", 1)
paint = replace(paint, "        semio_renderer_wgpu_canvas2d_host::paint(scene, &layers, inner,", "        let layers = semio_renderer_wgpu_scene_state::canvas_scene_layers(scene);\n        semio_renderer_wgpu_canvas2d_host::paint(scene, &layers, inner,")
paint = replace(paint, "    semio_renderer_wgpu_canvas2d_host::paint(scene, inner,", "    semio_renderer_wgpu_canvas2d_host::paint(scene, &layers, inner,")
write(painter,paint)
validator = validator.replace("fn canvas_frame_layers(", "fn canvas_frame_layers(")
resolver = """
/// 🧩 Resolves the painted canvas layers and host metadata in one atomic decision.
pub fn canvas_scene_layers(scene: &UiComponentSceneNode) -> Vec<CanvasLayer> {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return Vec::new() };
    if canvas.snapshot.is_some() {
        return serde_json::from_str(&canvas.layers_json).unwrap_or_default();
    }
    match canvas.overlay_layers_json.as_deref().filter(|text| text.trim_start().starts_with('{')) {
        Some(frame) => {
            let committed = serde_json::from_str(&canvas.layers_json).unwrap_or_default();
            let hash = canvas.lanes.iter()
                .find(|lane| lane.lane == "layers" && lane.bytes as usize == canvas.layers_json.len())
                .map(|lane| lane.hash.as_str());
            if let Some(hash) = hash.filter(|hash| *hash == ui_scene::scene_lane_hash(&canvas.layers_json)) {
                canvas_frame_layers(committed, frame, hash)
            } else {
                committed
            }
        }
        None => serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default(),
    }
}

/// 🔧 Returns the first metadata record's utility, including an absent utility.
pub fn canvas_layers_utility(layers: &[CanvasLayer]) -> Option<&str> {
    layers.iter().find(|layer| layer.role.as_deref() == Some("meta")).and_then(|layer| layer.utility.as_deref())
}
"""
s = read(gestures)
a = s.index("pub fn canvas_active_utility(")
b = s.index("pub fn request_canvas_pointer", a)
s = s[:a] + validator + resolver + "\npub fn canvas_active_utility(scene: &UiComponentSceneNode) -> Option<String> {\n    canvas_layers_utility(&canvas_scene_layers(scene)).map(str::to_owned)\n}\n\n" + s[b:]
write(gestures,s)
s = read(state)
s = replace(s, "    canvas_active_utility, render_placeholder,", "    canvas_active_utility, canvas_layers_utility, canvas_scene_layers, render_placeholder,")
write(state,s)
s = read(wire)
s = replace(s, "    pub(crate) utility: Option<String>,", "    pub(crate) utility: Option<String>,\n    #[serde(default)]\n    pub gumball: Option<serde_json::Value>,")
write(wire,s)
s = read(host)
s = replace(s, 'pub fn armed(scene: &UiComponentSceneNode) -> bool {\n    semio_renderer_wgpu_scene_state::canvas_active_utility(scene).as_deref() == Some("transform")\n}', 'pub fn armed(layers: &[semio_renderer_wgpu_scene_state::CanvasLayer]) -> bool {\n    semio_renderer_wgpu_scene_state::canvas_layers_utility(layers) == Some("transform")\n}\n\nfn meta_from_layers(layers: &[semio_renderer_wgpu_scene_state::CanvasLayer]) -> Option<GumballMeta> {\n    let metadata: Option<Vec<_>> = layers.iter().map(|layer| layer.gumball.as_ref().map(|value| serde_json::from_value::<GumballMeta>(value.clone()).ok().map(Some)).unwrap_or(Some(None)).map(|gumball| (layer.role.as_deref(), gumball))).collect();\n    metadata?.into_iter().filter(|(role, _)| *role == Some("meta")).find_map(|(_, gumball)| gumball.filter(|gumball| gumball.active))\n}')
s = s.replace("    scene: &UiComponentSceneNode,\n    inner: Rect,\n    pointer_id:", "    scene: &UiComponentSceneNode,\n    layers: &[semio_renderer_wgpu_scene_state::CanvasLayer],\n    inner: Rect,\n    pointer_id:", 1)
s = s.replace("!armed(scene)", "!armed(layers)")
s = s.replace("scene.canvas_2d.as_ref().and_then(|canvas| parse_meta(canvas.layers_json.as_str()))", "meta_from_layers(layers)")
s = replace(s, "pub fn paint(scene: &UiComponentSceneNode, inner: Rect,", "pub fn paint(scene: &UiComponentSceneNode, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer], inner: Rect,")

write(host,s)
s = read(input_file)
s = replace(s, "    if let Some(handled) = semio_renderer_wgpu_canvas2d_host::pointer_button_into(scene, inner,", "    let layers = if down && button == 0 { semio_renderer_wgpu_scene_state::canvas_scene_layers(scene) } else { Vec::new() };\n    if let Some(handled) = semio_renderer_wgpu_canvas2d_host::pointer_button_into(scene, &layers, inner,")
s = replace(s, 'canvas_active_utility(scene).as_deref() == Some("transformMove")', 'semio_renderer_wgpu_scene_state::canvas_layers_utility(&layers) == Some("transformMove")')
write(input_file,s)
cargo = base.removesuffix("🧱️elements/") + "🎯️targets/🧊️wgpu/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml"
cargo = str(Path(cargo))
s = read(cargo)
s = replace(s, 'semio-ui-declaration = {', 'ui_scene = { path = "../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📦️packages/🦀️rust", package = "semio-ui-scene" }\nsemio-ui-declaration = {')
write(cargo, s)
lock = read("Cargo.lock")
a = lock.index('name = "semio-renderer-wgpu-scene-state"')
b = lock.index("\n[[package]]", a)
section = lock[a:b]
section = replace(section, ' "semio-ui-retained-tree",', ' "semio-ui-retained-tree",\n "semio-ui-scene",')
write("Cargo.lock", lock[:a] + section + lock[b:])
data["stage.json"] = json.dumps(manifest,ensure_ascii=False).encode()
with ZipFile(out,"w",ZIP_DEFLATED) as z:
    for name, value in data.items(): z.writestr(name,value)
print(out)
