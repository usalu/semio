import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {Database} from "bun:sqlite";
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {basename,dirname,extname,join,relative as relativePath,resolve,sep} from "node:path";
import {nativePromotionProofV1,nativePromotionHoldsV1,promoteNativeV1,gateCompanionsV1,gateClosureV1,runBootV1,clearBootFaultV1,nativeUpgradeHoldV1,rebaseliningV1,bootChannelPolicyV1,diskPressureV1,freeDiskInBackgroundV1,lockHolderV1,clearReplicaTmpV1,startWatchdogV1,watchdogVerdictV1,gracefulReloadV1,bootProgressV1,selfTestScaleV1,pruneRunsV1,selectRunFoldersV1,restoreGateV1,pruneSnapshots,recordBootFaultV1,adoptNativeV1,bootChannelV1,gateNativeV1,refreshGateV1,limitsV1,nativeEngineV1,nativePublicationV1,nativeRecordsV1,nativeSourceDigestsV1,nativeUpgradeV1,publishBootstrapV1,publishNativeV1,stageNativeV1,upgradeNativeFromStoreV1} from "../🟨️.mjs";
import {admitEntryScriptV1,entryDirectoryV1,entryGuardedV1,entryScriptPathV1,maintainEntryV1,migrateAgentV1,readEntryStateV1,requireEntryShapeV1} from "../🟦️.ts";
import {running,scratch,sandbox,startShim,until,ranOf,phaseOf,stopShim,put,relative,temp,fixture} from "./🧰️support.ts";

setDefaultTimeout(180_000);
afterAll(()=>{for(const proc of running)try{proc.kill("SIGKILL");}catch{}for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("a boot program whose shim was killed stops by itself and takes its daemon down with it",async()=>{
 const box=sandbox("orphan");
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 const pid=readEntryStateV1(box.entry)!.pid,alive=(id:number):boolean=>{try{process.kill(id,0);return true;}catch{return false;}};
 const child=JSON.parse(readFileSync(join(box.repo,".cache","f","boot","ready.json"),"utf8")) as {pid:number};
 expect(alive(pid)).toBe(true);expect(alive(child.pid)).toBe(true);
 shim.proc.kill("SIGKILL");
 await until(()=>!alive(pid),20_000);
 await until(()=>!alive(child.pid),20_000);
});

const blockedSupervisor=`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot");\nmkdirSync(boot,{recursive:true});\nwriteFileSync(join(root,"ran.txt"),process.env.SEMIO_FLEET_BOOT_SOURCE+" "+(process.env.SEMIO_FLEET_BOOT_BASE??""));\nwriteFileSync(join(boot,"ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nconst beat=()=>writeFileSync(join(boot,"beat.json"),JSON.stringify({version:1,pid:process.pid,parent:process.ppid,startedMs:Date.now(),wallMs:Date.now(),phase:"run",base:root,source:"worktree",lagMs:Number(process.env.FAKE_LAG??"0"),activity:"walk"}));\nbeat();setInterval(beat,100);\n`;

test("the installed boot program ends a daemon whose beat says its loop is blocked for the kill limit, leaves a loop-blocked-restart record with the declared activity, shows the end in its state and starts again",async()=>{
 const box=sandbox("blocked-entry",{supervisor:blockedSupervisor});
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_KILL_MS:"3000",SEMIO_FLEET_ENTRY_EARLY_MS:"200",FAKE_LAG:"5000"});
 const recordFile=join(box.repo,".cache","f","boot","loop-blocked-restart.json");
 await until(()=>existsSync(recordFile),60_000);
 const record=JSON.parse(readFileSync(recordFile,"utf8")) as {count:number;phase:string;reason:string;activity:string;lagMs:number};
 expect(record.count).toBeGreaterThanOrEqual(1);expect(record.phase).toBe("run");expect(record.reason).toBe("blocked");expect(record.activity).toBe("walk");expect(record.lagMs).toBe(5000);
 await until(()=>shim.out().includes("Der Daemon wurde beendet")&&shim.out().includes("event loop was blocked for 5 s in walk"),30_000);
 await stopShim(shim);
});

