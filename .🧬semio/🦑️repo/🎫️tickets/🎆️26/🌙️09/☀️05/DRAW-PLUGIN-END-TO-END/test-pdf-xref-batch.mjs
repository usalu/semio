import {dirname,join,resolve} from "node:path";import {fileURLToPath} from "node:url";import {Database} from "bun:sqlite";
const ticket=dirname(fileURLToPath(import.meta.url)),out=join(ticket,"🗑️generated"),file=join(out,"candidate-pdf-xref-batch.rs"),source=await Bun.file(file).text(),fixture=await Bun.file(join(ticket,"pdf-xref-batch-fixture.json")).json(),db=new Database(":memory:");
const scene=await Bun.file(resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🦀️.rs")).text();const helper=scene.slice(scene.indexOf("pub fn advance_original_scene"),scene.indexOf("fn scene_vector_slot"));for(const anchor of ["cx.is_cancelled()","cx.should_yield()","effect.actual().is_some()","work.blocked()","cpu >= fuel","clock.note_work(spent)"])if(!helper.includes(anchor))throw Error("scene stop anchor missing: "+anchor);
const start=source.indexOf("advance_original_scene(cx, idle, |work, effect| {");const end=source.indexOf("}).result?;",start);
if(start<0||end<0)throw Error("actual PDF callback anchor");const callback=source.slice(start+"advance_original_scene(cx, idle, |work, effect| {".length,end);
if(!callback.includes("let batching = self.xref_owned_page()"))throw Error("batch anchor");
const live=await Bun.file(resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs")).text(),liveAt=live.indexOf("advance_original_scene(cx, idle, |work, effect| {"),liveEnd=live.indexOf("}).result?;",liveAt);if(liveAt<0||liveEnd<0)throw Error("live callback anchor");const baseline=live.slice(liveAt+"advance_original_scene(cx, idle, |work, effect| {".length,liveEnd);

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));const schema=await Bun.file(join(ticket,"pdf-xref-batch.schema.json")).json();if(validateJsonSchemaSubset(schema,fixture).length)throw Error("neutral fixture violates schema");
let tests="";for(const [i,row] of fixture.cases.entries()){
 const oracle=db.query("select min(?1,(?2+19)/20,?3,case when ?2<20 then (?4>=?2) else (?4/20) end,?5,?6,?7) n").get(row.records,row.available,row.items,row.copy,row.fuel,row.maxWork,row.deadline).n;
 if(oracle!==row.expected)throw Error(row.id+" oracle "+oracle);
 tests+=`#[test] fn case_${i}(){let(mut job,mut work,mut effect)=fixture(${row.records},${row.available},${row.items},${row.copy},${row.maxWork});let count=batch(&mut job,&mut work,&mut effect,${row.fuel},${row.deadline});assert_eq!(count,${row.expected});assert_eq!(job.work,count as u64);assert_eq!(work.items,count);assert!(work.bytes<=${row.copy});assert!(!effect.allocated);}\n`;
}db.close();
tests+="#[test] fn batch_reduces_effect_entries_for_same_rows(){let(mut a,mut wa,mut ea)=fixture(10,3072,64,1000,100);let(mut b,mut wb,mut eb)=fixture(10,3072,64,1000,100);let rows=batch(&mut a,&mut wa,&mut ea,100,100);let mut effects=0;while b.xref_record_pending(){let u=b.baseline_unit(&mut wb,&mut eb);assert!(u.result.is_ok()&&u.stop);effects+=1;}assert_eq!(rows,10);assert_eq!(effects,10);assert_eq!((a.work,wa.items,wa.bytes),(b.work,wb.items,wb.bytes));}";
const shell=`#![allow(dead_code,non_snake_case)]
const PAGE:usize=3072;
#[derive(Clone,Copy,Debug)]struct Demand{copy_bytes:usize}
#[derive(Clone,Copy,Debug)]struct ValueError;
struct DocumentSceneError;impl DocumentSceneError{fn Refused(_:ValueError)->Self{Self}fn literal(_:&'static str)->Self{Self}}
struct SceneUnit<P>{result:Result<P,DocumentSceneError>,cpu:u64,semantic:u64,stop:bool}
#[derive(Clone,Copy)]struct Progress;
struct Body{pages:Vec<Vec<u8>>}struct Owners{objects:Vec<()>,output:Body}struct Fragment{at:usize,len:usize}struct Limits{max_work:u64}
struct RetainedWorkLedger{max_items:usize,items:usize,max_bytes:usize,bytes:usize,blocked:bool}
impl RetainedWorkLedger{fn admits_absolute(&self,d:Demand)->bool{self.items<self.max_items&&self.max_bytes-self.bytes>=d.copy_bytes}fn require_absolute(&mut self,_:Demand){self.blocked=true}fn note_source(&mut self,_:bool){self.items+=1}}
struct Effect{allocated:bool}
enum Storage<'a>{Original(&'a mut RetainedWorkLedger,&'a mut Effect)}
struct Job{pending:Fragment,phase:u8,object:usize,owners:Owners,destination:usize,work:u64,limits:Limits}
impl Job{
 fn xref_record_pending(&self)->bool{self.pending.at==self.pending.len&&self.phase==51&&self.object<self.owners.objects.len()}
 fn xref_owned_page(&self)->bool{self.xref_record_pending()&&self.destination==0&&self.owners.output.pages.last().is_some_and(|page|page.len()<PAGE)}
 fn next_demand(&self)->Result<Demand,ValueError>{Ok(Demand{copy_bytes:20.min(PAGE-self.owners.output.pages.last().unwrap().len())})}
 fn progress(&self)->Progress{Progress}
 fn advance_step(&mut self,s:&mut Storage<'_>)->Result<(),&'static str>{if self.work>=self.limits.max_work{return Err("limit")}let Storage::Original(w,_)=s;let count=self.next_demand().unwrap().copy_bytes;if !w.admits_absolute(Demand{copy_bytes:count}){w.blocked=true;return Ok(())}w.bytes+=count;self.owners.output.pages.last_mut().unwrap().extend(std::iter::repeat_n(0,count));self.object+=1;self.work+=1;Ok(())}
 fn baseline_unit(&mut self,work:&mut RetainedWorkLedger,effect:&mut Effect)->SceneUnit<Progress>{let demand:Result<bool,ValueError>=Ok(true);let status:Result<(),&'static str>=Ok(());${baseline}}
 fn unit(&mut self,work:&mut RetainedWorkLedger,effect:&mut Effect)->SceneUnit<Progress>{let demand:Result<bool,ValueError>=Ok(true);let status:Result<(),&'static str>=Ok(());${callback}}
}
fn fixture(records:usize,available:usize,items:usize,copy:usize,max_work:u64)->(Job,RetainedWorkLedger,Effect){(Job{pending:Fragment{at:0,len:0},phase:51,object:0,owners:Owners{objects:vec![();records],output:Body{pages:vec![vec![0;PAGE-available]]}},destination:0,work:0,limits:Limits{max_work}},RetainedWorkLedger{max_items:items,items:0,max_bytes:copy,bytes:0,blocked:false},Effect{allocated:false})}
fn batch(job:&mut Job,work:&mut RetainedWorkLedger,effect:&mut Effect,fuel:usize,deadline:usize)->usize{let mut cpu=0;for _ in 0..4096{if cpu>=fuel||cpu>=deadline||effect.allocated{break}let unit=job.unit(work,effect);assert!(unit.result.is_ok());cpu+=unit.cpu as usize;if unit.stop||work.blocked{break}}cpu}
`+tests;
const rs=join(out,"pdf-xref-batch-scheduler.rs"),bin=join(out,"pdf-xref-batch-scheduler");await Bun.write(rs,shell);
const rust=join(process.env.HOME,".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");for(const cmd of [[rust,"--edition=2021","--test",rs,"-o",bin],[bin]]){const p=Bun.spawn(cmd,{stdout:"inherit",stderr:"inherit"});if(await p.exited)process.exit(1)}console.log("SQLite neutral oracle and extracted PDF callback scheduler passed");
