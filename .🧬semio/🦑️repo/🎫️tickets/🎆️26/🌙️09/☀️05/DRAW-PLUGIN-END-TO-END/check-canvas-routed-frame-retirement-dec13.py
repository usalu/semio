"""🔍 Check the routed frame's actual retirement routine against an independent sequence oracle."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-routed-frame-retirement-dec13"
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    path, = (path for path in names if path.endswith("🖥️frame-into-step-and-frame/🦀️.rs"))
    code = source.read(path).decode()
    assert "window.retiring_draw =" not in code
    assert "frame.discarding = true;" in code
    assert "!frame.discarding && frame.owner == owner" in code
    retirement = code[code.index("fn append_admitted("):code.index("// #region engine")]
    retirement = retirement.replace("semio_framework_job::RetainedCloneGrant","Grant").replace(
        "semio_framework_job::RetainedCloneProgress","Progress").replace(
        "use semio_ui_draw_contract::RetainedAppendStep;","")

with (ticket / "canvas-routed-frame-retirement-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
query = """
select case when not :grant then 'pending' when :error then 'fault' else 'ready' end,
case when not :grant then 1 else
     (case when :token = 0 then 0 when :token = :target then :append else 1 end)
     + :scene + :node + :draw + 1 end,
case when :grant and :token <> 0 and :token = :target then 0 else :target end
"""
cases = []
for r in rows:
    case, token,target,append,scene,node,draw,has_grant,error,expected,steps,kept = r.values()
    values = list(map(int,(token,target,append,scene,node,draw,has_grant,error)))
    expected_sql = (expected,int(steps),int(kept))
    assert db.execute(query,dict(zip(("token","target","append","scene","node","draw","grant","error"),values,strict=True))).fetchone() == expected_sql,case
    args = ",".join(map(str,values+[int(steps)]))
    cases.append(f'assert_eq!(observe([{args}]),(UiFrameStep::{expected.title()},{kept}),"{case}");')

rust = """
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum UiFrameStep {Pending,Ready,Fault}
enum RetainedAppendStep {Pending,Complete}
#[derive(Clone, Copy, Default)]
struct Grant {maximum_items:u64,maximum_copy_bytes:u64,maximum_capacity_bytes:u64,maximum_release_bytes:u64,maximum_depth:u64}
#[derive(Clone, Copy, Default)]
struct Progress(u64);
struct SceneOutput(u64);
impl SceneOutput {
    fn is_empty(&self)->bool { self.0==0 }
    fn close_step(&mut self, grant: Grant)->Option<Progress>{
        if grant.maximum_items==0{return None}
        self.0-=1;Some(Progress(1))
    }
}
struct NodePaint;
impl NodePaint {fn cancel_draw_route(&mut self,_:&mut DrawList){}}
struct NodeSync(u64);
impl NodeSync {fn close_step(&mut self)->bool {if self.0==0 {true} else {self.0-=1;false}}}
#[derive(Default)]
struct DrawList {token:Option<u64>,append:u64,draw:u64,error:bool}
impl DrawList {
    fn active_retained_append_token(&self)->Option<u64>{self.token}
    fn next_retained_append_cancel_demand(&self,token:u64)->Result<Grant,()>{
        assert_eq!(self.token,Some(token));
        Ok(Grant{maximum_items:1,..Default::default()})
    }
    fn cancel_retained_append_step(&mut self,token:u64)->(Result<RetainedAppendStep,()>,Progress){
        assert_eq!(self.token,Some(token));
        self.append-=1;
        if self.append==0 {self.token=None;(Ok(RetainedAppendStep::Complete),Progress(1))}
        else {(Ok(RetainedAppendStep::Pending),Progress(1))}
    }
    fn retire_step_checked(&mut self)->Result<bool,()>{
        if self.error{return Err(())}
        if self.draw==0 {Ok(true)} else {self.draw-=1;Ok(false)}
    }
}
struct RetainedPaintFrame {
    append_token:Option<u64>,scene_output:SceneOutput,node_paint:NodePaint,node_sync:NodeSync,
    candidate:DrawList,fault_site:Option<&'static str>,progress:u64,
}
impl RetainedPaintFrame {fn note_progress(&mut self){self.progress+=1}}
""" + retirement + """
fn observe([token,target_token,append,scene,node,draw,has_grant,error,steps]:[u64;9])->(UiFrameStep,u64) {
    let optional=|token| (token!=0).then_some(token);
    let mut target=DrawList{token:optional(target_token),append,..Default::default()};
    let mut frame=RetainedPaintFrame{
        append_token:optional(token),scene_output:SceneOutput(scene),node_paint:NodePaint,node_sync:NodeSync(node),
        candidate:DrawList{draw,error:error!=0,..Default::default()},fault_site:None,progress:0
    };
    let grant=Grant{maximum_items:has_grant,..Default::default()};
    let mut state=UiFrameStep::Pending;
    for index in 0..steps{
        assert_eq!(state,UiFrameStep::Pending);
        let mut receipt=Progress::default();
        state=retire_unpublished_routed_frame(&mut frame,&mut target,grant,&mut receipt);
        assert!(receipt.0<=has_grant);
        if has_grant!=0 && state==UiFrameStep::Pending {assert_eq!(frame.progress,index+1);}
    }
    if state==UiFrameStep::Ready{
        assert!(frame.append_token.is_none() && frame.scene_output.is_empty() && frame.candidate.draw==0);
    }
    if state==UiFrameStep::Fault {assert_eq!(frame.fault_site,Some("discard-draw"));}
    (state,target.token.unwrap_or(0))
}
fn main(){
""" + "\n".join(cases)+"\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = generated / ("canvas-routed-retirement-check" + (".exe" if os.name == "nt" else ""))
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
