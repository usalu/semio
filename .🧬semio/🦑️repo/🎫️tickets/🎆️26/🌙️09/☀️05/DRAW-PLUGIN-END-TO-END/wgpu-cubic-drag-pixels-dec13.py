"""🧪 Produce cubic drag geometry from the native command frame."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
from zipfile import ZipFile

root = Path.cwd()
ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
fixture = generated / "editor-cubic-drag-frame-dec13.json"
receipt_bytes = (generated / "editor-native-node-command-receipt-dec13.json").read_bytes()
receipt = json.loads(receipt_bytes)
data = json.loads(fixture.read_bytes())
assert data["commandReceiptSha256"] == sha256(receipt_bytes).hexdigest()
assert receipt == {"id": "curve", "target": {"index": 1, "point": "control1"}, "world": [20, 10], "from": [10, 20], "to": [20, 30], "committed": 1, "cancelled": 0}
base = next(layer for layer in json.loads(data["new"][0]) if layer["id"] == receipt["id"])
patch = json.loads(data["sparseFrame"])["patches"]
assert len(patch) == 1 and patch[0]["id"] == receipt["id"]
edits = patch[0]["segmentEdits"]
assert len(edits) == 1 and edits[0]["index"] == receipt["target"]["index"]
before = base["segments"][edits[0]["index"]]
after = edits[0]["segment"]
assert before["ctrl1"] == receipt["from"] and after["ctrl1"] == receipt["to"]
assert {**before, "ctrl1": receipt["to"]} == after
archive = generated / "wgpu-draw-sparse-frame-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest() == "5c62de30c573d2e301e0edd62dc3e80dcb59ee16bdadcb8be200caa2b806b8be"
with ZipFile(archive) as z:
    name, = (n for n in z.namelist() if n.startswith("tree/"))
    body = z.read(name).decode()
actual = body[body.index("#[derive(serde::Deserialize)]"):body.index("//#region Canvas2d", body.index("#[derive(serde::Deserialize)]"))]
paint = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs"
program = r'''
#[derive(serde::Deserialize)]
struct CanvasLayer {
 id:String,
 #[serde(default)] transform:Option<Vec<f64>>,
 #[serde(default)] segments:Option<Vec<canvas2d_paint::ScenePathSegment>>,
}
fn main() {
 let input:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
 let layers=input["new"][0].as_str().unwrap();
 let frame=input["sparseFrame"].as_str().unwrap();
 let hash=format!("{:016x}",layers.bytes().fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(b)).wrapping_mul(0x100000001b3)));
 let parsed:serde_json::Value=serde_json::from_str(frame).unwrap();
 assert_eq!(parsed["baseHash"],hash);
 let edit=&parsed["patches"][0]["segmentEdits"][0];
 assert_eq!(edit["index"],1);
 let mut bad=parsed.clone();
 bad["patches"][0]["segmentEdits"][0]["index"]=999.into();
 let mut result=serde_json::Map::new();
 for (name,f) in [("base",None),("sparse",Some(frame.to_owned())),("bad",Some(bad.to_string()))] {
  let committed:Vec<CanvasLayer>=serde_json::from_str(layers).unwrap();
  let records=if let Some(f)=f {canvas_frame_layers(committed,&f,&hash)} else {committed};
  let record=records.iter().find(|r|r.id=="curve").unwrap();
  assert_eq!(record.transform.as_deref().unwrap(),[2.,0.,0.,1.,-29.,-20.]);
  let camera=canvas2d_paint::Affine::camera(0.,0.,1.,0.,0.,64.,64.);
  let map=canvas2d_paint::Affine::node(record.transform.as_deref()).then(camera);
  let contours=canvas2d_paint::flatten(record.segments.as_deref().unwrap(),&map);
  let traps=canvas2d_paint::fill_trapezoids(&contours,canvas2d_paint::FillRule::of(None),(0.,64.));
  result.insert(name.to_string(),serde_json::json!(traps.iter().map(|t|t.corners()).collect::<Vec<_>>()));
 }
 result.insert("pixel".into(),input["pixel"].clone());
 println!("{}",serde_json::Value::Object(result));
}
'''
out = generated / "spix-cubic"
out.mkdir(exist_ok=True)
entry = out / "main.rs"
entry.write_text('#[path="' + str(paint) + '"] mod canvas2d_paint;\n' + actual + program)
cached = (generated / "pc/semio_s_artifact_draw_drawing_scene_mounted.rsp").read_text().splitlines()
args = ["--edition=2024", "-A", "warnings", "-C", "debuginfo=0", str(entry), "-o", str(out / "w")]
for flag, value in zip(cached, cached[1:]):
    if flag == "-L" or flag == "--extern" and value.startswith("serde_json="):
        args.extend((flag, value))
compiler = ["repo", "tools", "exec", "--light", "rustc", "--"]
cache = Path(".cache/b/r/m/u/l/p43afb/debug/build/serde")
ver = None
for candidate in sorted(cache.glob("*/out/*.rmeta")):
    if "serde_derive-" in subprocess.check_output([*compiler, "-Zls=all", str(candidate)], text=True):
        ver = candidate
assert ver
args.extend(("--extern", "serde=" + str(ver), "--extern", "serde=" + str(ver.with_suffix(".rlib"))))
rsp = out / "w.rsp"
rsp.write_text("\n".join(args))
subprocess.run([*compiler, "@" + str(rsp)], check=True)
result = subprocess.check_output([str(out / "w"), str(fixture)], text=True)
(generated / "wgpu-cubic-drag-polygons-dec13.json").write_text(result)
print(result)
