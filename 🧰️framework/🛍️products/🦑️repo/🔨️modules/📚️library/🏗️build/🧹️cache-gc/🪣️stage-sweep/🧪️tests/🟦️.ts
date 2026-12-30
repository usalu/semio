/** 🪣️ Contract: a stage overlay is removed only through one function, used by the `land-overlays` bound and by the disk emergency: never held, owned or mounted, compared under its writer lock, what only it holds rescued and verified, the journal written before it goes. The emergency order is language-agnostic (`./🧫️fixtures/🔣️.json`) and a Python oracle decides it independently.
 * @see ../🟦️.ts */
import {afterEach,beforeEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,linkSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {basename,join} from "node:path";
import {createHash} from "node:crypto";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {cacheRootDirectoryV1,readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import policy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {stageOverlayLockV1,stageOverlayNameV1} from "../../../🚉️land/🎭️stage-run/🟦️.ts";
import {writeLandCheckoutRecordV1} from "../../../🚉️land/🏷️checkout/🟦️.ts";
import {realDiskWritersV1} from "../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
import {STAGE_SWEEP_POLICY_V1,STAGE_SWEEP_V1,cacheStageLockHeldV1,planStageEmergencyV1,releaseStageOverlayV1,stageDeferralFileV1,stageDifferencesV1,stageEntryV1,stageFolderV1,stageLabelV1,stageLabelsOfSessionV1,stageLastUseV1,stageNamedFoldersV1,stageRecordedBlobsV1,stageCleanerLockV1,stageStandingV1,stageSweepTextV1,sweepStageEmergencyV1,sweepStageTrashV1,type StageEmergencyV1,type StageVerifyV1} from "../🟦️.ts";

const HOUR=3_600_000,now=Date.now();
let folder="",base="",live="",stages="";
beforeEach(()=>{folder=realpathSync(mkdtempSync(join(tmpdir(),"semio-stage-sweep-")));base=join(folder,".l","3f08");live=join(folder,"live");stages=join(folder,".local","share","semio");for(const path of [base,live,stages])mkdirSync(path,{recursive:true});});
afterEach(()=>{rmSync(folder,{recursive:true,force:true});});

const aged=(path:string,ageMs:number)=>utimesSync(path,(now-ageMs)/1000,(now-ageMs)/1000);
function put(root:string,file:string,text:string,ageMs:number=100*HOUR):void{mkdirSync(join(root,file,".."),{recursive:true});writeFileSync(join(root,file),text);aged(join(root,file),ageMs);}
function stage(name:string,ageMs:number,parent:string=base):string{
 const path=join(parent,name);
 for(const [root,file,text] of [[live,"deep/er/file","x"],[path,"deep/er/file","x"],[live,"set/aside","y"],[path+".real","set/aside","y"]] as const)put(root,file,text);
 writeFileSync(join(path,".land-overlay"),"");writeFileSync(path+".lock","");writeFileSync(path+".sync.json","{}");
 for(const file of [join(path,".land-overlay"),path+".lock",path+".sync.json",path+".real",path])aged(file,ageMs);
 return path;
}
const lines:string[]=[];
const left=()=>readdirSync(base).sort();
const parts=(name:string)=>[name,name+".lock",name+".real",name+".sync.json"];
const emergency=(request:Partial<StageEmergencyV1>={})=>{lines.length=0;return sweepStageEmergencyV1({folder:base,nowMs:now,quietMs:STAGE_SWEEP_POLICY_V1.quietMs,recent:0,write:line=>lines.push(line),mounts:()=>[],owners:()=>new Set(),stageRoot:stages,live:()=>live,recorded:async()=>new Set(),...request});};
const rescueRoot=()=>join(folder,".l",".r");
const rescues=()=>existsSync(rescueRoot())?readdirSync(rescueRoot(),{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>join(rescueRoot(),entry.name)):[];
const journal=()=>readFileSync(join(rescueRoot(),STAGE_SWEEP_POLICY_V1.journal),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {overlay:string;action:string;reason:string;bytes:null;rescued:{files:number;links:number;reasons:Record<string,number>}|null;compared:number|null});
const record=()=>JSON.parse(readFileSync(join(rescues()[0]!,"record.json"),"utf8"));

test("the fixture matches its schema and the emergency cases and entries are decided as the python oracle decides them",()=>{
 expect(validateJsonSchemaSubset(schema.definitions.Fixture,fixture,schema)).toEqual([]);
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(import.meta.dir,"..","🧬️schema","🔣️.json"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"}).stdout);
 expect(fixture.entries.map(row=>({entry:row.entry,kind:stageEntryV1(row.entry)}))).toEqual(fixture.entries as never);
 expect(oracle.entries).toEqual(fixture.entries);
 for(const[index,row]of fixture.emergency.entries()){
  const plan=planStageEmergencyV1(row.stages,row.trash,{recent:row.recent,quietMs:STAGE_SWEEP_POLICY_V1.quietMs});
  expect([row.id,plan.order,plan.kept]).toEqual([row.id,row.order,row.kept] as never);
  expect(oracle.emergency[index]).toEqual({id:row.id,order:row.order,kept:row.kept});
 }
});

test("every text exists in both languages",()=>{
 expect(Object.keys(schema.definitions.Texts.const.de)).toEqual(Object.keys(schema.definitions.Texts.const.en));
 expect(stageSweepTextV1("de","emergency-removed",{name:"st-a"})).toBe("Stage-Overlay st-a entfernt");
});

test("stage folders are told from their lock, manifest, set-aside and trash names and the lane label is read back",()=>{
 for(const row of fixture.names){expect([row.entry,stageFolderV1(row.entry)]).toEqual([row.entry,row.stage]);if(row.stage)expect(stageLabelV1(row.entry)).toBe(row.label!);}
 expect([STAGE_SWEEP_V1.trash.test(".gc-0a1b2c"),stageFolderV1(".gc-0a1b2c"),STAGE_SWEEP_V1.trash.test("st-a-0a1b2c")]).toEqual([true,false,false]);
});

test("a session owns the stage labels of its id, agent and cargo lane",()=>{
 const labels=stageLabelsOfSessionV1({id:"agent-0123456789abcdef0123",agent:{id:"claude-code-9f8e7d6c",client:"claude-code",origin:"process"},resources:{cargo:{lane:"agent-0123456789abcdef0123"}}} as never);
 expect([...labels].sort()).toEqual(["agent-0123456789","claude-code-9f8e"]);
});

test("a real held writer lock is seen, a free or absent one is not",()=>{
 const lock=join(base,"st-agent-1-abcdef.lock");
 expect(cacheStageLockHeldV1(lock)).toBe(false);
 const writer=preparePersistentPhysicalLockV1(lock);
 try{expect(writer.tryLock("exclusive")).toBe(true);expect(cacheStageLockHeldV1(lock)).toBe(true);}finally{writer.close();}
 expect(cacheStageLockHeldV1(lock)).toBe(false);
});

test("the last use is the newest of marker, manifest and lock, and the folder only when there is none",()=>{
 const path=stage("st-a-000001",50*HOUR);
 aged(path,0);expect(Math.round((now-stageLastUseV1(path))/HOUR)).toBe(50);
 aged(path+".sync.json",3*HOUR);expect(Math.round((now-stageLastUseV1(path))/HOUR)).toBe(3);
 const bare=join(base,"st-b-000002");mkdirSync(bare);aged(bare,7*HOUR);
 expect(Math.round((now-stageLastUseV1(bare))/HOUR)).toBe(7);
});

test("the git blob id of a file is the one git computes",async()=>{
 put(live,"f","content\n");spawnSync("git",["init","-q"],{cwd:live});
 const id=spawnSync("git",["hash-object","-w","f"],{cwd:live,encoding:"utf8"}).stdout.trim();
 expect(createHash("sha1").update("blob 8\0content\n").digest("hex")).toBe(id);
 expect([...await stageRecordedBlobsV1(live,[id,"0".repeat(40)])]).toEqual([id]);
});


test("a base without a checkout cannot be compared, and a comparison can be cancelled",async()=>{
 const path=stage("st-a-000001",48*HOUR),controller=new AbortController();controller.abort();
 await expect(stageDifferencesV1(path,{live,signal:controller.signal})).rejects.toThrow();
 expect(left()).toEqual(parts("st-a-000001"));
});

test("an overlay used after it was chosen is not detached",async()=>{
 const path=stage("st-used-aaaaaa",48*HOUR),chosen=stageLastUseV1(path);
 writeFileSync(path+".sync.json","{}");
 expect([(await releaseStageOverlayV1(path,chosen,{live,signal:new AbortController().signal,rescue:async()=>({folder:""}),record:()=>true})).outcome,existsSync(path)]).toEqual(["changed",true]);
});

test("the warm slots of a landing are never touched, whatever their lock folder says",async()=>{
 for(const name of ["warm-0","warm-1"]){put(join(base,name),"f","w",900*HOUR);put(join(base,name+".lock"),"pid","1",900*HOUR);put(base,name+".sync.json","{}",900*HOUR);}
 const before=left();
 expect([await emergency(),left()]).toEqual([[],before]);
});

test("an emergency takes trash, then an overlay without stage, and stops once enough is free",async()=>{
 const named=join(stages,"kept-stage");mkdirSync(named);
 const existing=stageOverlayNameV1(realpathSync(named),"agent"),path=stage(existing,90*HOUR),orphan=stage("st-orphan-aaaaaa",5*HOUR);
 put(join(base,"trash-pool-1-0a1b2c"),"f","t");
 expect(await emergency({enough:()=>!existsSync(orphan)})).toEqual(["st-orphan-aaaaaa"]);
 expect([existsSync(join(base,"trash-pool-1-0a1b2c")),existsSync(path),rescues()]).toEqual([false,true,[]]);
 expect(journal().map(row=>[basename(row.overlay),row.action,row.bytes])).toEqual([["trash-pool-1-0a1b2c","removed",null],["st-orphan-aaaaaa","removing",null]]);
 expect(await emergency({enough:()=>true})).toEqual([]);
});

test("edited, added and incomparable files are copied, verified and recorded before the overlay goes, and a link out is recorded, not followed",async()=>{
 const outside=join(folder,"outside");mkdirSync(outside);writeFileSync(join(outside,"secret"),"precious");
 const path=stage("st-edit-aaaaaa",48*HOUR);
 put(path,"deep/er/file","edited",30*HOUR);put(path,"added.md","mine",30*HOUR);put(path+".real","set/aside","changed",90*HOUR);
 symlinkSync(outside,join(path,"deep","out"),"junction");symlinkSync(join(live,"deep"),join(path,"deep","tool"),"junction");aged(path,48*HOUR);
 expect(await emergency()).toEqual(["st-edit-aaaaaa"]);
 const[rescue]=rescues(),record=JSON.parse(readFileSync(join(rescue!,"record.json"),"utf8"));
 expect([record.stage,record.from,record.live,record.files.map((file:{path:string})=>file.path),record.links.map((link:{path:string})=>link.path)]).toEqual(["st-edit-aaaaaa",path,live,["added.md","deep/er/file","set/aside"],["deep/out"]]);
 for(const file of record.files)expect(createHash("sha256").update(readFileSync(join(rescue!,file.aside?"a":"f",file.path))).digest("hex")).toBe(file.sha256);
 expect([existsSync(path),readdirSync(outside),left()]).toEqual([false,["secret"],[]]);
 expect(journal().at(-1)!.rescued).toMatchObject({files:3,links:1,reasons:{"after-sync":2,unproven:1,incomparable:0}});
 expect(record.reasons).toEqual({"after-sync":2,unproven:1,incomparable:0});
});

test("without a checkout nothing can be compared, so everything is rescued",async()=>{
 stage("st-lost-aaaaaa",48*HOUR);
 await emergency({live:()=>undefined});
 const record=JSON.parse(readFileSync(join(rescues()[0]!,"record.json"),"utf8"));
 expect(record.files.map((file:{path:string;kind:string})=>[file.path,file.kind])).toEqual([["deep/er/file","incomparable"],["set/aside","incomparable"]]);
});

test("a failed copy, a full budget and a full disk keep the overlay, leave no half rescue and let the next one be tried",async()=>{
 const edited=stage("st-edit-aaaaaa",48*HOUR),clean=stage("st-clean-bbbbbb",40*HOUR);put(edited,"added.md","mine");aged(edited,48*HOUR);
 for(const[rescue,reason]of [[{copy:async()=>{throw Error("broken");}},"copy"],[{budgetBytes:1},"budget"],[{freeBytes:()=>0},"disk"]] as const){
  await emergency({rescue,enough:()=>false});
  expect([existsSync(edited),rescues(),journal().filter(row=>row.action==="refused").at(-1)!.reason]).toEqual([true,[],reason]);
 }
 expect(existsSync(clean)).toBe(false);
 await emergency({rescue:{budgetBytes:1}});
 expect(lines[0]).toContain("The rescue budget of stage overlays is full");
 expect(lines[0]).toContain("Das Rettungsbudget der Stage-Overlays ist voll");
});

test("a held lock is refused and recorded",async()=>{
 const path=stage("st-held-aaaaaa",48*HOUR),release=stageOverlayLockV1(path);
 try{expect(await emergency()).toEqual([]);}finally{release();}
 expect([existsSync(path),journal().map(row=>row.reason)]).toEqual([true,["lock"]]);
});

test("a stop between the copy and the removal keeps the overlay and the next run reuses the same rescue",async()=>{
 const path=stage("st-crash-aaaaaa",48*HOUR);put(path,"added.md","mine");aged(path,48*HOUR);
 await emergency({rename:()=>{throw Error("power lost");}});
 expect([existsSync(path),rescues().length]).toEqual([true,1]);
 aged(path,48*HOUR);
 expect(await emergency()).toEqual(["st-crash-aaaaaa"]);
 expect([existsSync(path),rescues().length]).toEqual([false,1]);
});

test("a cancelled emergency leaves the overlay and no half rescue",async()=>{
 const path=stage("st-stop-aaaaaa",48*HOUR);put(path,"added.md","mine");aged(path,48*HOUR);
 const controller=new AbortController();
 await expect(emergency({signal:controller.signal,rescue:{copy:async()=>{controller.abort();}}})).rejects.toThrow();
 expect([existsSync(path),rescues(),cacheStageLockHeldV1(path+".lock")]).toEqual([true,[],false]);
});

test("the pool is never touched, its trash goes, and a look-alike stays and is recorded as unknown",async()=>{
 for(const name of ["pool-0","pool-12"]){for(const suffix of ["",".real"])put(join(base,name+suffix),"f","p",900*HOUR);for(const suffix of [".lock",".sync.json"])put(base,name+suffix,"",900*HOUR);}
 const pool=left(),trash=["trash-pool-0-0a1b2c","trash-pool-12-ffffff"],unknown=["trash-pool-3","trash-pool-x"];
 for(const name of [...trash,...unknown])put(join(base,name),"deep/f","t");
 await emergency();
 expect(left()).toEqual([...pool,...unknown].sort());
 expect(journal().filter(row=>row.reason==="unknown").map(row=>basename(row.overlay))).toEqual(unknown);
});

test("an overlay the live tree moved past goes without a rescue when its old versions are in the object store",async()=>{
 const git=(...args:string[])=>spawnSync("git",args,{cwd:live,encoding:"utf8"});
 stage("st-committed-aaaaaa",48*HOUR);
 expect(git("init","-q").status).toBe(0);expect(git("hash-object","-w","deep/er/file","set/aside").status).toBe(0);
 put(live,"deep/er/file","moved on",HOUR);put(live,"set/aside","moved on too",HOUR);put(live,"new-since","n",HOUR);
 expect(await emergency({recorded:stageRecordedBlobsV1})).toEqual(["st-committed-aaaaaa"]);
 expect(rescues()).toEqual([]);
});

test("a file the stage folder holds needs no rescue, a changed one does",async()=>{
 const named=join(stages,"kept-stage");put(named,"tree/added.md","staged");put(named,"tree/other.md","staged");
 const path=stage(stageOverlayNameV1(realpathSync(named),"agent"),48*HOUR);
 put(path,"added.md","staged");put(path,"other.md","edited");aged(path,48*HOUR);
 await emergency();
 expect(record().files.map((file:{path:string})=>file.path)).toEqual(["other.md"]);
});

test("an overlay whose record cannot be written stays, while the trash still goes",async()=>{
 const path=stage("st-record-aaaaaa",48*HOUR);put(join(base,".gc-0a1b2c"),"f","t");
 mkdirSync(join(rescueRoot(),STAGE_SWEEP_POLICY_V1.journal),{recursive:true});
 expect(await emergency()).toEqual([]);
 expect([existsSync(path),existsSync(join(path,".land-overlay")),existsSync(join(base,".gc-0a1b2c"))]).toEqual([true,true,false]);
});

test("the land-overlays bound removes old stage overlays with their side files through the same removal, staged or not, keeps a held one whole and leaves the lanes and a warm slot",async()=>{
 writeLandCheckoutRecordV1(base,live);
 const old=stage("st-old-aaaaaa",96*HOUR),edited=stage("st-edit-bbbbbb",96*HOUR),named=join(stages,"kept-stage");mkdirSync(named);
 const kept=stage(stageOverlayNameV1(realpathSync(named),"agent"),96*HOUR);
 const held=stage("st-held-eeeeee",96*HOUR);
 for(const name of ["s","c","warm-0"]){mkdirSync(join(base,name));aged(join(base,name),96*HOUR);}
 put(edited,"added.md","mine",96*HOUR);for(const path of [join(edited,"added.md"),edited])aged(path,96*HOUR);
 for(const name of ["st-young-cccccc","st-young-dddddd"])stage(name,0);
 for(const file of [join(old,"deep"),join(old,"deep","er"),join(edited,"deep"),join(edited,"deep","er"),join(kept,"deep"),join(kept,"deep","er"),old+".real",join(old+".real","set"),edited+".real",join(edited+".real","set"),kept+".real",join(kept+".real","set"),join(held,"deep"),join(held,"deep","er"),held+".real",join(held+".real","set")])aged(file,96*HOUR);
 const writer=realDiskWritersV1({workspace:live,home:folder,tmp:join(folder,"tmp"),uid:0,environment:{},now:()=>now}).find(row=>row.row.id==="land-overlays")!;
 const release=stageOverlayLockV1(held);
 try{await writer.collect!({needBytes:0});}finally{release();}
 expect(left()).toEqual([...["st-held-eeeeee","st-young-cccccc","st-young-dddddd"].flatMap(parts),"c","s","warm-0"].sort());
 expect(record().files.map((file:{path:string})=>file.path)).toEqual(["added.md"]);
 expect(journal().map(row=>basename(row.overlay)+" "+row.action+" "+row.reason).sort()).toContain(basename(kept)+" removing older than the bound");
});

test("the standing of a file is decided as the shared vectors say and as the python oracle does",()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(import.meta.dir,"..","🧬️schema","🔣️.json"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"}).stdout).standing;
 for(const[index,row]of fixture.standing.entries())expect([row.id,stageStandingV1(row,row.base,row.at),oracle[index]]).toEqual([row.id,row.standing,row.standing]);
});

const refreshed=(path:string,at:number)=>{writeFileSync(path+".sync.json",JSON.stringify({at}));for(const file of [join(path,".land-overlay"),path+".lock",path+".sync.json",path+".real",path])aged(file,48*HOUR);};
const differing=(path:string,request:Partial<StageVerifyV1>={})=>stageDifferencesV1(path,{live,signal:new AbortController().signal,recorded:async()=>new Set(),...request});
const named=(found:Awaited<ReturnType<typeof differing>>)=>found.files.map(file=>file.path);
const run=(command:string,...args:string[])=>{const done=spawnSync(command,args,{encoding:"utf8"});expect(done.status,done.stderr).toBe(0);};

for(const[when,offset]of [["before",60_000],["after",-HOUR]] as const)test("a file laid into an overlay with its old time kept "+when+" the last refresh is saved: cp -p over a file, a new file, an unpacked archive, a hard link",async()=>{
 const path=stage("st-laid-aaaaaa",48*HOUR),source=join(folder,"source");
 put(source,"deep/er/file","y",200*HOUR);put(source,"set/aside","longer",200*HOUR);put(source,"new.md","mine",200*HOUR);put(source,"packed/inside.md","packed",200*HOUR);put(source,"linked.md","linked",200*HOUR);
 run("cp","-p",join(source,"deep/er/file"),join(path,"deep/er/file"));
 run("cp","-p",join(source,"set/aside"),join(path+".real","set/aside"));
 run("cp","-p",join(source,"new.md"),join(path,"new.md"));
 run("tar","-cf",join(folder,"packed.tar"),"-C",source,"packed");run("tar","-xf",join(folder,"packed.tar"),"-C",path);
 linkSync(join(source,"linked.md"),join(path,"linked.md"));
 refreshed(path,Date.now()+offset);
 const laid=["deep/er/file","linked.md","new.md","packed/inside.md","set/aside"];
 expect(named(await differing(path))).toEqual(laid);
 expect(await emergency()).toEqual(["st-laid-aaaaaa"]);
 expect(record().files.map((file:{path:string})=>file.path)).toEqual(laid);
 for(const file of record().files)expect(readFileSync(join(rescues()[0]!,file.aside?"a":"f",file.path),"utf8")).toBe(readFileSync(join(source,file.path),"utf8"));
 expect(journal().at(-1)!.compared).toBe(5);
});

test("other content with the very size and time of the live file is read and saved when it was written after the last refresh",async()=>{
 const path=stage("st-same-aaaaaa",48*HOUR),source=join(folder,"source");put(source,"deep/er/file","z");
 run("cp","-p",join(source,"deep/er/file"),join(path,"deep/er/file"));
 refreshed(path,Date.now()-HOUR);
 expect(named(await differing(path))).toEqual(["deep/er/file"]);
});

test("a renamed folder and a hard link in place of a file are saved although no time of theirs is new",async()=>{
 const path=stage("st-moved-aaaaaa",48*HOUR);
 renameSync(join(path,"deep"),join(path,"moved"));
 put(folder,"other","z",200*HOUR);rmSync(join(path+".real","set/aside"));linkSync(join(folder,"other"),join(path+".real","set/aside"));
 refreshed(path,Date.now()+60_000);
 expect(named(await differing(path))).toEqual(["moved/er/file","set/aside"]);
});

test("only what the metadata cannot prove is read, the row says how many, and a comparison that reaches a bound keeps the overlay",async()=>{
 const path=stage("st-bound-aaaaaa",48*HOUR);
 refreshed(path,Date.now()+60_000);
 expect(await differing(path)).toMatchObject({files:[],compared:0});
 refreshed(path,Date.now()-HOUR);
 expect(await differing(path)).toMatchObject({files:[],compared:2});
 for(const[limits,compared]of [[{files:1},1],[{bytes:1},1],[{milliseconds:0},0]] as const){
  rmSync(memory(path),{force:true});
  expect(await emergency({limits,enough:()=>false})).toEqual([]);
  expect([existsSync(path),rescues(),cacheStageLockHeldV1(path+".lock")]).toEqual([true,[],false]);
  expect(journal().at(-1)).toMatchObject({action:"refused",reason:"comparison",compared});
  expect(lines.at(-1)).toContain("reached its bound after "+compared+" files");
  expect(lines.at(-1)).toContain("seine Grenze");
 }
 rmSync(memory(path));
 expect(await emergency()).toEqual(["st-bound-aaaaaa"]);
 expect(journal().at(-1)).toMatchObject({action:"removing",compared:2});
});

const DAY=24*HOUR,memory=(path:string)=>stageDeferralFileV1(rescueRoot(),path);
const bounded=async()=>{
 const path=stage("st-again-aaaaaa",48*HOUR);refreshed(path,Date.now()-HOUR);
 expect(await emergency({limits:{files:1}})).toEqual([]);
 expect(journal().at(-1)).toMatchObject({reason:"comparison",compared:1,until:new Date(now+DAY).toISOString()});
 expect(lines.at(-1)).toContain("not compared again until "+new Date(now+DAY).toISOString());
 expect(lines.at(-1)).toContain("nicht wieder verglichen");
 return path;
};

test("after a bound the overlay is kept for a day without reading a file, and the row says until when",async()=>{
 const path=await bounded();
 for(const request of [{limits:{files:1}},{},{nowMs:now+DAY-1}]){
  expect(await emergency(request)).toEqual([]);
  expect(existsSync(path)).toBe(true);
  expect(journal().at(-1)).toMatchObject({action:"refused",reason:"comparison-deferred",compared:0,until:new Date(now+DAY).toISOString(),note:{en:expect.stringContaining("not compared again until"),de:expect.stringContaining("nicht wieder verglichen")}});
 }
});

test("a day later the overlay is compared again, and its memory goes with it",async()=>{
 const path=await bounded(),file=memory(path);
 expect(await emergency({nowMs:now+DAY})).toEqual(["st-again-aaaaaa"]);
 expect([journal().at(-1)!.compared,existsSync(file)]).toEqual([2,false]);
});

test("a refresh since the bound has the overlay compared at once",async()=>{
 const path=await bounded();
 refreshed(path,Date.now()-HOUR/2);
 expect(await emergency()).toEqual(["st-again-aaaaaa"]);
});

test("a damaged memory, or one from the future, costs one more comparison and removes nothing unproven",async()=>{
 const path=await bounded();
 for(const damaged of ["{",JSON.stringify({at:now+DAY,refreshed:null}),"null"]){
  writeFileSync(memory(path),damaged);
  expect(await emergency({limits:{files:1}})).toEqual([]);
  expect([existsSync(path),journal().at(-1)!.reason,journal().at(-1)!.compared]).toEqual([true,"comparison",1]);
 }
 writeFileSync(memory(path),"{");
 expect(await emergency()).toEqual(["st-again-aaaaaa"]);
});

test("without a sync record the overlay marker stands for the last refresh, without both every file is read",async()=>{
 const path=stage("st-norecord-aaaaaa",48*HOUR),marker=join(path,".land-overlay");
 utimesSync(marker,(Date.now()+HOUR)/1000,(Date.now()+HOUR)/1000);
 expect(await differing(path)).toMatchObject({files:[],compared:0});
 rmSync(marker);
 expect(await differing(path)).toMatchObject({files:[],compared:2});
});

test("the host root is the directory under ~/.l",()=>{
 const ledger=readCacheLedgerV1(policy);
 expect(cacheRootDirectoryV1("/workspace",ledger,"host",{})).toBe(join(homedir(),".l"));
});

test("the idle removal takes exactly the known trash, one entry at a time, and leaves every overlay, pool, slot and look-alike",async()=>{
 const keep=["st-agent-aaaaaa","pool-0","pool-0.holder.json","warm-0","warm-0.packages.json","trash-warm-3","trash-pool-1-0a1b2"],trash=[".gc-0a1b2c","trash-pool-1-0a1b2c","trash-warm-0-0a1b2c","trash-warm-0-0a1b2c.packages.json","trash-warm-0-0a1b2c.real"];
 for(const name of [...keep,...trash])name.endsWith(".json")?writeFileSync(join(base,name),"{}"):put(join(base,name),"deep/f","t");
 const written:string[]=[],run=(busy:()=>boolean,dryRun=false)=>sweepStageTrashV1({bases:[base],dryRun,busy,write:line=>written.push(line),lockRoot:rescueRoot()});
 expect([await run(()=>false,true),written.map(line=>basename(line)),left()]).toEqual([0,[...trash].sort(),[...keep,...trash].sort()]);
 expect([await run(()=>true),left()]).toEqual([0,[...keep,...trash].sort()]);
 written.length=0;
 expect(await run(()=>written.length>=2)).toBe(2);
 expect(await run(()=>false)).toBe(trash.length-2);
 expect(left()).toEqual([...keep].sort());
});

test("one cleaner per base: while one holds the lock the idle removal and the emergency leave the base alone",async()=>{
 const path=stage("st-locked-aaaaaa",48*HOUR);put(join(base,".gc-0a1b2c"),"f","t");
 const release=stageCleanerLockV1(base,rescueRoot())!;
 try{
  expect(stageCleanerLockV1(base,rescueRoot())).toBeUndefined();
  expect([await sweepStageTrashV1({bases:[base],dryRun:false,busy:()=>false,write:()=>{},lockRoot:rescueRoot()}),await emergency(),existsSync(path),existsSync(join(base,".gc-0a1b2c"))]).toEqual([0,[],true,true]);
 }finally{release();}
 expect(await emergency()).toEqual(["st-locked-aaaaaa"]);
});
