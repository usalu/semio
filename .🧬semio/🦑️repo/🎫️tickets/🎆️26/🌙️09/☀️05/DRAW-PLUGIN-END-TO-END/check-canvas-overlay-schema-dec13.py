from pathlib import Path
from zipfile import ZipFile
import json, sqlite3, subprocess, sys

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
with ZipFile(out / 'wgpu-canvas-overlay-schema-dec13.zip') as archive:
    def get(suffix):
        return archive.read(next(n for n in archive.namelist() if n.endswith(suffix))).decode()
    source = get('🔲️canvas2d-scene/🦀️.rs')
    fixture = json.loads(get('🚚️canvas2d-scene-lanes/🔣️.json'))
    lane_source = source[source.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Canvas2dSceneLane'):source.index('//#endregion 🔖️Canvas2dScene')]
    all_rust = [archive.read(n).decode() for n in archive.namelist() if n.endswith('.rs')]

roundtrip = fixture['roundTrip']
with sqlite3.connect(':memory:') as db:
    assert db.execute('select json_extract(value, "$.id") from json_each(?)', (roundtrip['assembled']['overlayLayersJson'],)).fetchone()[0] == 'overlay-ä'
for lane, manifest in zip(fixture['lanes'], roundtrip['spine']['lanes']):
    data = roundtrip['laneTexts'][lane['bodyKey']].encode()
    digest = 0xcbf29ce484222325
    for byte in data:
        digest = ((digest ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    assert manifest == {'lane': lane['lane'], 'bytes': len(data), 'hash': f'{digest:016x}'}
rust = '''#[derive(Default)] pub struct Canvas2dScene { pub layers_json:String, pub overlay_layers_json:Option<String>, pub raster_sources_json:Option<String>, pub tool_run_trace:Option<String> }
''' + lane_source + '''
#[test] fn exact_scene_lane_roundtrip() {
 let mut scene=Canvas2dScene { layers_json:"[]".into(), overlay_layers_json:Some("[{\\"id\\":\\"overlay-ä\\"}]".into()), ..Default::default() };
 let lane=Canvas2dSceneLane::from_name("overlayLayers").unwrap();
 assert_eq!(lane.field(),"overlayLayersJson"); assert_eq!(lane.body_key(),"framework.scene.canvas2d.overlayLayers"); assert!(lane.optional());
 let data=lane.take(&mut scene).unwrap(); assert_eq!(data,"[{\\"id\\":\\"overlay-ä\\"}]"); assert!(scene.overlay_layers_json.is_none());
 lane.put(&mut scene,data); assert!(scene.overlay_layers_json.is_some());
}
'''
binary = out / ('overlay-lane.exe' if sys.platform == 'win32' else 'overlay-lane')
try:
    parsed = '\n'.join('mod input_' + str(i) + ' {\n' + s + '\n}' for i, s in enumerate(all_rust))
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'], input=parsed, text=True, check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)], input=rust, text=True, check=True)
    subprocess.run([str(binary.resolve()), '--nocapture'], check=True)
finally:
    binary.unlink(missing_ok=True)
print('SQLite', sqlite3.sqlite_version, 'matched the neutral UTF-8 fixture and all lane hashes')