test("a block that outlasts the kill limit is ended once and the next start in the window gets the doubled limit, so a long block that goes on finishes instead of being ended at the same point for ever, and the end leaves evidence on every platform",async()=>{
 const box=sandbox("blocked-escalation",{supervisor:blockedSupervisor});
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_KILL_MS:"3000",SEMIO_FLEET_ENTRY_EARLY_MS:"200",FAKE_LAG:"4000"});
 const directory=join(box.repo,".cache","f","boot"),recordFile=join(directory,"loop-blocked-restart.json"),readyFile=join(directory,"ready.json");
 const record=():{count:number;streak:number;pid:number;sample:string|null}=>JSON.parse(readFileSync(recordFile,"utf8"));
 await until(()=>existsSync(recordFile),60_000);
 const first=record();
 expect(first.count).toBe(1);expect(first.streak).toBe(1);
 await until(()=>{try{return (JSON.parse(readFileSync(readyFile,"utf8")) as {pid:number}).pid!==first.pid;}catch{return false;}},30_000);
 const second=(JSON.parse(readFileSync(readyFile,"utf8")) as {pid:number}).pid;
 await Bun.sleep(4500);
 expect(record().count,"the second daemon blocks for 4 s, below its doubled limit of 6 s").toBe(1);
 expect(JSON.parse(readFileSync(readyFile,"utf8")).pid).toBe(second);
 const ended=record();
 expect(ended.sample,"a stack sample on macOS, the thread table and kernel counters elsewhere").not.toBeNull();
 expect(readFileSync(join(directory,ended.sample!),"utf8").length).toBeGreaterThan(0);
 await stopShim(shim);
});

test("watchdog silence retains its owned running beat across missing and foreign samples",async()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔣️.json"),"utf8")).watchdogSilence as {name:string;pidOffset:number|null}[];
 const silentMs=750,db=new Database(":memory:");
 try{for(const row of rows){
  const supervisor=blockedSupervisor.replace('beat();setInterval(beat,100);','beat();setInterval(()=>{},100);'),box=sandbox(row.name,{supervisor});
  const shim=startShim(box,{SEMIO_FLEET_ENTRY_SILENT_MS:String(silentMs),SEMIO_FLEET_ENTRY_EARLY_MS:"100"});
  try{
   await until(()=>phaseOf(box)==="running");
   const directory=join(box.repo,".cache","f","boot"),beatFile=join(directory,"beat.json"),recordFile=join(directory,"loop-blocked-restart.json");
   const first=JSON.parse(readFileSync(beatFile,"utf8"));
   const replacement=row.pidOffset===null?null:{...first,pid:first.pid+row.pidOffset,wallMs:Date.now(),activity:"foreign"};
   if(replacement===null)rmSync(beatFile);else writeFileSync(beatFile,JSON.stringify(replacement));
   await until(()=>existsSync(recordFile),4200);
   const record=JSON.parse(readFileSync(recordFile,"utf8"));
   const expected=db.query<{activity:string;reason:string},[number,number,string,number,string|null,number|null,number,number]>(
    "with samples(pid,activity,seen) as (values (?1,?3,?4),( ?2,?5,?6 )) select activity,'silent' as reason from samples where pid=?1 and ?7-seen>?8 order by seen desc limit 1"
   ).get(first.pid,replacement?.pid??-1,first.activity,first.wallMs,replacement?.activity??null,replacement?.wallMs??null,record.wallMs,silentMs);
   expect(record).toMatchObject({pid:first.pid,phase:"run",...expected});
   expect(expected?.reason).toBe("silent");
  }finally{await stopShim(shim);}
 }}finally{db.close();}
},22000);

