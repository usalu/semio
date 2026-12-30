"""🧪 Exercise actual native pick-drag admission against isolated canvas hit witnesses."""
from pathlib import Path
from tempfile import TemporaryDirectory
import shutil, subprocess
root=Path.cwd(); ticket=Path(__file__).parent
p=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs"
s=p.read_text(); body=s[s.index("fn canvas_pick_drag("):s.index("pub fn canvas_pointer_move_into(")]
source=r'''extern crate self as semio_framework;
extern crate self as semio_renderer_wgpu_scene_state;
pub use semio_framework_value::{dsl_value,DslValue};
#[derive(Clone, Copy)] struct Rect { x:f32,y:f32,w:f32,h:f32 }
#[derive(Clone, Copy)] struct Viewport { x:f32,y:f32,zoom:f32 }
impl Viewport { fn screen_to_world(&self,x:f32,y:f32,r:Rect)->(f32,f32){((x-r.x-r.w/2.0)/self.zoom+self.x,(y-r.y-r.h/2.0)/self.zoom+self.y)} }
struct CanvasGesture { pick_modified:bool, viewport:Viewport, last_x:f32, last_y:f32 }
struct Canvas { meta:Vec<serde_json::Value>, hit:Option<String>, selected:Vec<String> }
struct UiComponentSceneNode { canvas_2d:Option<Canvas>, controller_id:String,surface_id:String, utility:Option<String> }
struct CanvasPickDrag { action:String,ids:Vec<String>,from_x:f32,from_y:f32,pointer_x:f32,pointer_y:f32 }
struct ActionDescriptor { action:String,args:DslValue }
fn canvas_meta_layers(c:&Canvas)->Vec<serde_json::Value>{c.meta.clone()}
fn canvas_active_utility(s:&UiComponentSceneNode)->Option<String>{s.utility.clone()}
fn canvas_pick_select_at(c:&Canvas,_:(f64,f64,f64),_:Rect,_:[f64;2])->Option<(String,String)> { Some(("handle".into(), serde_json::json!(c.hit.iter().map(|id|serde_json::json!({"id":id,"granularity":"handle"})).collect::<Vec<_>>()).to_string())) }
struct Target { selected:Vec<String> }
fn canvas_context_target_at(c:&Canvas,_:(f64,f64,f64),_:Rect,_:[f64;2])->Target { Target { selected:c.selected.clone() } }
fn canvas_addressed_action(_: &str,_:&str,action:&str,fields:DslValue)->ActionDescriptor { ActionDescriptor { action:action.into(),args:fields } }
BODY
#[test] fn pick_admission() {
 let rect=Rect{x:0.,y:0.,w:400.,h:300.};
 let mut scene=UiComponentSceneNode{canvas_2d:Some(Canvas{meta:vec![serde_json::json!({"pickDrag":"translateSelection"})],hit:Some("handle:a".into()),selected:vec![]}),controller_id:"block".into(),surface_id:"board".into(),utility:None};
 let mut press=CanvasGesture{pick_modified:false,viewport:Viewport{x:0.,y:0.,zoom:2.},last_x:240.,last_y:150.};
 let (drag,select)=canvas_pick_drag(&scene,rect,&press).unwrap();
 assert_eq!(drag.action,"translateSelection"); assert_eq!(drag.ids,["handle:a"]); assert_eq!((drag.from_x,drag.from_y),(20.,0.));
 let select=select.unwrap(); assert_eq!(select.action,"interactionSelect"); assert_eq!(select.args.get("merge").and_then(DslValue::as_str),Some("replace"));
 scene.canvas_2d.as_mut().unwrap().selected=vec!["handle:a".into(),"handle:b".into()];
 let (drag,select)=canvas_pick_drag(&scene,rect,&press).unwrap(); assert_eq!(drag.ids,["handle:a","handle:b"]); assert!(select.is_none());
 scene.canvas_2d.as_mut().unwrap().hit=None; assert!(canvas_pick_drag(&scene,rect,&press).is_none());
 scene.canvas_2d.as_mut().unwrap().hit=Some("handle:a".into()); press.pick_modified=true; assert!(canvas_pick_drag(&scene,rect,&press).is_none());
 press.pick_modified=false;scene.utility=Some("draw".into());assert!(canvas_pick_drag(&scene,rect,&press).is_none());
}
'''.replace("BODY",body)
build=Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build");generated=ticket/"🗑️generated";generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-first-pick-",dir=generated) as d:
 work=Path(d);libs=work/"libs";libs.mkdir()
 for f in build.glob("*/*/out/*"):
  if f.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=libs/f.name
   if not link.exists():link.symlink_to(f)
 args=[]
 for name in ["semio-framework-value","serde_json"]:
  crate=name.replace("-","_");found=sorted((build/name).glob(f"*/*/lib{crate}-*.rlib"));f=next(x for x in reversed(found) if x.with_suffix(".rmeta").is_file());args += ["--extern",f"{crate}={f}","--extern",f"{crate}={f.with_suffix('.rmeta')}"]
 path=work/"first-pick.rs";path.write_text(source);binary=work/"first-pick"
 subprocess.run([shutil.which("rustc"),"--edition=2021","--test","-L",f"dependency={libs}",*args,str(path),"-o",str(binary)],check=True)
 subprocess.run([str(binary)],check=True)
print("Actual pick-drag admission passed isolated hit witnesses; full gesture lifecycle still needs renderer test")
