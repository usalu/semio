from pathlib import Path
import hashlib, json, zipfile

root = Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END'
base = Path('🧰️framework/🔨️modules/🖱️ui')
paths = {
    'rust': base / '🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs',
    'document': base / '🎬️scene/📄️documents/🟦️.ts',
    'lanes': base / '🎬️scene/🛤️lanes/🟦️.ts',
    'catalog': base / '🧬️contract/🧵️retained/🎬️scene/🧾️typed/📇️catalog.json',
    'handoff': base / '🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs',
    'fixture': base / '🎬️scene/🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json',
    'wire_test': base / '🧪️tests/🔬️targets-wgpu-component-ui-ui-node-wire-format/🦀️.rs',
    'reconcile_test': base / '🧪️tests/🌳️document-tree-reconcile/🦀️.rs',
    'camera_test': Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/📷️wgpu-canvas2d-camera/🦀️.rs'),
    'canvas_test': Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs'),
}
source = {k: (root / p).read_text() for k, p in paths.items()}
result = dict(source)
def change(k, old, new):
    assert result[k].count(old) == 1, (k, old)
    result[k] = result[k].replace(old, new, 1)

change('rust', '    pub layers_json: String,', '    pub layers_json: String,\n    #[serde(default, skip_serializing_if = "Option::is_none")]\n    pub overlay_layers_json: Option<String>,')
change('rust', 'zoom, layers_json, framing: None', 'zoom, layers_json, overlay_layers_json: None, framing: None')
change('rust', '    layers_json: String,\n    framing:', '    layers_json: String,\n    #[serde(default)]\n    overlay_layers_json: Option<String>,\n    framing:')
change('rust', '        value_push(&mut entries, "layersJson", &self.layers_json);', '        value_push(&mut entries, "layersJson", &self.layers_json);\n        value_push_option(&mut entries, "overlayLayersJson", &self.overlay_layers_json);')
change('rust', '            layers_json: value_decode(&entries, "layersJson")?,', '            layers_json: value_decode(&entries, "layersJson")?,\n            overlay_layers_json: value_decode_option(&entries, "overlayLayersJson")?,')
change('rust', '    RasterSources,\n}', '    RasterSources,\n    OverlayLayers,\n}')
change('rust', '[&str; 3] = ["toolRunTrace", "layers", "rasterSources"]', '[&str; 4] = ["toolRunTrace", "layers", "rasterSources", "overlayLayers"]')
change('rust', '[&str; 3] = ["toolRunTrace", "layersJson", "rasterSourcesJson"]', '[&str; 4] = ["toolRunTrace", "layersJson", "rasterSourcesJson", "overlayLayersJson"]')
change('rust', '[&str; 3] = ["framework.scene.canvas2d.toolRunTrace", "framework.scene.canvas2d.layers", "framework.scene.canvas2d.rasterSources"]', '[&str; 4] = ["framework.scene.canvas2d.toolRunTrace", "framework.scene.canvas2d.layers", "framework.scene.canvas2d.rasterSources", "framework.scene.canvas2d.overlayLayers"]')
change('rust', '[bool; 3] = [true, false, true]', '[bool; 4] = [true, false, true, true]')
change('rust', '[Self; 3] = [Self::ToolRunTrace, Self::Layers, Self::RasterSources]', '[Self; 4] = [Self::ToolRunTrace, Self::Layers, Self::RasterSources, Self::OverlayLayers]')
change('rust', '            Self::RasterSources => scene.raster_sources_json.take(),', '            Self::RasterSources => scene.raster_sources_json.take(),\n            Self::OverlayLayers => scene.overlay_layers_json.take(),')
change('rust', '            Self::RasterSources => scene.raster_sources_json = Some(payload),', '            Self::RasterSources => scene.raster_sources_json = Some(payload),\n            Self::OverlayLayers => scene.overlay_layers_json = Some(payload),')
change('document', '  readonly layersJson: string;', '  readonly layersJson: string;\n  readonly overlayLayersJson?: string | null;')
change('lanes', '  { lane: "rasterSources", field: "rasterSourcesJson", bodyKey: "framework.scene.canvas2d.rasterSources", optional: true },', '  { lane: "rasterSources", field: "rasterSourcesJson", bodyKey: "framework.scene.canvas2d.rasterSources", optional: true },\n  { lane: "overlayLayers", field: "overlayLayersJson", bodyKey: "framework.scene.canvas2d.overlayLayers", optional: true },')
change('handoff', '        ui_scene::Canvas2dSceneLane::RasterSources => std::mem::swap(&mut scene.raster_sources_json, source),', '        ui_scene::Canvas2dSceneLane::RasterSources => std::mem::swap(&mut scene.raster_sources_json, source),\n        ui_scene::Canvas2dSceneLane::OverlayLayers => std::mem::swap(&mut scene.overlay_layers_json, source),')
for key in ('wire_test', 'reconcile_test', 'camera_test', 'canvas_test'):
    change(key, 'raster_sources_json: None, lanes: Vec::new()', 'raster_sources_json: None, overlay_layers_json: None, lanes: Vec::new()')
fixture = json.loads(result['fixture'])
lane = {'lane': 'overlayLayers', 'field': 'overlayLayersJson', 'bodyKey': 'framework.scene.canvas2d.overlayLayers', 'optional': True}
fixture['lanes'].append(lane)
payload = '[{"id":"overlay-ä"}]'
encoded = payload.encode()
h = 0xcbf29ce484222325
for byte in encoded:
    h = ((h ^ byte) * 0x100000001b3) & 0xffffffffffffffff
fixture['roundTrip']['assembled']['overlayLayersJson'] = payload
fixture['roundTrip']['laneTexts'][lane['bodyKey']] = payload
fixture['roundTrip']['spine']['lanes'].append({'lane': lane['lane'], 'bytes': len(encoded), 'hash': f'{h:016x}'})
result['fixture'] = json.dumps(fixture, ensure_ascii=False, indent=2) + '\n'
catalog = json.loads(result['catalog'])
fields = catalog['records']['Canvas2dScene']['fields']
assert ['overlayLayersJson', '?text'] not in fields
fields.insert(fields.index(['layersJson', 'text']) + 1, ['overlayLayersJson', '?text'])
result['catalog'] = json.dumps(catalog, ensure_ascii=False, indent=2) + '\n'
out = ticket / '🗑️generated/wgpu-canvas-overlay-schema-dec13.zip'
out.parent.mkdir(exist_ok=True)
with zipfile.ZipFile(out, 'w', compression=zipfile.ZIP_DEFLATED) as z:
    for k, path in paths.items():
        z.writestr('tree/' + str(path), result[k])
    z.writestr('guards.json', json.dumps({str(paths[k]): hashlib.sha256(source[k].encode()).hexdigest() for k in paths}, ensure_ascii=False, indent=2))
print(out, hashlib.sha256(out.read_bytes()).hexdigest())
