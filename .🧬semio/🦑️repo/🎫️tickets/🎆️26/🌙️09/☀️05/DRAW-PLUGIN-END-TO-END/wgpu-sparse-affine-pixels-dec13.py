"""🧪 Produce sparse frame geometry with the staged composer and product path geometry."""
from hashlib import sha256
from pathlib import Path
import subprocess
from zipfile import ZipFile

root=Path.cwd()
ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
assert sha256((generated/"editor-sparse-native-frame-input-dec13.json").read_bytes()).hexdigest()=="d4b23bdb8b6ff83f32fdbc5685427b10a9153c03a36ce6f94fc2d0fed586da52"
archive=generated/"wgpu-draw-sparse-frame-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest()=="5c62de30c573d2e301e0edd62dc3e80dcb59ee16bdadcb8be200caa2b806b8be"
with ZipFile(archive) as z:
    name,=(n for n in z.namelist() if n.startswith("tree/"))
    body=z.read(name).decode()
actual=body[body.index("#[derive(serde::Deserialize)]"):body.index("//#region Canvas2d",body.index("#[derive(serde::Deserialize)]"))]
paint=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs"
program=r'''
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
 let mut bad:serde_json::Value=serde_json::from_str(frame).unwrap();
 bad["patches"][0]["segmentEdits"][0]["index"]=999.into();
 let mut source:serde_json::Value=serde_json::from_str(layers).unwrap();
 let affine=source[0]["transform"].clone();
 source[1]["transform"]=affine.clone();
 let transformed=source.to_string();
 let transformed_hash=format!("{:016x}",transformed.bytes().fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(b)).wrapping_mul(0x100000001b3)));
 let mut patch:serde_json::Value=serde_json::from_str(frame).unwrap();
 patch["baseHash"]=transformed_hash.clone().into();
 let mut moved=affine.as_array().unwrap().clone();
 moved[4]=serde_json::json!(9.0); moved[5]=serde_json::json!(9.0);
 patch["patches"][0]["transform"]=moved.into();
 let mut result=serde_json::Map::new();
 for (name,data,f,h) in [("affine_base",transformed.as_str(),None,transformed_hash.as_str()),("affine_patch",transformed.as_str(),Some(patch.to_string()),transformed_hash.as_str()),("affine_double_control",transformed.as_str(),Some(patch.to_string()),transformed_hash.as_str())] {
  let committed:Vec<CanvasLayer>=serde_json::from_str(data).unwrap();
  let records=if let Some(f)=f {canvas_frame_layers(committed,&f,h)} else {committed};
  let record=records.iter().find(|r|r.id=="shape").unwrap();
  let camera=canvas2d_paint::Affine::camera(-10.,-10.,0.5,0.,0.,64.,64.);
  let node=canvas2d_paint::Affine::node(record.transform.as_deref());
  let map=if name=="affine_double_control" {node.then(node).then(camera)} else {node.then(camera)};
  let contours=canvas2d_paint::flatten(record.segments.as_deref().unwrap(),&map);
  let traps=canvas2d_paint::fill_trapezoids(&contours,canvas2d_paint::FillRule::of(None),(0.,64.));
  let polygons:Vec<_>=traps.iter().map(|t|t.corners()).collect();
  result.insert(name.to_string(),serde_json::json!(polygons));
 }
 println!("{}",serde_json::Value::Object(result));
}
'''
out=generated/"spix-affine"
out.mkdir(exist_ok=True)
entry=out/"main.rs"
entry.write_text("#[path="+chr(34)+str(paint)+chr(34)+"] mod canvas2d_paint;\n"+actual+program)
cached=(generated/"pc/semio_s_artifact_draw_drawing_scene_mounted.rsp").read_text().splitlines()
args=["--edition=2024","-A","warnings","-C","debuginfo=0",str(entry),"-o",str(out/"w")]
for flag,value in zip(cached,cached[1:]):
    if flag=="-L" or flag=="--extern" and value.startswith("serde_json="):
        args.extend((flag,value))
compiler=["repo","tools","exec","--light","rustc","--"]
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build/serde")
ver=None
for candidate in sorted(cache.glob("*/out/*.rmeta")):
    if "serde_derive-" in subprocess.check_output([*compiler,"-Zls=all",str(candidate)],text=True): ver=candidate
assert ver
args.extend(("--extern","serde="+str(ver),"--extern","serde="+str(ver.with_suffix(".rlib"))))
rsp=out/"w.rsp"
rsp.write_text("\n".join(args))
subprocess.run([*compiler,"@"+str(rsp)],check=True)
result=subprocess.check_output([str(out/"w"),str(generated/"editor-sparse-native-frame-input-dec13.json")],text=True)
(generated/"wgpu-sparse-affine-polygons-dec13.json").write_text(result)
print(result)
