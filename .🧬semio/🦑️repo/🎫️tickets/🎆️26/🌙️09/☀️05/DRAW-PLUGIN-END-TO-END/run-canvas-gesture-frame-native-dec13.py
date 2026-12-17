"""🧪 Exercise the exact staged Rust frame composer against a neutral fixture."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
source=generated/"wgpu-canvas-gesture-frame-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="1f2567c5cf9ea599c1d7921d49965436f8c13e1b1510b7c15dd6d3275a075dc5"
with ZipFile(source) as archive:
    member,=(name for name in archive.namelist() if name.startswith("tree/"))
    body=archive.read(member).decode()
start=body.index("#[derive(serde::Deserialize)]")
end=body.index("//#region Canvas2d",start)
actual=body[start:end]
fixture=ticket/"canvas-gesture-frame-cases-dec13.json"
test="""
#[derive(serde::Deserialize)]
struct CanvasLayer {
    id: String,
    #[serde(default)]
    groups: Vec<serde_json::Value>,
    #[serde(default)]
    transform: Option<Vec<f64>>,
    #[serde(default)]
    segments: Option<Vec<canvas2d_paint::ScenePathSegment>>,
}

mod canvas2d_paint {
    #[derive(serde::Deserialize)]
    pub struct ScenePathSegment {
        pub to: [f64;2],
    }
}

fn main() {
    let source=std::env::args().nth(1).unwrap();
    let data: serde_json::Value=serde_json::from_slice(&std::fs::read(source).unwrap()).unwrap();
    let hash=data["baseHash"].as_str().unwrap();
    for case in data["cases"].as_array().unwrap() {
        let base:Vec<CanvasLayer>=serde_json::from_value(data["layers"].clone()).unwrap();
        let layers=canvas_frame_layers(base,&case["frame"].to_string(),hash);
        let ids=layers.iter().map(|layer|layer.id.as_str()).collect::<Vec<_>>();
        let name=case["name"].as_str().unwrap();
        assert_eq!(serde_json::to_value(ids).unwrap(),case["expectedIds"],"{name}");
        let red=layers.iter().find(|layer|layer.id=="red").unwrap();
        let transform:Vec<f64>=serde_json::from_value(case["expectedRed"].clone()).unwrap();
        let endpoint:[f64;2]=serde_json::from_value(case["expectedRedEnd"].clone()).unwrap();
        assert_eq!(red.transform.as_ref().unwrap(),&transform,"{name}");
        assert_eq!(red.segments.as_ref().unwrap().last().unwrap().to,endpoint,"{name}");
        assert_eq!(serde_json::Value::Array(red.groups.clone()),data["layers"][0]["groups"],"{name}");
    }
    println!("{} neutral frames preserved order and committed groups",data["cases"].as_array().unwrap().len());
}
"""
out=generated/"cfram"
out.mkdir(exist_ok=True)
entry=out/"w.rs"
metadata = sys.argv[1:] == ["--metadata"]
if metadata:
    begin=body.index("    let layers: Vec<CanvasLayer> = match canvas.overlay_layers_json")
    end=body.index("    #[derive(serde::Deserialize)]",begin)
    adapter="fn read_layers(canvas: &semio_ui_scene::Canvas2dScene) -> Vec<CanvasLayer> {\n" + body[begin:end] + "layers\n}\n"
    entry=out/"m.rs"
    entry.write_text(actual + test.split("fn main()",1)[0] + adapter)
else:
    entry.write_text(actual+test)
cached=(generated/"pc/semio_s_artifact_draw_drawing_scene_mounted.rsp").read_text().splitlines()
args=["--edition=2024","-A","warnings","-C","debuginfo=0",str(entry),"-o",str(out/"w")]
for flag,value in zip(cached,cached[1:]):
    if flag=="-L" or flag=="--extern" and value.startswith("serde_json="):
        args.extend((flag,value))
compiler=["repo","tools","exec","--light","rustc","--"]
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build/serde")
ver=None
for candidate in sorted(cache.glob("*/out/*.rmeta")):
    deps=subprocess.check_output([*compiler,"-Zls=all",str(candidate)],text=True)
    if "serde_derive-" in deps: ver=candidate
assert ver is not None, "cached serde with derive"
args.extend(("--extern","serde="+str(ver),"--extern","serde="+str(ver.with_suffix(".rlib"))))
rsp=out/"w.rsp"
if metadata:
    path=generated/"vfr4"
    api=path/"libsemio_ui_scene.rmeta"
    assert api.is_file()
    args.extend(("--crate-type=lib","--emit=metadata","-Zno-codegen","-L","dependency="+str(path),"--extern","semio_ui_scene="+str(api)))
    index=args.index("-o")+1
    args[index]=str(out/"m.rmeta")
    rsp=out/"m.rsp"
rsp.write_text("\n".join(args))
subprocess.run([*compiler,"@"+str(rsp)],check=True)
if metadata:
    print("exact frame branch type-checked with paired R2 Canvas2dScene ABI")
else:
    subprocess.run([str(out/"w"),str(fixture)],check=True)
