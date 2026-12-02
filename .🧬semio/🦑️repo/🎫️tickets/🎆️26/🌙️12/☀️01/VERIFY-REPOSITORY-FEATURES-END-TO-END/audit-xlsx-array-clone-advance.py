"""🧪 Exercise the staged advance coordinator with the live framework reply-scope body."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
path = repo / "🧰️framework/🔨️modules/🌱️value/🎟️control/📨️reply/🦀️.rs"
s = path.read_text()
start = s.index("fn occupied()")
end = s.index("#[cfg(test)]", start)
reply = s[start:end]
candidate = (ticket / "xlsx-array-clone-advance.rs").read_text()
candidate = candidate[candidate.index("type ArrayCloneRoute"):]
stubs = r'''
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum ValueRefusalKind { InvariantViolated }
#[derive(Debug)]
struct ValueError;
impl ValueError { fn literal(_:ValueRefusalKind,_:&str)->Self{Self} }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum RetainedCloneStep { Progress(usize), Complete(usize) }
impl RetainedCloneStep { fn progress(self)->usize { match self { Self::Progress(n)|Self::Complete(n)=>n } } }
type OriginalRetirementFailure = ValueError;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct OriginalEffectInvocationIdentity(u64);
#[derive(Clone,Copy,PartialEq,Eq)]
enum OriginalEffectCallbackMode { Receive, Recover, Recorded }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct RetainedCloneGrant { bytes:usize }
struct Invocation { id:OriginalEffectInvocationIdentity, mode:OriginalEffectCallbackMode }
impl Invocation { fn identity(&self)->OriginalEffectInvocationIdentity{self.id} fn mode(&self)->OriginalEffectCallbackMode{self.mode} }
struct RetainedAllocationEffect<'a> { invocation:Invocation, grant:RetainedCloneGrant, marker:PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> { fn invocation(&self)->Option<&Invocation>{Some(&self.invocation)} fn grant(&self)->RetainedCloneGrant{self.grant} }
struct XmlNode;
struct RetainedCloneRef<'a,T> { identity:(u64,usize,usize,usize), marker:PhantomData<&'a T> }
impl<T> Copy for RetainedCloneRef<'_,T>{}
impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
impl<T> RetainedCloneRef<'_,T>{fn reference_identity(self)->(u64,usize,usize,usize){self.identity}}
struct ArrayOriginalClone { identity:(u64,usize,usize,usize), closing:bool }
impl ArrayOriginalClone {
 fn cancel(&mut self){self.closing=true;}
 fn advance_into<'r>(&mut self,source:RetainedCloneRef<'_,XmlNode>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if source.reference_identity()!=self.identity || self.closing&&!recover {return Err(ValueError)}
  if recover { Ok(reply.complete(Ok(RetainedCloneStep::Complete(7)))) } else { Ok(reply.pending()) }
 }
}
'''
law = r'''
fn fx(id:u64,mode:OriginalEffectCallbackMode,bytes:usize)->RetainedAllocationEffect<'static>{
 RetainedAllocationEffect{invocation:Invocation{id:OriginalEffectInvocationIdentity(id),mode},grant:RetainedCloneGrant{bytes},marker:PhantomData}
}
fn main(){
 let source=RetainedCloneRef::<XmlNode>{identity:(1,2,3,4),marker:PhantomData};
 let mut state=ArrayCloneAdvance::new(ArrayOriginalClone{identity:source.identity,closing:false});
 let mut output=None;
 let mut effect=fx(11,OriginalEffectCallbackMode::Receive,9);
 let done=state.advance_into(source,3,5,&mut effect,OriginalEffectReply::borrow(&mut output).unwrap()).unwrap();
 assert!(!done.is_recorded()); drop(done);
 assert!(output.is_none()); assert!(state.idle_clone().is_none());
 state.cancel();
 for mut bad in [fx(12,OriginalEffectCallbackMode::Recover,9),fx(11,OriginalEffectCallbackMode::Recover,8),fx(11,OriginalEffectCallbackMode::Receive,9),fx(11,OriginalEffectCallbackMode::Recorded,9)] {
  assert!(state.advance_into(source,3,5,&mut bad,OriginalEffectReply::borrow(&mut output).unwrap()).is_err());
  assert!(state.idle_clone().is_none());
 }
 let mut effect=fx(11,OriginalEffectCallbackMode::Recover,9);
 assert!(state.advance_into(source,4,5,&mut effect,OriginalEffectReply::borrow(&mut output).unwrap()).is_err());
 assert!(state.advance_into(source,3,6,&mut effect,OriginalEffectReply::borrow(&mut output).unwrap()).is_err());
 let different=RetainedCloneRef::<XmlNode>{identity:(1,2,3,5),marker:PhantomData};
 assert!(state.advance_into(different,3,5,&mut effect,OriginalEffectReply::borrow(&mut output).unwrap()).is_err());
 let done=state.advance_into(source,3,5,&mut effect,OriginalEffectReply::borrow(&mut output).unwrap()).unwrap();
 assert!(done.is_recorded()); drop(done);
 assert!(matches!(output,Some(Ok(RetainedCloneStep::Complete(7)))));
 assert!(state.idle_clone().is_some());
}
'''
gen = ticket / "🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="clone-route-", dir=gen) as work:
    src = Path(work) / "law.rs"
    src.write_text(stubs + reply + candidate + law)
    binary = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run(["rustc", "--edition=2024", "-Awarnings", str(src), "-o", str(binary)], check=True, timeout=60)
    subprocess.run([str(binary)], check=True, timeout=10)
    staged = Path(work) / "staged.rs"
    subprocess.run([sys.executable, str(ticket / "stage-xlsx-array-clone-advance.py"), str(staged)], check=True)
    subprocess.run(["rustc", "--edition=2024", "-Zunpretty=ast-tree", str(staged)], env={**os.environ, "RUSTC_BOOTSTRAP": "1"}, stdout=subprocess.DEVNULL, check=True, timeout=60)
print("live reply scope pending, cancel, identity mismatch, recovery and staged Rust syntax passed")
