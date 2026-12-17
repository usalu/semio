"""🔍 Check raster refusal cleanup and draw-list ordering through the staged Rust source."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
baseline = "--baseline" in sys.argv
name = "wgpu-mounted-canvas-retained-scene-clip-candidate-dec13" if baseline else "wgpu-mounted-canvas-raster-order-and-cleanup-dec13"
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        name, = (name for name in names if name.endswith(suffix))
        return source.read(name).decode()
    node = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    ordering = node[node.index("pub(super) struct CanvasPaintOrder"):node.index("/// 🧩️ Whether React")].replace("pub(super) ", "")
    raster_start = "    if let Some(src) = image_source.filter" if baseline else "    let raster_result = image_source.filter"
    raster = node[node.index(raster_start):node.index("/// 🪣️ Pushes a scene node")]
    if not baseline:
        painter = read("🔷️shape-fills-and-render/🦀️.rs")
        assert painter.count("order.quad(ctx.draw);\n                    ctx.draw.push_raster_quad(&key,") == 2
        assert painter.count("let order = self.order.as_mut().ok_or(CanvasCandidatePaintError::InvalidPlan)?;") == 1

with (ticket / "canvas-raster-order-cleanup-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
query = """
select not :source or :admit,
trim((case when :source and :admit then
         (case when :prior then 'pop_scissor push_scissor ' else '' end) || 'raster ' else '' end)
    || (case when :mask then 'pop_mask ' else '' end)
    || (case when :scissor then 'pop_scissor ' else '' end))
"""
cases = []
for r in rows:
    case, has_source, admit, scissor, mask, prior, result, events = r.values()
    values = list(map(int,(has_source,admit,scissor,mask,prior,result)))
    assert db.execute(query,dict(zip(("source","admit","scissor","mask","prior"),values))).fetchone() == (values[-1], events), case
    literals = [str(bool(v)).lower() for v in values]
    cases.append(f'assert_eq!(observe({",".join(literals[:5])}),({literals[-1]},String::from("{events}")),"{case}");')

program = """
#[derive(Clone, Copy)] struct Rect;
mod semio_ui_draw_contract {
    #[derive(Default)]
    pub(crate) struct DrawList {pub events:Vec<&'static str>}
    impl DrawList {
        pub fn push_scissor(&mut self,_:super::Rect){self.events.push("push_scissor")}
        pub fn pop_scissor(&mut self){self.events.push("pop_scissor")}
        pub fn end_clip(&mut self){self.events.push("pop_mask")}
        pub fn push_raster_quad_affine(&mut self,_:&str,_:[f32;4],_:[f32;4],_:f32,_:[f32;6]){self.events.push("raster")}
    }
}
#[derive(Debug)] enum CanvasRasterRequestError { Refused }
struct Requests(bool);
impl Requests {
    fn collect_asset(&mut self,_:&str,_:&str,_:&str)->Result<&str,CanvasRasterRequestError>{
        self.0.then_some("asset").ok_or(CanvasRasterRequestError::Refused)
    }
    fn collect(&mut self,_:&str,_:&str,_:&str)->Result<String,CanvasRasterRequestError>{
        self.0.then(||"image".to_owned()).ok_or(CanvasRasterRequestError::Refused)
    }
}
struct Scene {host_id:String}
struct Image {asset_id:Option<String>,width:Option<f64>,height:Option<f64>}
struct Layer {id:String,image:Option<Image>,width:f64,height:f64}
struct Map([f64;6]);
struct Context<'a>{draw: &'a mut semio_ui_draw_contract::DrawList}
const CANVAS_SCENE_IMAGE_EXTENT:f64 = 64.0;
fn queue_canvas_image_upload(_: &str,_:&str,_:&str)->Option<String>{Some("legacy".to_owned())}
""" + ordering + """
fn paint(ctx:&mut Context<'_>,order:&mut CanvasPaintOrder,image_source:Option<&str>,admit:bool,scissor:bool,mask:bool,prior:bool)->Result<(),CanvasRasterRequestError> {
    let owner = Scene{host_id:"scene".to_owned()};
    let scene=&owner;
    let layer=Layer{id:"image".to_owned(),image:None,width:8.0,height:8.0};
    let mut intake=Requests(admit);
    let mut requests=Some(&mut intake);
    let mut clipped=scissor.then_some(CanvasPaintOrder{inner:Rect,vectors:prior});
    let clip_bands=mask.then_some(());
    let layer_order=clipped.as_mut().unwrap_or(&mut *order);
    let map=Map([0.0;6]);
    let opacity=1.0;
""" + raster + """
fn observe(src:bool,admit:bool,scissor:bool,mask:bool,prior:bool)->(bool,String) {
    let mut draw=semio_ui_draw_contract::DrawList::default();
    let mut order=CanvasPaintOrder::open(&mut draw,Rect);
    draw.events.clear();
    if prior {order.vector()}
    let result=paint(&mut Context{draw:&mut draw},&mut order,src.then_some("data:fixture"),admit,scissor,mask,prior);
    (result.is_ok(),draw.events.join(" "))
}
fn main(){
""" + "\n".join(cases) + "\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-raster-order-cleanup-dec13" + suffix)
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=program,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)

rust_sources = [name for name in names if name.endswith(".rs")]
with ZipFile(generated / (name + ".zip")) as source:
    for path in rust_sources:
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=source.read(path),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(path,result.stderr.decode())
print(f"{len(rows)} Rust/SQLite vectors matched, {len(rust_sources)} Rust sources parsed")
