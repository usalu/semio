"""🧪 Run common sparse frame cases through the exact WGPU composition code."""
from pathlib import Path
import sys

ticket=Path(__file__).parent.resolve()
original=ticket/"run-canvas-gesture-frame-native-dec13.py"
body=original.read_text().replace("wgpu-canvas-gesture-frame-dec13.zip","wgpu-draw-sparse-frame-dec13.zip").replace(
    "1f2567c5cf9ea599c1d7921d49965436f8c13e1b1510b7c15dd6d3275a075dc5","5c62de30c573d2e301e0edd62dc3e80dcb59ee16bdadcb8be200caa2b806b8be")
parity="--cross-parity" in sys.argv
if parity:
    body=body.replace("wgpu-draw-sparse-frame-dec13.zip","draw-canvas-frame-validation-parity-dec13.zip")
    body=body.replace("5c62de30c573d2e301e0edd62dc3e80dcb59ee16bdadcb8be200caa2b806b8be","467b6ef1f957215d65987561ffa6d475701db7dc0cfbbf93df4d225d8786e9f2")
    body=body.replace('if name.startswith("tree/")','if "/🔷️shape-fills-and-render/🦀️.rs" in name')
body=body.replace('out=generated/"cfram"', 'out=generated/"sfp"' if parity else 'out=generated/"swf"')
a='''mod canvas2d_paint {
    #[derive(serde::Deserialize)]
    pub struct ScenePathSegment {
        pub to: [f64;2],
    }
}'''
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs")
real=path.read_text()
start=real.index("#[derive(Clone, Debug, Default, Deserialize, PartialEq)]\n#[serde(rename_all = \"camelCase\")]\npub struct ScenePathSegment")
end=real.index("\n}",start)+2
actual=real[start:end]
assert body.count(a)==1
body=body.replace(a,"mod canvas2d_paint { use serde::Deserialize;\n"+actual+"\n}")
a='red.segments.as_ref().unwrap().last().unwrap().to,endpoint'
assert body.count(a)==1
body=body.replace(a,'red.segments.as_ref().unwrap().last().unwrap().to.unwrap(),endpoint')
a='    println!("{} neutral frames preserved order and committed groups",data["cases"].as_array().unwrap().len());'
b="""    let path=serde_json::json!([
        {"kind":"move","to":[4,4]}, {"kind":"line","to":[20,4]},
        {"kind":"line","to":[20,20]}, {"kind":"line","to":[4,20]}, {"kind":"close"}
    ]);
    let sparse:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::args().nth(2).unwrap()).unwrap()).unwrap();
    let mut cases=sparse["cases"].as_array().unwrap().clone();
    cases.push(serde_json::json!({"name":"empty-present","patch":{"id":"red","segmentEdits":[]},"accepted":true}));
    cases.push(serde_json::json!({"name":"empty-missing","patch":{"id":"blue","segmentEdits":[]},"accepted":false}));
    for case in &cases {
        let mut raw=data["layers"].clone();
        raw[0]["segments"]=path.clone();
        if let Some(change)=case["baseChange"].as_str() {
            let id=if change=="duplicate" {"blue"} else {""};
            raw.as_array_mut().unwrap().push(serde_json::json!({"id":id}));
        }
        let base:Vec<CanvasLayer>=serde_json::from_value(raw).unwrap();
        let transcript=serde_json::json!({
            "kind":"canvas-frame-v1", "baseHash":hash, "leading":[{"id":"sentinel"}],
            "patches":[case["patch"].clone()], "trailing":[]
        });
        let result=canvas_frame_layers(base,&transcript.to_string(),hash);
        let accepted=case["accepted"].as_bool().unwrap();
        assert_eq!(result[0].id=="sentinel",accepted,"{}",case["name"]);
        let edited=result.iter().find(|layer|layer.id=="red").unwrap();
        let segments=edited.segments.as_ref().unwrap();
        match case["name"].as_str() {
            Some("unsorted-valid" | "valid-full-replacement") => {
                assert_eq!(segments[1].to,Some([24.0,4.0]));
                assert_eq!(segments[2].to,Some([24.0,20.0]));
            }
            _ => {
                assert_eq!(segments[1].to,Some([20.0,4.0]));
                assert_eq!(segments[2].to,Some([20.0,20.0]));
            }
        }
        assert_eq!(edited.groups,data["layers"][0]["groups"].as_array().unwrap().clone());
    }
    let emitted:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::args().nth(3).unwrap()).unwrap()).unwrap();
    let layers=emitted["new"][0].as_str().unwrap();
    let frame=emitted["sparseFrame"].as_str().unwrap();
    let emitted_hash=format!("{:016x}",layers.bytes().fold(0xcbf29ce484222325u64,|hash,byte|
        (hash^u64::from(byte)).wrapping_mul(0x100000001b3)));
    let committed=serde_json::from_str(layers).unwrap();
    let result=canvas_frame_layers(committed,frame,&emitted_hash);
    assert_eq!(result.iter().map(|layer|layer.id.as_str()).collect::<Vec<_>>(),["a","shape"]);
    let segments=result[1].segments.as_ref().unwrap();
    assert_eq!(segments[0].to,Some([-20.0,-20.0]));
    assert_eq!(segments[1].to,Some([2.0,-20.0]));
    assert_eq!(segments[2].to,Some([2.0,-6.0]));
    assert_eq!(segments[3].to,Some([-20.0,-6.0]));
    println!("{} complete frame cases, {} shared sparse cases, and exact native emitted frame passed",data["cases"].as_array().unwrap().len(),cases.len());
"""
assert body.count(a)==1
body=body.replace(a,b)
a='subprocess.run([str(out/"w"),str(fixture)],check=True)'
assert body.count(a)==1
body=body.replace(a,'subprocess.run([str(out/"w"),str(fixture),str(ticket/"editor-sparse-segments-cases-dec13.json"),str(generated/"editor-sparse-native-frame-input-dec13.json")],check=True)')
if parity or "--cross-fixture" in sys.argv:
    body=body.replace("editor-sparse-segments-cases-dec13.json","canvas-frame-cross-backend-cases-dec13.json")
body=body.replace("draw-canvas-frame-validation-parity-dec13.zip", "wgpu-shared-frame-dec13.zip")
body=body.replace("467b6ef1f957215d65987561ffa6d475701db7dc0cfbbf93df4d225d8786e9f2", "8386b8c73aa9997fffd3b2a4a92d5ca07ac601f894743eeb81b3b9d72131d4f1")
body=body.replace("/🔷️shape-fills-and-render/🦀️.rs", "/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs")
body=body.replace('start=body.index("#[derive(serde::Deserialize)]")', 'start=body.index("#[derive(serde::Deserialize)]",body.index("pub const MAP_MARQUEE_THRESHOLD_PX"))')
body=body.replace('end=body.index("//#region Canvas2d",start)', 'end=body.index("/// 🧩 Resolves",start)')
body=body.replace('out=generated/"sfp"', 'out=generated/"sfs"')
exec(compile(body,str(original),"exec"),{"__file__":str(original),"__name__":"__main__"})
