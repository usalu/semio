import {dirname,join,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {Database} from "bun:sqlite";
const root=resolve(process.cwd())+sep;
const plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const liveFiles=[
  plugin+"🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs",
  plugin+"🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json",
  plugin+"🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs",
];
const staged=process.env.DRAW_VERIFY_LIVE_ARCHIVE==="1"
  ? new Map(await Promise.all(liveFiles.map(async path=>[path,await Bun.file(root+path).text()])))
  : (await import("./stage-archive-poll-progress.mjs")).staged;
const ticket=dirname(fileURLToPath(import.meta.url)),out=join(ticket,"🗑️generated");

const policy=[...staged].find(([p])=>p.endsWith("🚦️archive-stall-policy/🦀️.rs"))[1];
const corpus=JSON.parse([...staged].find(([p])=>p.endsWith("🚦️archive-stall-policy/🔣️.json"))[1]);
const archive=await Bun.file(root+"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs").text();
const slice=(s,a,b)=>{let x=s.indexOf(a),y=s.indexOf(b,x);if(x<0||y<0)throw Error("missing "+a);return s.slice(x,y)};
const wait=slice(archive,"#[derive(Clone, Copy, Debug)]\npub struct StallWait<W>","\n/// 📊️ The operations done");
const tracker=slice(policy,"#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub struct ArchiveStallObservation","\n#[cfg(test)]");
const consts=policy.match(/pub const DOCUMENT_ARCHIVE_WAIT_CEILING_(?:US|POLLS):u64=\d[\d_]*;/g);
if(consts?.length!==2)throw Error("ceiling anchors");
let tests="";
for(const row of [...corpus.holds,...corpus.scenarios]) {
 if(!row.turns.some(x=>x.pollCompleted!==undefined)||!row.turns.some(x=>x.progress===true))continue;
 let body="let mut tracker=ArchiveStallTracker::default(); let mut expired=false; let mut observations=0u64;";
 for(const turn of row.turns) {
  if(turn.progress){body+="tracker.progress();";continue}
  if(turn.pollCompleted===undefined)continue;
  const now=turn.nowUs==null?"None":`Some(${turn.nowUs})`,live=turn.live===false?"false":"true";
  body+=`for _ in 0..${turn.repeat??1} {if !expired {observations+=1;expired=tracker.observe_poll(${now},${turn.pollCompleted},${live}).expired;}}`;
 }
 body+=row.expectBy?`assert!(expired);assert_eq!(observations,${row.expectObservation});`:"assert!(!expired);";
 tests+=`#[test] fn case_${tests.length}(){${body}}\n`;
}
const ladder=[...staged].find(([p])=>p.endsWith("instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs"))[1];
const effect=slice(ladder,"#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nenum ArchiveWaitEffect","\n#[cfg(test)]");
const expression=slice(ladder,"archive_wait_effect(matches!(unit,MaintenanceUnit::Stage(8|14|24)",",archive_waited)").replace("archive_wait_effect(","").replace("self.ingest.document_blocks_pending_effects()","blocked");
const classifier="#[derive(Clone,Copy)] enum MaintenanceUnit{Stage(u8),Pressure(u8)}\n"+effect+"\nfn classify(unit:MaintenanceUnit,blocked:bool)->ArchiveWaitEffect{archive_wait_effect("+expression+",true)}\n#[test] fn dependency_classification(){for (stage,blocked,want) in [(15,true,true),(15,false,false),(14,false,true),(24,false,true),(3,true,false)]{assert_eq!(classify(MaintenanceUnit::Stage(stage),blocked)==ArchiveWaitEffect::Clear,want);}}\n";
let code=classifier+wait+"\n"+consts.join("\n")+"\npub fn archive_wait_expired(x:u64)->bool{x>=DOCUMENT_ARCHIVE_WAIT_CEILING_US}\npub fn archive_polls_expired(x:u64)->bool{x>=DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS}\n"+tracker+"\n"+tests;
if(process.env.ARCHIVE_PRE_FIX)code=code.replace("pub fn progress(&mut self){self.clear();self.clear_poll()}","pub fn progress(&mut self){self.clear()}");
const file=join(out,"archive-poll-progress-test.rs"),bin=join(out,process.platform==="win32"?"archive-poll-progress-test.exe":"archive-poll-progress-test");await Bun.write(file,code);
const rust=process.env.DRAW_PINNED_RUSTC ?? join(process.env.HOME,".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
for(const cmd of [[rust,"--edition=2021","--test",file,"-o",bin],[bin,"--nocapture"]]){const p=Bun.spawn(cmd,{stdout:"inherit",stderr:"inherit"});if(await p.exited)process.exit(1)}
const db=new Database(":memory:");
for(const [stage,blocked,expected] of [[15,1,1],[15,0,0],[14,0,1],[24,0,1],[3,1,0]]){const row=db.query("select (?1 in (8,14,24) or (?1=15 and ?2)) as result").get(stage,blocked);if(row.result!==expected)throw Error("SQLite classifier mismatch")}
db.close();console.log("SQLite independent dependency classification passed");