test("below the disk floor of the sealed gate the boot program starts the gate collect in the background, once, and never with enough space or without a gate",async()=>{
 const entry=temp("disk"),mark=join(entry,"collected.txt");
 const seal=(floorBytes:number)=>{put(entry,"gate/🧬️schema/🔣️.json",JSON.stringify({definitions:{Policy:{const:{disk:{floorBytes}}}}}));};
 const environment={...process.env,MARK:mark},state={child:null as unknown as {exitCode:number|null;signalCode:string|null},atMs:0},lines:string[]=[];
 expect(diskPressureV1(entry,environment,()=>5)).toBeUndefined();
 expect(freeDiskInBackgroundV1({entry,environment,state,say:line=>lines.push(line),free:()=>5})).toEqual({action:"skipped"});
 seal(100);put(entry,"gate/🟨️.mjs",'import {writeFileSync} from "node:fs";writeFileSync(process.env.MARK,process.argv[2]);\n');
 expect(diskPressureV1(entry,environment,()=>5)).toEqual({floorBytes:100,freeBytes:5,below:true});
 expect(freeDiskInBackgroundV1({entry,environment,state,say:line=>lines.push(line),free:()=>500})).toEqual({action:"skipped"});
 expect(existsSync(mark)).toBe(false);
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_000,say:line=>lines.push(line),free:()=>5})).toEqual({action:"started"});
 await until(()=>existsSync(mark),10_000);expect(readFileSync(mark,"utf8")).toBe("collect");
 expect(lines.length).toBe(1);expect(lines[0]).toContain(" / ");
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_100,say:()=>{},free:()=>5})).toEqual({action:"skipped"});
 await until(()=>state.child.exitCode!==null,10_000);
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_200,say:()=>{},free:()=>5})).toEqual({action:"skipped"});
 rmSync(mark);
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_000+600_000,say:()=>{},free:()=>5})).toEqual({action:"started"});
 await until(()=>existsSync(mark),10_000);
});

test("the boot self-test bounds grow with the load per core instead of assuming an idle machine",async()=>{
 const {selfTestScaleV1}=await import("../🟨️.mjs");
 expect([selfTestScaleV1(0,10),selfTestScaleV1(9.9,10),selfTestScaleV1(10.1,10),selfTestScaleV1(47,10),selfTestScaleV1(5000,10),selfTestScaleV1(3,0)]).toEqual([1,1,2,5,10,3]);
});

test("several identical kills in a row become a boot fault record of the origin in the store and fewer do not",async()=>{
 const box=sandbox("fault",{store:true}),limits={...limitsV1({}),faultCount:3};
 mkdirSync(join(box.store,"v1","origins","w1"),{recursive:true});
 const attempt=(seconds:number)=>({source:"worktree",digest:null,outcome:`exit 137 (the event loop was blocked for ${seconds} s)`,atMs:1});
 expect(await recordBootFaultV1(box.repo,[attempt(121),attempt(122)],limits)).toBeNull();
 const record=await recordBootFaultV1(box.repo,[{source:"worktree",digest:null,outcome:"exit 0",atMs:1},attempt(121),attempt(125),attempt(130)],limits);
 expect(record).toMatchObject({count:3,reason:"exit 137 (the event loop was blocked for 130 s)"});
 const written=JSON.parse(readFileSync(join(box.store,"v1","origins",record!.originId,"boot-fault.json"),"utf8"));
 expect(written).toMatchObject({version:1,count:3,originId:record!.originId});
 expect(await recordBootFaultV1(box.repo,[attempt(1),attempt(2),{source:"worktree",digest:null,outcome:"exit 0",atMs:1}],limits)).toBeNull();
});

test("a boot fault keeps the last output lines of the failed child and a start that reached its ready state clears the record",async()=>{
 const box=sandbox("fault-tail",{store:true}),limits={...limitsV1({}),faultCount:2};
 mkdirSync(join(box.store,"v1","origins","w1"),{recursive:true});
 const lines=Array.from({length:30},(_,index)=>`line ${index}`),attempt={source:"worktree",digest:null,outcome:"exit 101",atMs:1,tail:lines};
 const record=await recordBootFaultV1(box.repo,[attempt,attempt],limits);
 expect(record!.tail).toEqual(lines.slice(-20));
 const file=join(box.store,"v1","origins",record!.originId,"boot-fault.json");
 expect(JSON.parse(readFileSync(file,"utf8")).tail).toHaveLength(20);
 expect((await recordBootFaultV1(box.repo,[{...attempt,tail:undefined},{...attempt,tail:undefined}],limits))!.tail).toEqual([]);
 await clearBootFaultV1(box.repo,limits);
 expect(existsSync(file)).toBe(false);
 await clearBootFaultV1(box.repo,limits);
});

