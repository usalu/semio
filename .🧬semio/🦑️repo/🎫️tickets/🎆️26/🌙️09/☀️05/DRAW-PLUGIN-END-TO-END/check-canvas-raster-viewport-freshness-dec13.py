"""🎞️ Validate the staged packet viewport and crop generation before GPU work."""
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
name = next((arg.split("=", 1)[1] for arg in sys.argv[1:] if arg.startswith("--stage=")), "wgpu-mounted-canvas-raster-admission-viewport-dec13")
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    path, = (path for path in names if path.endswith("🧷️prepared-upload-and-present-steps/🦀️.rs"))
    code = source.read(path).decode()
    start = code.rfind("\n", 0, code.index("fn validate_prepared_viewport(")) + 1
    end = code.index("\n    }", start)+6
    validator = code[start:end]
    assert code.count("self.validate_prepared_viewport(packet)?;") == 3
    assert code.index("self.validate_prepared_viewport(packet)?;") < code.index("PreparedRenderUpload::",end)
    if "-probe-" not in name:
        presenter_path, = (path for path in names if path.endswith("🎬️present-step-inner/🦀️.rs"))
        presenter = source.read(presenter_path).decode()
        guard = presenter.index("self.gpu.validate_prepared_viewport(packet).is_err()")
        assert guard < presenter.index("self.engine.realize_step(")
        assert guard < presenter.index("self.gpu.publish_raster_ownership(")
        assert "cursor.phase = AppPresentPhase::Aborted;" in presenter[guard:presenter.index("match cursor.phase",guard)]
    type_path, = (path for path in names if path.endswith("📋️draw-list-and-retained-output/🦀️.rs"))
    types = source.read(type_path).decode()
    start = types.index("pub struct DrawRasterViewport")
    end = types.index("\n}",start)+2
    viewport = types[start:end]

db = sqlite3.connect(":memory:")
query = """
select case
when :overlay and :overlay_width <> :draw_width then 0
when :draw_width = 0 then 1
else :cut and :current and :draw_width=:current_width and :draw_height=:current_height and :draw_scale=:current_scale
end
"""
with (ticket / "canvas-raster-viewport-freshness-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
cases = []
for row in rows:
    case = row.pop("case")
    values = {key:int(value) for key,value in row.items()}
    allow = bool(values["accept"])
    oracle, = db.execute(query, values).fetchone()
    assert bool(oracle) == allow,(case,oracle)
    args = ",".join(str(values[key]) for key in ("cut","current","overlay","draw_width","draw_height","overlay_width","current_width","current_height","draw_scale","current_scale"))
    cases.append(f'assert_eq!(observe([{args}]),{str(allow).lower()},"{case}");')

rust = "#[derive(Clone, Copy, PartialEq, Eq)]\n"+viewport+"""
#[derive(Clone, Copy)]
struct Cut{config:u32,grant:u32,scale:f32}
struct DrawList(Option<DrawRasterViewport>);
impl DrawList{fn raster_viewport(&self)->Option<DrawRasterViewport>{self.0}}
struct PreparedRenderPacket{group_cut:Option<Cut>,draw:DrawList,overlay:Option<DrawList>}
impl PreparedRenderPacket{
    fn draw(&self)->&DrawList{&self.draw}
    fn overlay(&self)->Option<&DrawList>{self.overlay.as_ref()}
}
struct GpuContext{cut:Option<Cut>,viewport:Option<DrawRasterViewport>}
impl GpuContext{
    fn prepared_group_cut(&self)->Option<Cut>{self.cut}
    fn prepared_raster_viewport(&self)->Option<DrawRasterViewport>{self.viewport}
"""+validator+"""
}
fn raster(width:u32,height:u32,scale:u32)->Option<DrawRasterViewport>{
    (width!=0).then(||DrawRasterViewport{physical:[150,150],logical_bits:[(width as f32).to_bits(),(height as f32).to_bits()],scale_bits:(scale as f32 /100.).to_bits()})
}
fn observe([cut,current,overlay,dw,dh,ow,cw,ch,ds,cs]:[u32;10])->bool{
    let packet=PreparedRenderPacket {
        group_cut:(cut!=0).then_some(Cut{config:1,grant:1,scale:ds as f32 /100.}),
        draw:DrawList(raster(dw,dh,ds)),
        overlay:(overlay!=0).then(||DrawList(raster(ow,dh,ds))),
    };
    let gpu=GpuContext{cut:(current!=0).then_some(Cut{config:1,grant:1,scale:cs as f32 /100.}),viewport:raster(cw,ch,cs)};
    gpu.validate_prepared_viewport(&packet).is_ok()
}
fn main(){
"""+ "\n".join(cases)+"\n}"

rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = generated / ("canvas-raster-viewport-freshness-check" + (".exe" if os.name == "nt" else ""))
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=rust,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)
print(f"{len(rows)} matching Rust/SQLite viewport freshness vectors")
