from hashlib import sha256
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
mounted="--mounted" in sys.argv
name="wgpu-canvas-mounted-camera-prepare-dec13.zip" if mounted else "wgpu-canvas-private-scene-prepare-dec13.zip"
with ZipFile(generated/name) as archive:
    accept,=[n for n in archive.namelist() if n.endswith("🎬️canvas-frame-acceptance/🦀️.rs")]
    prepare,=[n for n in archive.namelist() if n.endswith("🧰️preparation/🦀️.rs")]
    acceptance=archive.read(accept).decode()
    preparation=archive.read(prepare).decode()
    parsed="\n".join(f"mod source_{k} {{\n{archive.read(n).decode()}\n}}" for k,n in enumerate(
        n for n in archive.namelist() if n.endswith(".rs")))
anchor='#[path = "🧰️preparation/🦀️.rs"]\nmod preparation;'
assert acceptance.count(anchor)==1
source="mod acceptance {\n"+acceptance.replace(anchor,"mod preparation {\n"+preparation+"\n}")+"\n}\n"

fixture=(ticket/"check-wgpu-canvas-scene-acceptance-dec13.rs").read_text()
fixture=fixture[:fixture.index("fn owner(")].replace("use std::cell::{Cell, RefCell};","use std::cell::RefCell;")
start=fixture.index("mod element_contracts {")
end=fixture.index("use element_contracts::ScenePointerTarget;",start)
contracts=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧬️element-contracts/🦀️.rs").read_text()
i=contracts.index("pub struct ScenePointerTarget {")
j=contracts.index("    pub fn component_witness(",i)
pointer=contracts[i:j]+"}\n"
fixture=fixture[:start]+'''mod element_contracts {
    use super::*;
    type NodeId=usize;
    mod ui_contract { pub type UiNodeId=u64; }
    #[derive(Clone,Debug,Eq,PartialEq)]
'''+pointer+"}\n"+fixture[end:]
fixture=fixture.replace("    camera_dispatch_controller_id: Option<String>,",
    "    camera_dispatch_controller_id: Option<String>,\n    pending_canvas_camera_deadline: Option<f64>,")
framing=Path("🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️framing/🦀️.rs").read_text().split("#[cfg(test)]",1)[0]
fixture+='''\nextern crate self as semio_ui_declaration;
extern crate self as semio_ui_theme;
extern crate self as semio_ui_retained_tree;
pub mod tree {
    #[derive(Clone,Debug,Eq,PartialEq)]
    pub enum NodeKey { Explicit(String),Positional(u32,u32) }
}
pub mod geometry { #[derive(Clone,Copy)] pub struct Rect { pub w:f32,pub h:f32 } }
pub mod ui {
    pub use super::SurfaceKind;
    #[derive(Clone)] pub struct Canvas { pub camera_x:f64,pub camera_y:f64,pub zoom:f64,pub framing:Option<super::framing::Canvas2dFraming> }
    #[derive(Clone)] pub struct UiComponentSceneNode {
        pub host_id:String,pub surface_id:String,pub controller_id:String,pub component_kind:SurfaceKind,pub canvas_2d:Option<Canvas>
    }
}
'''
source+=fixture+"\nmod framing {\n"+framing+"\n}\n"+(ticket/"check-canvas-private-scene-prepare-dec13.rs").read_text()

if mounted:
    with ZipFile(generated/"wgpu-canvas-mounted-camera-prepare-dec13.zip") as archive:
        pointer,=[n for n in archive.namelist() if n.endswith("🪪️pointer/🦀️.rs") and "source-acquire" in n]
        camera,=[n for n in archive.namelist() if n.endswith("📷️camera/🦀️.rs")]
        parent=archive.read(pointer).decode()
        guard=parent[parent.index("fn validated_scene"):parent.index("fn copy_identity")]
        camera_source=archive.read(camera).decode()
    source+="\nmod pointer_gate {\nuse super::canvas_mounted_source_acquire::CanvasMountedSourceClaim;\nuse super::scene_slots::{SceneSlot,SlotContent};\nuse super::ui::{SurfaceKind,UiComponentSceneNode};\n"+guard+"\npub mod camera {\n"+camera_source+"\n}}\n"
    source+=(ticket/"check-canvas-mounted-camera-prepare-dec13.rs").read_text()

rust=["repo","tools","exec","--light","rustc","--"]
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build").resolve()
paths=[arg for d in sorted(cache.glob("*/*/out")) if d.is_dir() for arg in ("-L","dependency="+str(d))]
for name,id in (("semio_framework_job","f407eafd877c74fe"),("semio_framework_value","c2fd20ac28986b25"),("serde","a902e48b691d4d54")):
    package=cache/(name.replace("_","-") if name.startswith("semio_") else name)
    lib,=(package/id/"out").glob("lib"+name+"-*.rlib")
    paths.extend(("--extern",name+"="+str(lib.with_suffix(".rmeta")),"--extern",name+"="+str(lib)))
stem="canvas-mounted-camera-prepare" if mounted else "canvas-private-scene-prepare"
binary=generated/(stem+(".exe" if sys.platform=="win32" else ""))
rsp=generated/(stem+".rsp")
try:
    rsp.write_text("\n".join(paths)+"\n")
    subprocess.run(rust+["--edition=2024","-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
    subprocess.run(rust+["--edition=2024","--test","-A","dead_code","@"+str(rsp),"-","-o",str(binary)],input=source,text=True,check=True)
    executed=subprocess.run([str(binary.resolve()),"--test-threads=1","--nocapture"],capture_output=True,text=True)
    print(executed.stdout,end="")
    print(executed.stderr,end="")
    executed.check_returncode()
    observed=tuple(map(float,re.search(r"CAMERA ([0-9.]+) ([0-9.]+) ([0-9.]+)",executed.stdout).groups()))
    with sqlite3.connect(":memory:") as sql:
        row=sql.execute("SELECT (10+40)/2.0,(20+70)/2.0,min((120-2*10)/30.0,(120-2*10)/50.0)").fetchone()
        assert row==observed
    print("Camera fit matched SQLite",sqlite3.sqlite_version)
finally:
    binary.unlink(missing_ok=True)
    rsp.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
