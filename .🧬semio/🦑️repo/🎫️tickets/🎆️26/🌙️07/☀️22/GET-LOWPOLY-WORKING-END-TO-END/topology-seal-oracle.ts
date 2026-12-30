/** 🕸️ Compares bounded topology sealing against the neutral wire text and Node's SHA-256. */
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
const root="✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const fixture=await Bun.file(`${root}/🧪️tests/🎯️topology-seal.json`).json();
const source=await Bun.file(`${root}/📸️snapshot/🦀️.rs`).text();
const start=source.indexOf("pub struct LowpolyTopologySealCursor");
const end=source.indexOf("/// 🪪️ The id of a new object.",start);
assert(start>=0&&end>start,"incremental topology owner is absent");
const workSource=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs").text();
const workStart=workSource.indexOf("pub(super) struct LowpolyTopologySealWork");
const workEnd=workSource.indexOf("pub(super) struct LowpolyRetainedCommandWork",workStart);
assert(workStart>=0&&workEnd>workStart,"paid topology consumer is absent");
const edge=fixture.halfedges.map((x:any)=>`Edge{vertex:${x.vertex},twin:${x.twin===null?"None":`Some(${x.twin})`},next:${x.next},face:${x.face===null?"None":`Some(${x.face})`}}`).join(",");
const faces=fixture.faces.map((x:any)=>`Face{halfedge:${x.halfedge}}`).join(",");
const expected=`topology-${createHash("sha256").update(fixture.canonical).digest("hex").slice(0,16)}`;
const largeCanonical = `v3;${"0,-,0,-;".repeat(10_000)}|`;
const largeExpected = `topology-${createHash("sha256").update(largeCanonical).digest("hex").slice(0,16)}`;
const hash=resolve("🧰️framework/🔨️modules/🔏️hash/🦀️.rs");
const rust=`
#[path=${JSON.stringify(hash)}] mod semio_framework_hash;
#[derive(Clone)] struct Edge { vertex:u32,twin:Option<u32>,next:u32,face:Option<u32> }
#[derive(Clone)] struct Face { halfedge:u32 }
struct LowpolyMeshState { vertices:Vec<()>,halfedges:Vec<Edge>,faces:Vec<Face> }
${source.slice(start,end)}
mod semio_s_artifact_lowpoly_lowpoly_model { pub mod snapshot { pub use crate::{LowpolyTopologySeal,LowpolyTopologySealCursor}; } }
mod semio_framework_job { pub struct StepContext<'a> { pub fuel:u64,pub cancelled:bool,pub yielding:bool,pub marker:std::marker::PhantomData<&'a ()> } impl StepContext<'_>{pub fn is_cancelled(&self)->bool{self.cancelled} pub fn should_yield(&self)->bool{self.yielding} pub fn fuel_remaining(&self)->u64{self.fuel} pub fn consume_fuel(&mut self,n:u64){assert!(n<=self.fuel);self.fuel-=n}} }
type Fault=String;
enum LowpolyFaultKind { ObjectMissing,MeshMissing,GestureStale }
impl LowpolyFaultKind {fn fault(self,reason:impl Into<String>)->Fault{reason.into()}}
struct MeshHandle { child_id:String }
struct Object { id:String,mesh:Option<MeshHandle>,mesh_state:Option<LowpolyMeshState> }
struct LowpolySnapshot { objects:Vec<Object> }
${workSource.slice(workStart,workEnd).replaceAll("pub(super)","pub(crate)")}
fn main(){
 let state=LowpolyMeshState{vertices:vec![();${fixture.vertices}],halfedges:vec![${edge}],faces:vec![${faces}]};
 let mut cursor=LowpolyTopologySealCursor::new("mesh-rev",&state);
 assert_eq!(cursor.advance("mesh-rev",&state,0).unwrap(),0);
 while !cursor.ready() { let spent=cursor.advance("mesh-rev",&state,1).unwrap(); assert_eq!(spent,1); }
 let seal=cursor.take().unwrap(); assert_eq!(seal.mesh_revision,"mesh-rev"); assert_eq!(seal.topology,${JSON.stringify(expected)});
 let mut stale=LowpolyTopologySealCursor::new("mesh-rev",&state); assert!(stale.advance("different",&state,1).is_err()); assert!(stale.advance("mesh-rev",&state,1).is_err()); assert!(stale.take().is_none());
 let mut cancelled=LowpolyTopologySealCursor::new("mesh-rev",&state); cancelled.cancel(); assert!(cancelled.advance("mesh-rev",&state,1).is_err()); assert!(cancelled.take().is_none());
 let large=LowpolyMeshState{vertices:vec![();3],halfedges:vec![Edge{vertex:0,twin:None,next:0,face:None};10_000],faces:vec![]};
 let mut bounded=LowpolyTopologySealCursor::new("large",&large); let mut turns=0;
 while !bounded.ready(){let before=bounded.progress().0;let spent=bounded.advance("large",&large,7).unwrap();assert!(spent<=7);assert_eq!(bounded.progress().0-before,spent);turns+=1;}
 assert!(turns>1000);assert_eq!(bounded.take().unwrap().topology,${JSON.stringify(largeExpected)});
 let snapshot=LowpolySnapshot{objects:vec![Object{id:"a".into(),mesh:Some(MeshHandle{child_id:"large".into()}),mesh_state:Some(large)}]};
 let mut work=LowpolyTopologySealWork::new(&snapshot,0).unwrap();
 let mut context=semio_framework_job::StepContext{fuel:0,cancelled:false,yielding:false,marker:std::marker::PhantomData};
 assert_eq!(work.step(&snapshot,&mut context).unwrap(),LowpolyTopologySealStep::Pending); assert_eq!(work.progress().0,0);
 while work.progress().0 < work.progress().1 {context.fuel=7;let before=work.progress().0;work.step(&snapshot,&mut context).unwrap();let paid=7-context.fuel;assert_eq!(work.progress().0-before,paid as usize);assert!(paid<=7);}
 assert_eq!(work.take().unwrap().topology,${JSON.stringify(largeExpected)});
 let mut cancelled_work=LowpolyTopologySealWork::new(&snapshot,0).unwrap();context.cancelled=true;assert_eq!(cancelled_work.step(&snapshot,&mut context).unwrap(),LowpolyTopologySealStep::Cancelled);assert!(cancelled_work.take().is_none());
}`;
const dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated/topology-seal";
mkdirSync(dir,{recursive:true});writeFileSync(`${dir}/main.rs`,rust);
const build=Bun.spawnSync(["rustup","run","stable","rustc","--edition","2024",`${dir}/main.rs`,"-o",`${dir}/main`],{env:process.env,stderr:"pipe"});assert.equal(build.exitCode,0,build.stderr.toString());
const run=Bun.spawnSync([`${dir}/main`],{stderr:"pipe"});assert.equal(run.exitCode,0,run.stderr.toString());
console.log(`Incremental topology seal agrees with independent SHA-256: ${expected}; zero grant, stale revision and cancel hold.`);