test("the self-test scale follows the load average per core, never above 10 and never below the floor that a caller sets for a burst of load the average does not show yet",()=>{
 expect(selfTestScaleV1(0.2,8,{})).toBe(1);expect(selfTestScaleV1(40,8,{})).toBe(5);expect(selfTestScaleV1(400,8,{})).toBe(10);
 expect(selfTestScaleV1(0.2,8,{SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"10"})).toBe(10);expect(selfTestScaleV1(40,8,{SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"2"})).toBe(5);
 expect(selfTestScaleV1(0.2,8,{SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"nonsense"})).toBe(1);
});

test("the watchdog ends a boot program that makes no progress, names its step, and never touches one that is slow but advances or alive",async()=>{
 const entry=temp("watchdog"),block=(milliseconds:number,advance:boolean)=>{const end=Date.now()+milliseconds;let last=Date.now();while(Date.now()<end){if(advance&&Date.now()-last>40){bootProgressV1();last=Date.now();}}};
 writeFileSync(join(entry,"state.json"),JSON.stringify({bootVersion:34,step:"adopt-native",stepSinceMs:Date.now()-5000}));
 const slow=startWatchdogV1({entry,stallMs:300,pollMs:20,kill:false});
 await new Promise(done=>setTimeout(done,100));
 block(900,true);await new Promise(done=>setTimeout(done,200));
 expect(existsSync(join(entry,"stall.json"))).toBe(false);
 await new Promise(done=>setTimeout(done,900));
 expect(existsSync(join(entry,"stall.json"))).toBe(false);
 block(900,false);
 for(let index=0;index<50&&!existsSync(join(entry,"stall.json"));index++)await new Promise(done=>setTimeout(done,50));
 slow.stop();
 const record=JSON.parse(readFileSync(join(entry,"stall.json"),"utf8"));
 expect(record).toMatchObject({version:1,pid:process.pid,step:"adopt-native",bootVersion:34});expect(record.stalledMs).toBeGreaterThanOrEqual(300);
 expect(record.reason.en).toContain("adopt-native");expect(record.reason.de).toContain("adopt-native");
});

test("the leftovers of the replica tmp folder are cleared before a start, only that folder and only while no daemon of the worktree is alive",()=>{
 const worktree=temp("tmp-clear"),tmp=join(worktree,".cache","f","tmp"),other=join(worktree,".cache","f","keep.txt");
 mkdirSync(join(tmp,"half-copied"),{recursive:true});writeFileSync(join(tmp,"half-copied","big.part"),"x".repeat(50_000));writeFileSync(join(tmp,"loose"),"y");writeFileSync(other,"keep");
 writeFileSync(join(worktree,".cache","f","daemon.lock"),JSON.stringify({pid:4242}));
 expect(clearReplicaTmpV1(worktree,record=>record.pid===4242)).toBeNull();expect(existsSync(join(tmp,"loose"))).toBe(true);
 expect(clearReplicaTmpV1(worktree,()=>false)).toBe(2);
 expect(readdirSync(tmp)).toEqual([]);expect(existsSync(tmp)).toBe(true);expect(readFileSync(other,"utf8")).toBe("keep");
 expect(clearReplicaTmpV1(worktree,()=>false)).toBe(0);expect(clearReplicaTmpV1(temp("tmp-none"),()=>false)).toBe(0);
 const held=temp("lock-kinds"),lockFile=join(held,".cache","f","daemon.lock");mkdirSync(join(held,".cache","f","tmp"),{recursive:true});writeFileSync(join(held,".cache","f","tmp","loose"),"x");
 expect(lockHolderV1(held)).toEqual({state:"absent",pid:null});
 writeFileSync(lockFile,JSON.stringify({pid:4242,startMs:1}));expect(lockHolderV1(held)).toMatchObject({state:"record",pid:4242,startMs:1});
 writeFileSync(lockFile,"{}");expect(lockHolderV1(held)).toEqual({state:"invalid",pid:null});
 rmSync(lockFile);expect(Bun.spawnSync(["mkfifo",lockFile]).exitCode).toBe(0);
 expect(lockHolderV1(held)).toEqual({state:"not-regular",pid:null,kind:"fifo"});expect(clearReplicaTmpV1(held,()=>false),"a lock that is no regular file keeps the folder").toBeNull();
 expect(existsSync(join(held,".cache","f","tmp","loose"))).toBe(true);
});
/** 🐕️ Pins the watchdog decision with an injected clock: the worker thread runs the same function, so no wait on real time is needed to know when it stalls and when progress restarts the silence. */
test("the watchdog verdict follows the clock vectors: progress restarts the silence, the limit is reached exactly, and the stalled time keeps growing",()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔣️.json"),"utf8")).watchdogVerdict as {name:string;stallMs:number;start:{counter:number;since:number};polls:{now:number;counter:number}[];stalledMs:(number|null)[]}[];
 expect(rows.length).toBeGreaterThan(0);
 for(const row of rows){
  let {counter:last,since}=row.start;const seen:(number|null)[]=[];
  for(const poll of row.polls){const verdict=watchdogVerdictV1({counter:poll.counter,last,since,now:poll.now,stallMs:row.stallMs});last=verdict.last;since=verdict.since;seen.push(verdict.stalledMs);}
  expect(seen,row.name).toEqual(row.stalledMs);
 }
});

