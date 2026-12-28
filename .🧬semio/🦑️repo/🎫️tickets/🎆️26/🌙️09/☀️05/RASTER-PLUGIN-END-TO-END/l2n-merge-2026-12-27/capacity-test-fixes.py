import sys,json
A=sys.argv[1]+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/"
def edit(p,pairs):
    s=open(A+p).read()
    for a,b,n in pairs:
        assert s.count(a)==n,(p,a[:80],s.count(a)); s=s.replace(a,b)
    open(A+p,'w').write(s)

drain='''/// 🧹️ Returns the values of dropped trees to the arena, as the runtime's maintenance turns do between renders.
pub(super) fn drain() {
    while !semio_ui_contract::close_ui_value_page_with_grant(64, 4096).expect("value retirement queue stays valid").complete {}
}

'''
edit("🔍️inspection/🧪️tests/🎛️selection/🦀️.rs",[
 ('/// 🗂️ Every tab that shows controls of the selected layers.\n',drain.replace("pub(super) ","")+'/// 🗂️ Every tab that shows controls of the selected layers.\n',1),
 ('.collect();\n    format!(r#"{{"key":"","component":{{}},"children":[{}]}}"#','.collect();\n    drain();\n    format!(r#"{{"key":"","component":{{}},"children":[{}]}}"#',1)])

edit("🧪️tests/🔑️sibling-keys/🦀️.rs",[
 ('fn duplicates(tree: BuiltNode',drain+'fn duplicates(tree: BuiltNode',1),
 ('    let projection: serde_json::Value = serde_json::from_str(&text).unwrap();\n    let mut pending','    drain();\n    let projection: serde_json::Value = serde_json::from_str(&text).unwrap();\n    let mut pending',1),
 ('            layers.push((format!("masked {kind}"), masked));\n        }\n','            layers.push((format!("masked {kind}"), masked));\n        } else {\n            retire_raster_layer(masked);\n        }\n',1),
 ('create_layer_of_kind, RasterLayerMask','create_layer_of_kind, retire_raster_layer, RasterLayerMask',1)])

edit("🧪️tests/📏️capacity/🦀️.rs",[
 ('use super::sibling_key_laws::{layers, mask};','use super::sibling_key_laws::{drain, layers, mask};',1),
 ('unwrap_or_else(|error| panic!("{panel}, {state}: {error:?}"));\n    }\n}','unwrap_or_else(|error| panic!("{panel}, {state}: {error:?}"));\n        drain();\n    }\n}',1),
 ('        *params = semio_framework_pack_json::from_json_str(&serde_json::json!({ "points": fixture["curvePoints"] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored points");\n',
  '        let points = semio_framework_pack_json::from_json_str(&serde_json::json!({ "points": fixture["curvePoints"] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored points");\n        std::mem::replace(params, points).retire();\n',1)])

p=A+"🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/operations.json"
s=open(p).read()
d=json.loads(s)
for row in d["actions"]:
    if row["key"] in ("resize-pixels","crop-pixels"):
        i=s.index(f'"{row["key"]}"'); j=s.index('"args"',i); k=s.index('}',j)
        block=s[j:k]
        new=block
        for old,val in [('"resize"','"resizeFromGrid"'),('"crop"','"cropFromGrid"'),('"width": 512','"width": 0'),('"height": 512','"height": 0'),('"width":512','"width":0'),('"height":512','"height":0')]:
            new=new.replace(old,val)
        s=s[:j]+new+s[k:]
d=json.loads(s)
for row in d["actions"]:
    if row["key"] in ("resize-pixels","crop-pixels"): assert row["args"]["width"]==0 and row["args"]["height"]==0 and row["args"]["operation"].endswith("FromGrid"),row["args"]
open(p,'w').write(s)
