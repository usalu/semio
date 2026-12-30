"""👻️ Exercise actual native ghost projection against pan, zoom and target witnesses."""
from pathlib import Path
from tempfile import TemporaryDirectory
import shutil, subprocess
root=Path.cwd();ticket=Path(__file__).parent
p=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️targets/🧊️wgpu/🦀️.rs"
s=p.read_text(); body=s[s.index("#[derive(Debug, PartialEq)]\npub(crate) struct CanvasPickGhost"):s.index("fn paint_pick_drag(")]
source=r'''extern crate self as semio_renderer_wgpu_scene_state;
use serde_json::{Value,json};
#[derive(Clone,Copy)] struct Rect { x:f32,y:f32,w:f32,h:f32 }
struct CanvasPickDrag { ids:Vec<String>, from_x:f32,from_y:f32,pointer_x:f32,pointer_y:f32 }
BODY
#[test] fn projects_and_filters() {
 let drag=CanvasPickDrag{ids:vec!["handle:a".into()],from_x:20.,from_y:10.,pointer_x:260.,pointer_y:200.};
 let layers=vec![json!({"id":"shape","pickId":"handle:a","kind":"circle","x":10.,"y":0.,"width":20.,"height":20.}),json!({"id":"other","kind":"circle","x":0.,"y":0.,"width":4.,"height":4.})];
 let rect=Rect{x:10.,y:20.,w:400.,h:300.};
 let result=pick_drag_ghosts(&layers,&drag,rect,(5.,-3.,2.));
 assert_eq!(result,vec![CanvasPickGhost{from:[240.,196.],to:[260.,200.],radius:20.}]);
 assert!(pick_drag_ghosts(&layers,&drag,rect,(0.,0.,0.)).is_empty());
 let missing=CanvasPickDrag{ids:vec!["nope".into()],..drag};assert!(pick_drag_ghosts(&layers,&missing,rect,(5.,-3.,2.)).is_empty());
}
'''.replace("BODY",body)
build=Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build");generated=ticket/"🗑️generated";generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-drag-ghost-",dir=generated) as d:
 work=Path(d);libs=work/"libs";libs.mkdir()
 for f in build.glob("*/*/out/*"):
  if f.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=libs/f.name
   if not link.exists():link.symlink_to(f)
 found=sorted((build/"serde_json").glob("*/*/libserde_json-*.rlib"));f=next(x for x in reversed(found) if x.with_suffix(".rmeta").is_file())
 path=work/"ghost.rs";path.write_text(source);binary=work/"ghost"
 subprocess.run([shutil.which("rustc"),"--edition=2021","--test","-L",f"dependency={libs}","--extern",f"serde_json={f}","--extern",f"serde_json={f.with_suffix('.rmeta')}",str(path),"-o",str(binary)],check=True)
 subprocess.run([str(binary)],check=True)
print("Actual ghost projection passed; full renderer lifecycle still requires native suite")
