from pathlib import Path
import subprocess,tempfile
root=Path.cwd()
base=root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
def method(path,start,end):
 s=(base/path).read_text();return start+s.split(start,1)[1].split(end,1)[0]
child=method("⏯️tool-run/🔁️refold-finalize-and-entry/🦀️.rs","    pub fn child_inputs_current(","    /// 🛑️")
overlay=method("⏯️tool-run/📒️driver-and-ledger/🦀️.rs","    pub fn overlay_or<", "    /// 🧩️")
render=method("⏪️time-travel/📒️time-travel-ledger/🦀️.rs","    pub fn render_snapshot_or<", "    /// 🪞️")
rust=r'''use std::sync::Arc;
trait ArtifactApp {type Snapshot;}
struct A; impl ArtifactApp for A {type Snapshot=u32;}
#[derive(Copy,Clone)] enum ToolRunState {Starting,Running,Paused,Complete,Finalizing,Aborted}
impl ToolRunState {fn is_terminal(self)->bool{matches!(self,Self::Aborted)}}
struct Slot{state:ToolRunState} struct Definition{mutating:bool}
struct ToolRunEntry<A:ArtifactApp>{definition:Definition,slot:Slot,overlay:Arc<A::Snapshot>,base:Arc<A::Snapshot>,child_inputs:Option<(u64,[u8;32])>,restarting_child_inputs:bool}
impl<A:ArtifactApp> ToolRunEntry<A>{ CHILD }
struct ToolRunLedger<A:ArtifactApp>{entries:Vec<ToolRunEntry<A>>}
impl<A:ArtifactApp> ToolRunLedger<A>{ OVERLAY }
#[derive(Copy,Clone,PartialEq,Eq)] enum TimeTravelStage {Inactive,Active}
struct Session{stage:TimeTravelStage}
mod store {pub mod os_store {pub mod snapshot_read {use std::sync::Arc; pub struct ArtifactDerivedSnapshot<S>{pub owner:Arc<S>} impl<S> ArtifactDerivedSnapshot<S>{pub fn snapshot_owner(&self)->&Arc<S>{&self.owner}}}}}
struct Document<S>{value:Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<S>>}
impl<S> Document<S>{fn shown(&self,_:TimeTravelStage)->Option<&store::os_store::snapshot_read::ArtifactDerivedSnapshot<S>>{self.value.as_ref()}}
struct TimeTravel<A:ArtifactApp>{session:Session,member:Option<()>,document:Document<A::Snapshot>}
impl<A:ArtifactApp> TimeTravel<A>{ RENDER }
fn main(){let head=Arc::new(1);let preview=Arc::new(2);let ledger=ToolRunLedger::<A>{entries:vec![ToolRunEntry{definition:Definition{mutating:true},slot:Slot{state:ToolRunState::Finalizing},overlay:preview.clone(),base:head.clone(),child_inputs:Some((7,[0;32])),restarting_child_inputs:false}]};let edit=TimeTravel::<A>{session:Session{stage:TimeTravelStage::Inactive},member:None,document:Document{value:None}};assert!(Arc::ptr_eq(edit.render_snapshot_or(&ledger,&head,7),&preview));assert!(Arc::ptr_eq(edit.render_snapshot_or(&ledger,&head,8),&head));let mut restarting=ledger;restarting.entries[0].restarting_child_inputs=true;assert!(Arc::ptr_eq(edit.render_snapshot_or(&restarting,&head,7),&head));println!("PASS: actual time-travel → ledger → child-input freshness: current overlay, stale and restarting committed");}
'''.replace("CHILD",child).replace("OVERLAY",overlay).replace("RENDER",render)
with tempfile.TemporaryDirectory(dir=root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END") as tmp:
 out=Path(tmp)/"proof"
 subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings","-o",str(out),"-"],input=rust,text=True,check=True)
 subprocess.run([str(out)],check=True)