/** ♻️ Pins the graceful-reload decision without a shim: the receipt of the worker is honoured only for the exact worker pid, a finished (not waiting) state, the token of this start and exactly the three receipt keys; the SQL oracle of the process test answers the same rows. */
test("the graceful reload decision equals the oracle on the receipt vectors and refuses every foreign or extended receipt",()=>{
 const oracle=new Database(":memory:");
 try{
  for(const row of fixture.reloads){
   const expected=oracle.query("select ?1='matching' and ?2='matching' as reload").get(row.pid,row.token) as {reload:number};
   const receipt={pid:row.pid==="matching"?4242:4243,waiting:false,...row.token==="absent"?{}:{reloadToken:row.token==="matching"?"t".repeat(32):"0".repeat(32)}};
   expect(gracefulReloadV1(receipt,4242,"t".repeat(32)),row.name).toBe(expected.reload===1);
  }
  const good={pid:7,waiting:false,reloadToken:"x"};
  expect(gracefulReloadV1(good,7,"x")).toBe(true);
  expect(gracefulReloadV1({...good,waiting:true},7,"x")).toBe(false);
  expect(gracefulReloadV1({...good,extra:1},7,"x")).toBe(false);
  expect(gracefulReloadV1(null,7,"x")).toBe(false);
 }finally{oracle.close();}
});

test("the held command of the boot program answers by identity: a lock whose pid another process took over is no live daemon, so the shim stops waiting for it",async()=>{
 const worktree=temp("held-identity"),lockFile=join(worktree,".cache","f","daemon.lock"),program=join(import.meta.dir,"..","🟨️.mjs");
 mkdirSync(dirname(lockFile),{recursive:true});
 const own=await import("../../🧷️sidecars/🕸️mesh/🫀️holder/🟨️.mjs"),seen=own.holderReadV1(process.pid) as {startMs:number};
 const held=()=>{const run=spawnSync(process.execPath,[program,"held","--worktree",worktree],{encoding:"utf8"});return {code:run.status,answer:JSON.parse(run.stdout)};};
 expect(held()).toMatchObject({code:1,answer:{held:false,state:"absent"}});
 writeFileSync(lockFile,JSON.stringify({version:1,pid:process.pid,startMs:seen.startMs,hb:true}));
 expect(held()).toMatchObject({code:0,answer:{held:true,pid:process.pid}});
 writeFileSync(lockFile,JSON.stringify({version:1,pid:process.pid,startMs:seen.startMs-3_600_000,hb:true}));
 expect(held(),"the pid exists but it is another process now").toMatchObject({code:1,answer:{held:false,state:"record"}});
});
