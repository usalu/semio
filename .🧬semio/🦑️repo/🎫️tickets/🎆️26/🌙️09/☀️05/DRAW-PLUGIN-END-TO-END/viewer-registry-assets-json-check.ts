import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-registry-assets");await Bun.$`mkdir -p ${out}`.quiet();
let source=await Bun.file(join(dir,"raster-source-interface.rs")).text();source=source.slice(0,source.indexOf("fn main(){"));
source=source.replace(/#\[path="([^"]+)"\]/g,(_,path)=>`#[path=${JSON.stringify(resolve(dir,path))}]`);
function change(a:string,b:string){if(!source.includes(a))throw Error("missing stub anchor "+a);source=source.replace(a,b)}
change("#[derive(Default)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}","#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}");
change("pub enum ValueRefusalKind{InvalidValue}","pub enum ValueRefusalKind{InvalidValue,InvariantViolated}");
change("#[derive(Default)] pub struct RetirementDemand;","#[derive(Default)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}");
source=source.replaceAll("RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<retirement::RasterLease>()}","RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<retirement::RasterLease>(),..Default::default()}").replaceAll("RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Vec<u8>>() }","RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Vec<u8>>(),..Default::default()}");
change("pub struct RasterUriWork{source:retirement::RasterLease,ready:bool}","pub struct RasterUriWork{source:retirement::RasterLease,ready:bool,closed:bool}");
change("Self{source,ready:false}","Self{source,ready:false,closed:false}");
change("pub fn close_step(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{unimplemented!()}pub fn terminal_is_empty(&self)->bool{true}","pub fn close_step(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{self.closed=true;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1})}pub fn terminal_is_empty(&self)->bool{self.closed}");
change("pub fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{unimplemented!()}pub fn step(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{unimplemented!()}","pub fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}pub fn step(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{self.0=None;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1})}");
source+=`\nextern crate self as semio_framework_job;extern crate self as semio_plugin;
pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
impl From<OriginalRetirementFailure> for OriginalTurnFailure{fn from(_:OriginalRetirementFailure)->Self{Self}}
pub type PluginLifecycleFailure=OriginalTurnFailure;
pub struct StepContext<'a>{pub fuel:u64,pub grant:RetainedCloneGrant,pub marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{pub fn should_yield(&self)->bool{false}pub fn fuel_remaining(&self)->u64{self.fuel}pub fn retained_grant(&self)->RetainedCloneGrant{self.grant}pub fn consume_retained(&mut self,_:RetainedCloneProgress)->Result<(),ValueError>{Ok(())}pub fn consume_fuel(&mut self,n:u64){self.fuel=self.fuel.saturating_sub(n)}pub fn with_original_effect<T>(&mut self,_:RetainedCloneGrant,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->T)->Result<Option<(T,u128)>,ValueError>{let mut e=RetainedAllocationEffect(std::marker::PhantomData);Ok(Some((f(self,&mut e),0)))}}
pub fn receive_original_retained_work<E>(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome<RetainedCloneStep,E>)->Result<RetainedCloneStep,OriginalTurnFailure>{cx.consume_fuel(turn.work as u64);turn.result.map_err(|_|OriginalTurnFailure)}
pub mod app{use super::*;pub fn plugin_pay_unit(_:&mut RetainedAllocationEffect<'_>)->Result<(),PluginLifecycleFailure>{Ok(())}pub fn plugin_settle_poll(poll:OriginalRetirementPoll)->Result<RetainedCloneStep,PluginLifecycleFailure>{match poll{RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default())),RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|_|OriginalTurnFailure)}}}
pub mod preparation{pub type DocumentScenePlan=crate::Plan;}
#[path=${JSON.stringify(resolve(dir,"viewer-candidate-raster.rs"))}]mod candidate_raster;
pub mod scene_json_source{use super::*;pub struct RasterText{pub source:SceneIdentity,pub index:usize,pub uri:asset::PreparedRasterUri}}
#[path=${JSON.stringify(resolve(dir,"viewer-candidate-assets-json.rs"))}]mod candidate_assets;
fn main(){
 let identity=SceneIdentity{instance:7,base:11,revision:1};let original=std::sync::Arc::new(RasterImage{pixel:12});let replacement=std::sync::Arc::new(RasterImage{pixel:99});let plan=Plan{assets:vec![raster::RasterSceneAsset{id:"same".into(),image:original.clone()},raster::RasterSceneAsset{id:"same".into(),image:replacement.clone()}]};
 let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:100000,maximum_capacity_bytes:100000,maximum_release_bytes:100000,maximum_depth:10};let mut cx=StepContext{fuel:100000,grant,marker:std::marker::PhantomData};
 let mut stage=candidate_assets::CandidateAssets::new(identity,41,&plan,1000,1000);
 assert!(!stage.ready(identity,41,&plan));let denied=RetainedCloneGrant{maximum_items:0,..grant};let mut blocked=StepContext{fuel:100000,grant:denied,marker:std::marker::PhantomData};assert!(!stage.advance(identity,41,&plan,&mut blocked).ok().unwrap());assert_eq!(std::sync::Arc::strong_count(&original),2);
 for _ in 0..20{if stage.ready(identity,41,&plan){break}stage.advance(identity,41,&plan,&mut cx).ok().unwrap();}
 assert!(stage.ready(identity,41,&plan));assert!(stage.take(identity,42,&plan,grant).is_none());
 let(table,_)=stage.take(identity,41,&plan,grant).unwrap();assert_eq!(table.len(),2);assert!(table[0].uri.matches_asset(identity,0,&plan.assets[0]));assert!(table[1].uri.matches_asset(identity,1,&plan.assets[1]));assert!(!table[0].uri.matches_asset(identity,0,&plan.assets[1]));assert!(stage.terminal_is_empty());
 let mut cancelled=candidate_assets::CandidateAssets::new(identity,41,&plan,1000,1000);cancelled.advance(identity,41,&plan,&mut cx).ok().unwrap();cancelled.advance(identity,41,&plan,&mut cx).ok().unwrap();cancelled.cancel();let mut effect=RetainedAllocationEffect(std::marker::PhantomData);for _ in 0..20{if cancelled.terminal_is_empty(){break}cancelled.close_step(100,&mut effect).ok().unwrap();}assert!(cancelled.terminal_is_empty());
 println!("candidate table reserve, denied grant, readiness, stale build, exact source and cancellation close passed");
}
`;
await Bun.write(join(out,"shim.rs"),source);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
