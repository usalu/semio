"""🔍 Check exact gate custody and the routed abort transition against SQLite fixtures."""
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
name = "wgpu-mounted-canvas-live-presentation-witness-dec13" if baseline else "wgpu-mounted-canvas-present-gate-custody-dec13"
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return source.read(path).decode()
    presenter = read("🎬️present-step-inner/🦀️.rs")
    beginning = presenter.index("            AppPresentPhase::Aborted => {\n")
    start = presenter.index("\n",beginning)
    retirement = presenter[start:presenter.index("                if let Some(input_candidate)",start)]
    gate = read("🛡️presentation-gate/🦀️.rs")
    start = gate.index("    pub fn abort_pending(")
    matching = gate[start:gate.index("    pub fn take_last_valid(",start)]
    if not baseline:
        assert "self.gate.abort_pending()" not in presenter
        assert retirement.index("gpu_cursor.close_step()") < retirement.index("self.gate.abort_presented")
        assert retirement.index("self.gate.abort_presented") < retirement.index("self.engine.close_active_candidate_step")

with (ticket / "canvas-present-gate-custody-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
query = """
with policy as (
    select :witness<>0 and :witness=:gate_sequence and :revision=:gate_revision
       and :generation=:gate_generation as exact
), decision as (
    select :gpu_closed and exact and not :frame_packet as transfer,
       case when not :gpu_closed then 'pending'
            when exact and :frame_packet then 'fault' else 'ready' end as outcome
    from policy
)
select transfer, :gate_sequence<>0 and not transfer, outcome from decision
"""
cases = []
for r in rows:
    case = r.pop("case")
    outcome = r.pop("outcome")
    values = {field:int(value) for field,value in r.items()}
    assert db.execute(query,values).fetchone() == (values["transfer"],values["gate_kept"],outcome),case
    arguments = ",".join(str(value) for value in list(values.values())[:8])
    expected = ",".join(str(bool(values[field])).lower() for field in ("transfer","gate_kept"))
    cases.append(f'assert_eq!(observe([{arguments}]),({expected},ResultKind::{outcome.title()}),"{case}");')

rust = """
struct PreparedRenderPacket {scene_revision:u64,preview_generation:u64}
struct PreparedPresenterWitness {sequence:u64,scene_revision:u64,preview_generation:u64}
struct PendingPresentedPacket {sequence:u64,packet:PreparedRenderPacket}
struct Gate {pending:Option<PendingPresentedPacket>}
impl Gate {
""" + matching + """
}
#[derive(Debug,PartialEq,Eq)]
enum AppPresentStep {Pending,Ready}
#[derive(Debug,PartialEq,Eq)]
enum ResultKind {Pending,Ready,Fault}
struct GpuCursor;
impl GpuCursor {fn begin_close(&mut self){} fn close_step(&mut self)->bool{false}}
struct Engine;
impl Engine {fn close_active_candidate_step(&mut self,_:&mut ())->Result<bool,String>{Ok(true)}}
struct Frame {packet:Option<PreparedRenderPacket>}
struct Cursor {gpu_cursor:Option<GpuCursor>,witness:Option<PreparedPresenterWitness>,frame:Frame}
struct Presenter {gpu:(),engine:Engine,gate:Gate}
impl Presenter {
    fn abort(&mut self,cursor:&mut Cursor)->Result<AppPresentStep,String>{
""" + retirement + """
        Ok(AppPresentStep::Ready)
    }
}
fn observe([sequence,revision,generation,gate_sequence,gate_revision,gate_generation,frame_packet,gpu_closed]:[u64;8])
    ->(bool,bool,ResultKind){
    let mut presenter=Presenter{gpu:(),engine:Engine,gate:Gate{pending:(gate_sequence!=0).then_some(PendingPresentedPacket{
        sequence:gate_sequence,packet:PreparedRenderPacket{scene_revision:gate_revision,preview_generation:gate_generation}
    })}};
    let mut cursor=Cursor{
        gpu_cursor:(gpu_closed==0).then_some(GpuCursor),
        witness:(sequence!=0).then_some(PreparedPresenterWitness{sequence,scene_revision:revision,preview_generation:generation}),
        frame:Frame{packet:(frame_packet!=0).then_some(PreparedRenderPacket{scene_revision:0,preview_generation:0})},
    };
    let result=match presenter.abort(&mut cursor){
        Ok(AppPresentStep::Ready)=>ResultKind::Ready,
        Ok(AppPresentStep::Pending)=>ResultKind::Pending,
        Err(_)=>ResultKind::Fault,
    };
    (cursor.frame.packet.as_ref().is_some_and(|packet|packet.scene_revision==gate_revision && gate_revision!=0),
     presenter.gate.pending.is_some(),result)
}
fn main(){
""" + "\n".join(cases)+"\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-present-gate-custody-check" + suffix)
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=rust,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)

rust_sources = [path for path in names if path.endswith(".rs")]
with ZipFile(generated / (name + ".zip")) as source:
    for path in rust_sources:
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=source.read(path),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(path,result.stderr.decode())
print(f"{len(rows)} Rust/SQLite vectors matched, {len(rust_sources)} Rust sources parsed")
