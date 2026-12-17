import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-candidate-raster");await Bun.$`mkdir -p ${out}`.quiet();
const fixture=await Bun.file(join(dir,"viewer-mounted-raster.json")).json();
let source=await Bun.file(join(dir,"raster-source-interface.rs")).text();
source=source.slice(0,source.indexOf("fn main(){"));
source=source.replace(/#\[path="([^"]+)"\]/g,(_,path)=>`#[path=${JSON.stringify(resolve(dir,path))}]`);
source+=`\nextern crate self as semio_framework_job;
pub struct OriginalTurnFailure;
pub struct StepContext<'a>{pub fuel:u64,pub grant:RetainedCloneGrant,pub work:u128,pub posted:usize,pub marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{pub fn should_yield(&self)->bool{false}pub fn fuel_remaining(&self)->u64{self.fuel}pub fn retained_grant(&self)->RetainedCloneGrant{self.grant}}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{cx.work+=turn.work;let step=turn.result.map_err(|_|OriginalTurnFailure)?;cx.posted+=1;Ok(step)}
pub mod preparation{pub type DocumentScenePlan=crate::Plan;}\n#[path=${JSON.stringify(resolve(dir,"viewer-candidate-raster.rs"))}]mod candidate;
fn main(){
 let id=SceneIdentity{instance:${fixture.instance},base:${fixture.base},revision:${fixture.revision}};let newer=SceneIdentity{revision:${fixture.nextRevision},..id};let raster=std::sync::Arc::new(RasterImage{pixel:${fixture.before[0]}});
 let mut plan=Plan{assets:vec![raster::RasterSceneAsset{id:"same".into(),image:raster.clone()}]};
 let grant=RetainedCloneGrant{maximum_items:100,maximum_copy_bytes:100000,maximum_depth:10,..Default::default()};
 assert!(candidate::CandidateRasterSource::admit(id,${fixture.build},0,&plan,100,100,RetainedCloneGrant{maximum_items:0,..grant}).result.unwrap().is_none());
 assert_eq!(std::sync::Arc::strong_count(&raster),2);
 let(mut work,_)=match candidate::CandidateRasterSource::admit(id,${fixture.build},0,&plan,100,100,grant).result.unwrap(){Some(v)=>v,None=>panic!("admit")};
 assert!(work.advance(newer,${fixture.build},&plan,1,grant).result.is_err());assert!(work.advance(id,${fixture.nextBuild},&plan,1,grant).result.is_err());
 assert!(work.take(id,${fixture.build},&plan,RetainedCloneGrant{maximum_items:0,..grant}).result.unwrap().is_none());
 let mut cx=StepContext{fuel:42,grant,work:0,posted:0,marker:std::marker::PhantomData};assert!(work.advance_original(id,${fixture.build},&plan,&mut cx).is_ok());assert_eq!(cx.posted,0);assert!(!work.output_ready());cx.fuel=43;assert!(work.advance_original(id,${fixture.build},&plan,&mut cx).is_ok());assert_eq!(cx.posted,1);assert!(work.output_ready());
 plan.assets[0].image=std::sync::Arc::new(RasterImage{pixel:${fixture.after[0]}});assert!(work.take(id,${fixture.build},&plan,grant).result.is_err());plan.assets[0].image=raster.clone();
 let(uri,_)=work.take(id,${fixture.build},&plan,grant).result.unwrap().unwrap();assert!(uri.matches_asset(id,0,&plan.assets[0]));assert_eq!(uri.bytes(id,0),Some(&[${fixture.before[0]}][..]));
 work.cancel();assert!(work.advance(id,${fixture.build},&plan,1,grant).result.is_err());println!("candidate lease admission, stale identity/build/source, readiness and exact output passed");
}
`;
await Bun.write(join(out,"shim.rs"),source);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
