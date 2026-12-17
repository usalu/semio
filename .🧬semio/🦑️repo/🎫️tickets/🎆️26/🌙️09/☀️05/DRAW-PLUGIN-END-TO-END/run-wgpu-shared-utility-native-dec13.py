"""🧪 Exercise the exact staged frame resolver against the shared utility fixture."""
from pathlib import Path
from zipfile import ZipFile
import subprocess

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
with ZipFile(generated / "wgpu-shared-frame-dec13.zip") as z:
    name, = (n for n in z.namelist() if n.endswith("canvas-gestures-input-kit-and-chrome/🦀️.rs"))
    body = z.read(name).decode()
start = body.index("#[derive(serde::Deserialize)]", body.index("pub const MAP_MARQUEE_THRESHOLD_PX"))
end = body.index("pub fn request_canvas_pointer", start)
actual = body[start:end]
paint = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs").read_text()
a = paint.index("#[derive(Clone, Debug, Default, Deserialize, PartialEq)]\n#[serde(rename_all = \"camelCase\")]\npub struct ScenePathSegment")
b = paint.index("\n}", a) + 2
segment = paint[a:b]
harness = r'''use serde::Deserialize;
mod canvas2d_paint { use serde::Deserialize; SEGMENT }
#[derive(Deserialize)]
struct CanvasLayer {
    #[serde(default)] id: String,
    #[serde(default)] role: Option<String>,
    #[serde(default)] utility: Option<String>,
    #[serde(default)] transform: Option<Vec<f64>>,
    #[serde(default)] segments: Option<Vec<canvas2d_paint::ScenePathSegment>>,
}
struct Lane { lane: String, bytes: u64, hash: String }
struct Canvas { layers_json: String, overlay_layers_json: Option<String>, lanes: Vec<Lane>, snapshot: Option<()> }
struct UiComponentSceneNode { canvas_2d: Option<Canvas> }
mod ui_scene {
    pub fn scene_lane_hash(text: &str) -> String {
        format!("{:016x}", text.bytes().fold(0xcbf29ce484222325u64,|h,b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3)))
    }
}
impl Canvas {
    fn folded_layers_json(&self) -> String {
        let mut base: Vec<serde_json::Value> = serde_json::from_str(&self.layers_json).unwrap();
        if let Some(extra) = &self.overlay_layers_json { if let Ok(mut extra) = serde_json::from_str::<Vec<serde_json::Value>>(extra) { base.append(&mut extra); } }
        serde_json::to_string(&base).unwrap()
    }
}
ACTUAL
fn main() {
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let mut base=Vec::new();
        if let Some(layer)=data["layers"][case["base"].as_str().unwrap()].as_object() { base.push(serde_json::Value::Object(layer.clone())); }
        base.push(data["layers"]["shape"].clone());
        let layers_json=serde_json::to_string(&base).unwrap();
        let hash=ui_scene::scene_lane_hash(&layers_json);
        let make_meta=|key: &str| if case.get(key).is_some() { let mut v=serde_json::json!({"id":key,"role":"meta"}); if !case[key].is_null() { v["utility"]=case[key].clone(); } vec![v] } else { vec![] };
        let leading=make_meta("leading"); let trailing=make_meta("trailing");
        let overlay=if case["array"] == true { serde_json::to_string(&trailing).unwrap() } else { serde_json::json!({"kind":"canvas-frame-v1","baseHash":if case["stale"]==true {"stale"} else {&hash},"leading":leading,"patches":case.get("patches").cloned().unwrap_or(serde_json::json!([])),"trailing":trailing}).to_string() };
        let canvas=Canvas { lanes:vec![Lane { lane:"layers".into(), bytes:layers_json.len() as u64, hash }], layers_json, overlay_layers_json:Some(overlay), snapshot:None };
        let scene=UiComponentSceneNode {canvas_2d:Some(canvas)};
        let route=if canvas_active_utility(&scene).as_deref()==Some("transformMove") {"pan"} else {"guest"};
        assert_eq!(route,case["expected"].as_str().unwrap(),"{}",case["name"]);
    }
    println!("{} shared utility cases passed",data["cases"].as_array().unwrap().len());
}
''' .replace("SEGMENT",segment).replace("ACTUAL",actual)
out = generated / "sfu"
out.mkdir(exist_ok=True)
entry = out / "w.rs"
entry.write_text(harness)
cached = (generated / "pc/semio_s_artifact_draw_drawing_scene_mounted.rsp").read_text().splitlines()
args = ["--edition=2024", "-A", "warnings", "-C", "debuginfo=0", str(entry), "-o", str(out / "w")]
for flag,value in zip(cached,cached[1:]):
    if flag == "-L" or flag == "--extern" and value.startswith("serde_json="): args.extend((flag,value))
compiler = ["repo","tools","exec","--light","rustc","--"]
cache = Path(".cache/b/r/m/u/l/p43afb/debug/build/serde")
ver = None
for candidate in sorted(cache.glob("*/out/*.rmeta")):
    deps = subprocess.check_output([*compiler,"-Zls=all",str(candidate)],text=True)
    if "serde_derive-" in deps: ver = candidate
assert ver is not None
args.extend(("--extern","serde="+str(ver),"--extern","serde="+str(ver.with_suffix(".rlib"))))
rsp=out/"w.rsp"
rsp.write_text("\n".join(args))
subprocess.run([*compiler,"@"+str(rsp)],check=True)
subprocess.run([str(out/"w"),str(ticket/"canvas-utility-input-cases-dec13.json")],check=True)
