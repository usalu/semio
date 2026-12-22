from pathlib import Path
import base64
import json
import os

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
module = next(root.glob("*framework/*products/*os/*modules/*renderer/*engine/*targets/*wgpu/*renderer/*presentation-raster/*native-asset-stream/*data-url/🦀️.rs"))
fixture = json.loads((module.parent / "🧪️tests" / "🔣️.json").read_text())
asset = next(root.glob("*framework/*modules/*assets/*abbau-aufbau/*forest-left.glb"))
out = ticket / "🗑️generated" / "data-url-decoder"
out.mkdir(parents=True, exist_ok=True)
(out / "asset.url").write_text("data:model/gltf-binary;base64," + base64.b64encode(asset.read_bytes()).decode())

def quoted(value): return json.dumps(value, ensure_ascii=False)

lines = [f'#[path = {quoted(os.path.relpath(module, out))}] mod data_url;', 'use data_url::DataUrlCursor;', 'fn decode(uri: &str, max: usize, page: usize) -> Result<Vec<u8>, &\'static str> { let mut cursor = DataUrlCursor::new(uri, max, page)?; let mut bytes = Vec::new(); while let Some(part) = cursor.next(uri)? { assert!(part.len() <= page); bytes.extend(part); } Ok(bytes) }', 'fn main() {']
for case in fixture["valid"]:
    expected = list(bytes.fromhex(case["hex"]))
    lines.append(f'assert_eq!(decode({quoted(case["uri"])}, 1024, 9).unwrap(), {expected});')
for uri in fixture["invalid"]:
    lines.append(f'assert!(decode({quoted(uri)}, 1024, 9).is_err());')
lines.extend([f'let asset = include_bytes!({quoted(os.path.relpath(asset, out))});', 'let uri = include_str!("asset.url");', 'assert!(uri.len() > 2048); assert_eq!(decode(uri, asset.len(), 16384).unwrap(), asset);', 'assert!(decode(uri, asset.len()-1, 16384).is_err());', 'let mut cursor = DataUrlCursor::new(uri, asset.len(), 16384).unwrap(); assert_eq!(cursor.next(uri).unwrap().unwrap().len(), 16384);', 'println!("fixture cases and {}-byte multi-page GLB decoded", asset.len());', '}'])
(out / "probe.rs").write_text("\n".join(lines) + "\n")
print(out.relative_to(root))
