import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { Database } from "bun:sqlite";

const host = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🧭️selection-owner");
const source = readFileSync(join(host, "🦀️.rs"), "utf8");
const cases = JSON.parse(readFileSync(join(host, "🧪️presentation-handoff.json"), "utf8"));
const start = source.indexOf("    fn advance_handoff(");
if (start < 0) throw new Error("missing production handoff");
let open = source.indexOf("{", start), end = open + 1, depth = 1;
while (depth) { if (source[end] === "{") depth++; else if (source[end] === "}") depth--; end++; }
const method = source.slice(start, end);
const uploadStart = source.indexOf("    fn step_upload(");
if (uploadStart < 0) throw new Error("missing production upload step");
open = source.indexOf("{", uploadStart); end = open + 1; depth = 1;
while (depth) { if (source[end] === "{") depth++; else if (source[end] === "}") depth--; end++; }
const uploadMethod = source.slice(uploadStart, end);
const db = new Database(":memory:");
db.run("create table owner (resident integer, candidate integer, presented integer, retiring integer, remaining integer)");
const tests: string[] = [];
for (const [index, scenario] of cases.entries()) {
  db.run("delete from owner"); db.run("insert into owner values (1,0,0,0,0)");
  let rust = "let mut p=Preparation{resident:Some(sample(1)),upload:None,retiring:None}; let mut c=StepContext{grant:0,paid:0,marker:std::marker::PhantomData};";
  for (const e of scenario.events) {
    if (e.op === "candidate" || e.op === "supersede") {
      db.run("update owner set candidate=?, presented=0", [e.id]);
      rust += `p.upload=Some(sample(${e.id}));`;
    } else if (e.op === "present") {
      db.run("update owner set presented=1"); rust += "p.upload.as_mut().unwrap().presented=true;";
    } else if (e.op === "advance") {
      db.run("update owner set remaining=max(0,remaining-?), retiring=case when retiring!=0 and remaining<=? then 0 else retiring end", [e.grant, e.grant]);
      const before = db.query("select * from owner").get() as any;
      const ready = !(before.presented && before.candidate && before.retiring);
      if (ready && before.presented && before.candidate) db.run("update owner set retiring=resident, remaining=case when resident=0 then 0 else 2 end, resident=candidate, candidate=0, presented=0");
      const actual = db.query("select * from owner").get() as any;
      for (const key of ["resident", "candidate", "retiring"]) if (actual[key] !== e[key]) throw new Error(`${scenario.name}: SQLite ${key}`);
      if (ready !== e.ready) throw new Error(`${scenario.name}: SQLite readiness`);
      rust += `c.grant=${e.grant};assert_eq!(p.advance_handoff(&mut c).unwrap(),${e.ready});assert_eq!((id(&p.resident),id(&p.upload),id(&p.retiring)),(${e.resident},${e.candidate},${e.retiring}));`;
    } else throw new Error(`unknown event ${e.op}`);
  }
  tests.push(`#[test] fn scenario_${index}(){${rust}}`);
}
db.close();
const harness = `#[derive(Debug)] struct OriginalTurnFailure;
struct StepContext<'a>{grant:usize,paid:usize,marker:std::marker::PhantomData<&'a ()>}
struct SampleUpload{id:u32,presented:bool,remaining:usize}
fn sample(id:u32)->SampleUpload{SampleUpload{id,presented:false,remaining:2}}
fn id(s:&Option<SampleUpload>)->u32{s.as_ref().map_or(0,|s|s.id)}
impl SampleUpload { fn presented(&self)->bool{self.presented} fn close_step(&mut self,c:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let n=c.grant.min(self.remaining);self.remaining-=n;c.grant-=n;c.paid+=n;Ok(self.remaining==0)} }
struct Preparation{resident:Option<SampleUpload>,upload:Option<SampleUpload>,retiring:Option<SampleUpload>}
impl Preparation { ${method} }
${tests.join("\n")}
mod producer {
use super::{OriginalTurnFailure,StepContext};
#[derive(Clone,Copy,PartialEq)] struct Pose(u8);
struct Sample{pose:Pose,settled:bool,version:u64}
struct Source{mesh_version:u64} struct Mesh;
impl Mesh{fn patch_count(&self)->Option<usize>{Some(1)}}
#[derive(Clone,Copy)] struct PreparedMeshPreviewIdentity(u64);
impl PreparedMeshPreviewIdentity {fn new(_: &str,v:u64,_:&str,_:u64)->Option<Self>{Some(Self(v))}fn version(&self)->u64{self.0}}
fn preview_key(_:u64)->[u8;1]{*b"x"}
enum PreparedMeshPreviewStatus{Pending{next_page:u64},Sealed{next_page:u64},Invalid{next_page:u64}}
struct SampleUpload{id:u64,shown:bool,remaining:usize,cancelled:bool,marker:bool}
impl SampleUpload {
 fn presented(&self)->bool{self.shown} fn cancel(&mut self){self.cancelled=true}
 fn status(&self)->PreparedMeshPreviewStatus{if self.cancelled{PreparedMeshPreviewStatus::Invalid{next_page:0}}else{PreparedMeshPreviewStatus::Sealed{next_page:1}}}
 fn close_step(&mut self,c:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let n=c.grant.min(self.remaining);self.remaining-=n;c.grant-=n;c.paid+=n;Ok(self.remaining==0)}
 fn prepare_page(&mut self,_:&Mesh,_:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}
 fn prepare_marker(&mut self,_:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{self.marker=true;Ok(())}
 fn needs_draw(&self)->bool{false} fn sealed(&self)->Option<(PreparedMeshPreviewIdentity,())>{Some((PreparedMeshPreviewIdentity(self.id),()))}
 fn admit(_:PreparedMeshPreviewIdentity,_:&Mesh,_:&mut StepContext<'_>)->Result<Option<Self>,OriginalTurnFailure>{Ok(None)}
}
fn sample(id:u64)->SampleUpload{SampleUpload{id,shown:false,remaining:2,cancelled:false,marker:false}}
struct Preparation{resident:Option<SampleUpload>,upload:Option<SampleUpload>,retiring:Option<SampleUpload>,sample:Option<Sample>,mesh:Mesh,source:Source,alias:u64,refused_pose:Option<Pose>,retried_pose:Option<Pose>}
impl Preparation { ${method} ${uploadMethod} }
fn context()->StepContext<'static>{StepContext{grant:0,paid:0,marker:std::marker::PhantomData}}
fn pair()->Preparation{Preparation{resident:Some(sample(1)),upload:Some(sample(2)),retiring:None,sample:Some(Sample{pose:Pose(2),settled:true,version:2}),mesh:Mesh,source:Source{mesh_version:1},alias:1,refused_pose:None,retried_pose:None}}
#[test] fn sealed_marker_admission_keeps_accepted_resident(){let mut p=pair();let mut c=context();p.step_upload(Pose(2),"base",false,&mut c).unwrap();assert_eq!(p.resident.as_ref().unwrap().id,1);assert!(p.upload.as_ref().unwrap().marker);assert!(p.retiring.is_none());p.upload.as_mut().unwrap().shown=true;p.step_upload(Pose(2),"base",false,&mut c).unwrap();assert_eq!(p.resident.as_ref().unwrap().id,2);assert_eq!(p.retiring.as_ref().unwrap().id,1);}
#[test] fn newer_pose_cancels_candidate_only_after_paid_close(){let mut p=pair();let mut c=context();p.step_upload(Pose(3),"base",false,&mut c).unwrap();assert!(p.upload.as_ref().unwrap().cancelled);assert_eq!(p.resident.as_ref().unwrap().id,1);c.grant=2;p.step_upload(Pose(3),"base",false,&mut c).unwrap();assert!(p.upload.is_none());assert_eq!(p.resident.as_ref().unwrap().id,1);assert_eq!(c.paid,2);}
}`;
const out = join(dirname(import.meta.path), "🗑️generated"); mkdirSync(out, { recursive: true });
writeFileSync(join(out, "preview-host-handoff.rs"), harness);
console.log(`SQLite verified ${cases.length} neutral handoff scenarios; extracted production handoff`);
