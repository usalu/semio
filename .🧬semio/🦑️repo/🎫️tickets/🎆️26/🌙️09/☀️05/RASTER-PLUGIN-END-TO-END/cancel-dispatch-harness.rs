use std::{cell::Cell,collections::HashMap,future::Future,marker::PhantomData,pin::pin,sync::Arc,task::{Context,Poll,Wake,Waker}};

#[derive(Clone,Debug,PartialEq)] enum DslValue { Null, Bool(bool), Args(u64,u64) }
#[derive(Debug)] struct Fault(String);
struct FaultCode;
impl FaultCode { fn new(s:&str)->String{s.into()} }
enum FaultOrigin {Framework}
impl Fault { fn new(_:FaultOrigin,code:String,_:&str)->Self{Self(code)} }
fn plugin_sdk_fault(s:&str)->Fault{Fault(s.into())}
fn decode_operation_cancellation(v:&DslValue)->Option<(u64,u64)>{if let DslValue::Args(id,generation)=v{Some((*id,*generation))}else{None}}
fn operation_cancellation_target_admitted(present:bool,terminal:bool,cancellable:bool)->bool{present&&!terminal&&cancellable}
const CANCEL_TYPED_OPERATION_ACTION_ID:&str="cancelTypedOperation";
#[derive(Clone)] struct ActionMeta {instance_id:u32,actor:String}
struct Generation(u64); struct Operation {generation:Generation}
#[derive(Default)] struct Lease {calls:Cell<u32>}
impl Lease {fn cancel(&self){self.calls.set(self.calls.get()+1)}}
struct Page {effect_handed_off:bool}
struct Entry {meta:ActionMeta,operation:Operation,published_artifact:bool,published_config:bool,published_window_config:bool,user_cancel_requested:bool,page_publication:Page,cancellation_lease:Option<Lease>,progress_pending:bool}
struct Pending {meta:Option<ActionMeta>,operation:Operation,closing:bool,cancel_requested:bool,lease:Option<Lease>}
struct Registry<T>(HashMap<u64,T>);
impl<T> Registry<T>{fn get(&self,id:u64)->Option<&T>{self.0.get(&id)}fn get_mut(&mut self,id:u64)->Option<&mut T>{self.0.get_mut(&id)}}
trait ArtifactApp {fn operation_progress_scope();}
struct App;impl ArtifactApp for App {fn operation_progress_scope(){}}
#[derive(Debug)] struct InvocationResult {output:DslValue,mutations:Vec<()>,effects:Vec<()>}
struct ToolOperations<A>{tool_operations:Registry<Entry>,latest_wins_commands:Registry<Pending>,operation_progress_retired:bool,marker:PhantomData<A>}
impl<A:ArtifactApp> ToolOperations<A>{async fn empty_result(_:&str,_:&ActionMeta,_:Vec<()>,_:Vec<()>,_:())->InvocationResult{InvocationResult{output:DslValue::Null,mutations:vec![],effects:vec![]}}}
__METHOD__
__HELPER__

struct Noop;impl Wake for Noop{fn wake(self:Arc<Self>) {}}
fn ready<F:Future>(f:F)->F::Output{let waker=Waker::from(Arc::new(Noop));let mut cx=Context::from_waker(&waker);match pin!(f).as_mut().poll(&mut cx){Poll::Ready(value)=>value,Poll::Pending=>panic!("unexpected pending")}}
struct Case {name:&'static str,target:&'static str,actor:&'static str,instance:u32,generation:u64,outcome:&'static str,cancel:u32}
const CASES:&[Case]=&[__CASES__];

#[test]
fn full_cancellation_dispatch_cases(){
 let mut failures=Vec::new();
 for case in CASES {
  let observed=std::panic::catch_unwind(||{
  let owner=ActionMeta{instance_id:1,actor:"a".into()};
  let mut ops=ToolOperations::<App>{tool_operations:Registry(HashMap::new()),latest_wins_commands:Registry(HashMap::new()),operation_progress_retired:false,marker:PhantomData};
  if case.target.starts_with("pending") {ops.latest_wins_commands.0.insert(42,Pending{meta:(case.target!="pending-missing-meta").then_some(owner.clone()),operation:Operation{generation:Generation(7)},closing:false,cancel_requested:false,lease:Some(Lease::default())});}
  else if case.target!="missing" {ops.tool_operations.0.insert(42,Entry{meta:owner,operation:Operation{generation:Generation(7)},published_artifact:case.target=="artifact",published_config:case.target=="config",published_window_config:case.target=="window",user_cancel_requested:case.target=="duplicate",page_publication:Page{effect_handed_off:case.target=="handoff"},cancellation_lease:Some(Lease::default()),progress_pending:false});}
  let meta=ActionMeta{instance_id:case.instance,actor:case.actor.into()};let args=DslValue::Args(42,case.generation);
  let result=ready(ops.dispatch_operation_cancellation(Some(&args),&meta));
  match case.outcome {"fault"=>assert_eq!(result.expect_err(case.name).0,"operation cancellation authority does not match","{}",case.name),"published"=>{let result=result.expect(case.name);assert_eq!(result.output,DslValue::Bool(false),"{}",case.name);assert!(result.mutations.is_empty()&&result.effects.is_empty());},"null"=>assert_eq!(result.expect(case.name).output,DslValue::Null,"{}",case.name),_=>panic!("unknown case")}
  let count=ops.tool_operations.get(42).and_then(|v|v.cancellation_lease.as_ref()).or_else(||ops.latest_wins_commands.get(42).and_then(|v|v.lease.as_ref())).map_or(0,|lease|lease.calls.get());assert_eq!(count,case.cancel,"{}",case.name);
  if case.target=="active" {let again=ready(ops.dispatch_operation_cancellation(Some(&args),&meta)).unwrap();assert_eq!(again.output,DslValue::Null);assert_eq!(ops.tool_operations.get(42).unwrap().cancellation_lease.as_ref().unwrap().calls.get(),1);}
  });
  if observed.is_err(){failures.push(case.name);}
 }
 assert!(failures.is_empty(),"failed vectors: {failures:?}");
}
