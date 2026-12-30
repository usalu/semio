"""🧪 Exercise actual relocated pointer helpers with deterministic projection boundaries."""
from pathlib import Path
import subprocess,tempfile
root=Path.cwd()
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world"
cursor=(base/"🧲️cursors/🦀️.rs").read_text()
start=cursor.index("pub fn world3d_handle_pointer_ray(")
end=cursor.index("/// 🎯️ Intersects the live viewport ray with a horizontal world plane.",start)
actual=cursor[start:end]
test=r"""
struct Rect{x:f32,y:f32,w:f32,h:f32}
struct WorldSessionState{bounds:Rect}
struct Orbit;
impl Orbit{fn to_camera(&self)->u8{7}}
struct WorldCameraState{orbit:Orbit,projection_spec:u8}
struct Vec3{x:f32,y:f32,z:f32}
mod ui_scene{pub mod math{pub fn projection_spec_ray_from_screen(camera:&u8,spec:u8,x:f32,y:f32,w:f32,h:f32)->(super::super::Vec3,super::super::Vec3){assert_eq!((*camera,spec),(7,9));(super::super::Vec3{x,y,z:w},super::super::Vec3{x:h,y:x+1.0,z:y+2.0})}}}
fn render_pick_viewport(s:&WorldSessionState)->Rect{Rect{x:s.bounds.x,y:s.bounds.y,w:s.bounds.w,h:s.bounds.h}}
fn world3d_ground_plane_pick(_: &WorldSessionState,_:&WorldCameraState,x:f32,y:f32,_:f32)->Option<[f32;3]>{if x<0.0{None}else{Some([x,y,3.0])}}
ACTUAL
#[test] fn ray_uses_render_viewport_and_drag_remains_unclipped(){let s=WorldSessionState{bounds:Rect{x:20.,y:30.,w:100.,h:200.}};let c=WorldCameraState{orbit:Orbit,projection_spec:9};assert_eq!(world3d_handle_pointer_ray(&s,&c,5.,255.),([-15.,225.,100.],[200.,-14.,227.]));assert_eq!(world3d_handle_ground_point(&s,&c,5.,255.),[5.,255.,3.]);assert_eq!(world3d_handle_ground_point(&s,&c,-1.,5.),[0.;3]);}
""".replace("ACTUAL",actual)
generated=Path(__file__).parent/"🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 p=Path(d);(p/"test.rs").write_text(test);subprocess.run(["rustc","--edition=2021","--test",str(p/"test.rs"),"-o",str(p/"test")],check=True);subprocess.run([str((p/"test").resolve())],check=True)
