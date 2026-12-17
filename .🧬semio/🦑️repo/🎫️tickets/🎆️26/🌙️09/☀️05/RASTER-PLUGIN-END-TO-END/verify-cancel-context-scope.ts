import assert from "node:assert/strict";
import {join} from "node:path";
const generated=join(import.meta.dir,"🗑️generated");
const source=await Bun.file("🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs").text();
const get=(pattern:RegExp)=>{const found=source.match(pattern)?.[0];assert(found,"missing exact context source: "+pattern);return found};
const guard=get(/^struct OriginalCancelObservationLoan[\s\S]*?^}/m);
const drop=get(/^impl Drop for OriginalCancelObservationLoan[\s\S]*?^}/m);
const observe=get(/^    pub fn observe_original_cancellation[^\n]+/m);
const scope=get(/^    pub fn with_observed_original_cancellation[\s\S]*?^    }/m);
const rust=`
use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
#[derive(Clone)] struct CancelToken(Arc<AtomicBool>);
impl CancelToken {fn is_cancelled_now(&self)->bool{self.0.load(Ordering::SeqCst)}}
enum StepCancelReference<'a>{Borrowed(&'a CancelToken),Observed(&'a CancelToken)}
struct ValueError;
impl ValueError {fn invariant(_: &str)->Self{Self}}
struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
struct OriginalRetainedLoanIdentity;
impl OriginalRetainedLoanIdentity {fn capture(_: &StepContext<'_>)->Self{Self} fn matches(&self,_:&StepContext<'_>)->bool{true}}
struct StepContext<'a>{cancel:StepCancelReference<'a>,original_clock_binding:Option<()>}
${guard}
${drop}
impl<'a> StepContext<'a>{
 fn original_cancel_token(&self)->&CancelToken {match &self.cancel{StepCancelReference::Borrowed(t)|StepCancelReference::Observed(t)=>t}}
 fn original_source_parent(&self)->Result<(),ValueError>{Ok(())}
 fn borrowed_original_cancel_token(&self)->Result<&'a CancelToken,ValueError>{match &self.cancel{StepCancelReference::Borrowed(t)|StepCancelReference::Observed(t)=>Ok(*t)}}
 fn is_cancelled(&self)->bool {matches!(self.cancel,StepCancelReference::Observed(_))||self.original_cancel_token().is_cancelled_now()}
 ${observe}
 ${scope}
}
fn main(){
 let root=CancelToken(Arc::new(AtomicBool::new(false)));let token=&root as *const CancelToken as usize;
 let mut cx=StepContext{cancel:StepCancelReference::Borrowed(&root),original_clock_binding:Some(())};
 assert!(!cx.is_cancelled());
 let r=cx.with_observed_original_cancellation(|cx|{assert!(cx.is_cancelled());assert_eq!(cx.original_cancel_token() as *const CancelToken as usize,token);Ok::<_,OriginalTurnFailure>(7)});
 assert!(matches!(r,Ok(7)));assert!(!cx.is_cancelled());assert!(!root.is_cancelled_now());
 let _:Result<(),OriginalTurnFailure>=cx.with_observed_original_cancellation(|_|Err(OriginalTurnFailure));assert!(!cx.is_cancelled());
 let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let _:Result<(),OriginalTurnFailure>=cx.with_observed_original_cancellation(|_|panic!("test unwind"));}));assert!(!cx.is_cancelled());
 root.0.store(true,Ordering::SeqCst);assert!(cx.is_cancelled());
 let _=cx.with_observed_original_cancellation(|cx|{assert!(cx.is_cancelled());Ok::<_,OriginalTurnFailure>(())});assert!(cx.is_cancelled());
}
`;
const rs=join(generated,"cancel-context-scope-law.rs"),bin=join(generated,process.platform==="win32"?"cancel-context-scope-law.exe":"cancel-context-scope-law");
await Bun.write(rs,rust);
assert.equal(await Bun.spawn([process.env.RASTER_TEST_RUSTC!,rs,"-o",bin],{stdout:"inherit",stderr:"inherit"}).exited,0);
process.exitCode=await Bun.spawn([bin],{stdout:"inherit",stderr:"inherit"}).exited;
