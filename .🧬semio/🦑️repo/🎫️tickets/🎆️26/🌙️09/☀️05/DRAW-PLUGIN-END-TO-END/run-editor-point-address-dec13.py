"""🧪 Exercise Canvas authored-address lookup against the real native model."""
import hashlib
import json
from pathlib import Path
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
source = generated / "draw-editor-point-selection-integrated-dec13.zip"
with ZipFile(source) as archive:
    member, = [name for name in archive.namelist() if "/✏️editor/" in name and name.endswith("/🖼️canvas/🦀️.rs")]
    canvas = archive.read(member).decode()
assert hashlib.sha256(canvas.encode()).hexdigest() == "dd00df94aa484751234a148b9ce6afccd56d608a058ee5146f5be92bdfb83305"
lookup = canvas[canvas.index("fn editable_path"):canvas.index("pub fn render")]
tree = [
    dict(id="group", children=[
        dict(id="layer:main"), dict(id="locked-parent", locked=True, children=[dict(id="hidden-under-lock")]),
    ]),
    dict(id="outline"),
    dict(id="self-locked", locked=True),
]
rows = [
    ([], "layer:main"), ([0,0], "layer:main"), ([0,1,0], "hidden-under-lock"),
    ([0,0], "outline"), ([0,0,0], "layer:main"), ([0], "group"),
    ([1], "outline"), ([2], "self-locked"), ([400], "outline"),
]
def expected(address, identifier):
    nodes = tree
    for ordinal in address:
        if ordinal >= len(nodes) or nodes[ordinal].get("locked", False):
            return False
        node = nodes[ordinal]
        nodes = node.get("children", [])
    return bool(address) and node["id"] == identifier and "children" not in node

def layer(node):
    name = json.dumps(node["id"])
    lock = json.dumps(node.get("locked", False))
    if "children" in node:
        children = ", ".join(map(layer, node["children"]))
        return f"group({name}, {lock}, vec![{children}])"
    return f"path({name}, {lock})"

cases = ",\n".join(f"(&{address}, {json.dumps(name)}, {json.dumps(expected(address,name))})" for address,name in rows)
main = """
use semio_s_artifact_draw_drawing_model::{
    DrawingAttributes, DrawingGroupBody, DrawingLayerBase, DrawingLayerNode, DrawingPathBody,
    default_drawing_transform, drawing_layer_is_locked, find_drawing_layer,
};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

fn base(id:&str, locked:bool)->DrawingLayerBase {
    DrawingLayerBase { id:id.into(), name:id.into(), visible:true, locked, opacity:1.0,
        blend_mode:"normal".into(), transform:default_drawing_transform(), attributes:DrawingAttributes::default() }
}
fn path(id:&str, locked:bool)->DrawingLayerNode {
    DrawingLayerNode::Path(DrawingPathBody { base:base(id,locked), segments:Vec::new().into() })
}
fn group(id:&str, locked:bool, children:Vec<DrawingLayerNode>)->DrawingLayerNode {
    DrawingLayerNode::Group(DrawingGroupBody { isolation:false, base:base(id,locked), children:children.into() })
}
fn main() {
    let document = DrawingSnapshot { layers:vec![TREE].into(), ..DrawingSnapshot::default() };
    let cases:&[(&[u16],&str,bool)] = &[CASES];
    for &(address,id,expected) in cases {
        let found = editable_path(&document, address, id);
        assert_eq!(found.is_some(), expected, "{address:?} {id}");
        if let Some(found) = found {
            let Some(DrawingLayerNode::Path(prior)) = find_drawing_layer(&document,id) else { panic!("{id}"); };
            assert!(std::ptr::eq(found,prior));
            assert!(!drawing_layer_is_locked(&document,id));
        }
    }
    println!("{} cases against real paged drawing model", cases.len());
}
""".replace("TREE",", ".join(map(layer,tree))).replace("CASES",cases)
out = generated / "epoint"
out.mkdir(exist_ok=True)
entry = out / "address.rs"
entry.write_text(lookup + main)
base = (generated / "eo/compile.rsp").read_text().splitlines()
args = ["--edition=2024","-C","debuginfo=0","-C","strip=debuginfo",str(entry),"-o",str(out/"address")]
for flag,value in zip(base,base[1:]):
    if flag == "-L":
        args.extend((flag,value))
    if flag == "--extern" and value.split("=")[0] in ("semio_framework_value","semio_s_artifact_draw_drawing_model"):
        name,file = value.split("=",1)
        file=Path(file)
        assert file.is_file() and file.with_suffix(".rlib").is_file(),file
        args.extend((flag,f"{name}={file}",flag,f"{name}={file.with_suffix('.rlib')}"))
response=out/"address.rsp"
response.write_text("\n".join(args))
subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True)
subprocess.run([str(out/"address")],check=True)
