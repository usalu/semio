import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {endReadyChildV1,readReadyBeatV1,readyBeatFileV1,readyHangNoticeV1,readyHangVerdictV1,readyRestartDecisionV1,startReadyBeatV1} from "../🟦️.ts";
import {readySilenceChildWatchV1,readySilencePolicyV1} from "../../💔️silence/🟦️.ts";
import unavailableStatusCases from "./📋️unavailable-status.json" with {type:"json"};
import wedgedPublishCases from "./📋️wedged-publish.json" with {type:"json"};
import {createReadyWatchStatusV1} from "../📖️watch-status/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

/** 💓️ Contract: a silent `ready.json` ends the supervisor only when its heartbeat thread or its event loop stood still for `hangMilliseconds`; a supervisor that is busy (record silent, thread and loop alive) is left alone until its record stayed silent for `wedgedPublishMilliseconds` while the store answered (its writes are wedged); a child is asked to hand its work back (SIGTERM) before it is killed. */
const P=readySilencePolicyV1,now=10_000_000,silent={ready:false,state:"running",updatedMs:now-10*P.statusHeartbeatMilliseconds},old=now-24*3_600_000;
const beat=(over:Record<string,unknown>={})=>({version:1,pid:42,atMs:now-5000,loopAgeMs:1000,...over});

test("the kill pattern: a silent record with a living heartbeat is busy and is never ended, however often the launcher looks",()=>{
 const watch=readySilenceChildWatchV1();
 for(let look=0;look<200;look++){
  const at=now+look*P.silenceRestartCooldownMilliseconds,decision=readyRestartDecisionV1({watch,status:{...silent,updatedMs:at-10*P.statusHeartbeatMilliseconds},beat:beat({atMs:at-4000,loopAgeMs:500}),pid:42,nowMs:at,childStartedMs:old});
  expect(decision.action).toBe("busy");expect(decision.notice).toContain("busy");expect(decision.notice).toContain("beschäftigt");
 }
 expect(watch.observe(silent,now,old),"the cooldown was never spent on a busy child").toBe("restart");
});

test("a silent record with a stopped thread, a blocked loop or no proof at all is ended, with the cause in both languages",()=>{
 const stopped=readyRestartDecisionV1({watch:readySilenceChildWatchV1(),status:silent,beat:beat({atMs:now-P.hangMilliseconds}),pid:42,nowMs:now,childStartedMs:old});
 expect(stopped.action).toBe("restart");expect(stopped.notice).toContain("heartbeat thread");expect(stopped.notice).toContain("Herzschlag-Thread");
 const blocked=readyRestartDecisionV1({watch:readySilenceChildWatchV1(),status:silent,beat:beat({loopAgeMs:P.hangMilliseconds}),pid:42,nowMs:now,childStartedMs:old});
 expect(blocked.action).toBe("restart");expect(blocked.notice).toContain("event loop");expect(blocked.notice).toContain("Ereignisschleife");
 for(const other of [undefined,beat({pid:7}),{version:2}]){
  const none=readyRestartDecisionV1({watch:readySilenceChildWatchV1(),status:silent,beat:other,pid:42,nowMs:now,childStartedMs:old});
  expect(none.action).toBe("restart");expect(none.notice).toContain("missed beats");
 }
});

test("a fresh, ready, absent or young supervisor is never judged",()=>{
 const watch=readySilenceChildWatchV1();
 for(const status of [{ready:false,state:"running",updatedMs:now-1000},{ready:true,state:"ready",updatedMs:now-86_400_000},null])expect(readyRestartDecisionV1({watch,status,beat:undefined,pid:42,nowMs:now,childStartedMs:old}).action).toBe("wait");
 expect(readyRestartDecisionV1({watch,status:silent,beat:undefined,pid:42,nowMs:now,childStartedMs:now-1000}).action).toBe("wait");
});

test("the verdict equals the independent Python oracle on seeded cases",()=>{
 let seed=20261128;const next=():number=>{seed=(seed*1103515245+12345)%2147483648;return seed/2147483648;},pick=<T>(rows:readonly T[]):T=>rows[Math.floor(next()*rows.length)]!;
 const cases=[] as {beat:unknown;pid:number|null;nowMs:number}[],H=P.hangMilliseconds;
 for(let index=0;index<500;index++){
  const at=1_800_000_000_000+index*1000,kind=pick(["ok","thread","loop","foreign","broken","none"]);
  const row=kind==="none"?null:kind==="broken"?{version:1,pid:1,atMs:"x",loopAgeMs:1}:{version:1,pid:kind==="foreign"?9:1,atMs:at-pick([0,1000,H-1,H,H+1]),loopAgeMs:pick([0,1000,H-1,H,H+1])};
  cases.push({beat:row,pid:pick([1,1,1,null]),nowMs:at});
 }
 const run=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py")],{input:cases.map(row=>JSON.stringify(row)).join("\n"),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=run.stdout.split("\n").filter(Boolean).map(line=>JSON.parse(line) as {verdict:string;part:string|null});
 expect(expected.length).toBe(cases.length);
 cases.forEach((row,index)=>{const got=readyHangVerdictV1({beat:row.beat,pid:row.pid??undefined,nowMs:row.nowMs});expect({verdict:got.verdict,part:got.part},JSON.stringify(row)).toEqual(expected[index]! as never);});
 expect(new Set(expected.map(row=>row.verdict)).size).toBe(3);
});

const BLOCKED=`const {startReadyBeatV1}=await import(process.argv[1]);startReadyBeatV1({file:process.argv[2],thread:50,tick:25});
await Bun.sleep(400);process.stdout.write("blocking\\n");Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,Number(process.argv[3]));process.stdout.write("free\\n");await Bun.sleep(300);process.exit(0);`;

test("a real supervisor whose event loop is blocked keeps its thread beating, the beat names the loop as the one that stood still, and the loop is judged alive again once it runs",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"ready-beat-")),file=readyBeatFileV1(directory);
 try{
  const child=spawn(process.execPath,["-e",BLOCKED,join(import.meta.dir,"..","🟦️.ts"),file,"2500"],{stdio:["ignore","pipe","inherit"]});
  const lines:string[]=[];child.stdout!.on("data",chunk=>lines.push(...String(chunk).split("\n").filter(Boolean)));
  for(let wait=0;!lines.includes("blocking")&&wait<200;wait++)await Bun.sleep(25);
  expect(lines).toContain("blocking");
  const small={hangMilliseconds:1000};
  await Bun.sleep(1300);
  const during=readReadyBeatV1(file)!;
  expect(during.pid).toBe(child.pid!);
  expect(Date.now()-during.atMs,"the thread keeps writing while the loop is blocked").toBeLessThan(400);
  const verdict=readyHangVerdictV1({beat:during,pid:child.pid!,nowMs:Date.now(),policy:small});
  expect(verdict).toMatchObject({verdict:"hung",part:"loop"});
  expect(readyHangVerdictV1({beat:during,pid:child.pid!,nowMs:Date.now(),policy:{hangMilliseconds:60_000}}).verdict).toBe("busy");
  for(let wait=0;!lines.includes("free")&&wait<200;wait++)await Bun.sleep(25);
  await Bun.sleep(150);
  expect(readyHangVerdictV1({beat:readReadyBeatV1(file),pid:child.pid!,nowMs:Date.now(),policy:small}).verdict).toBe("busy");
  await new Promise<void>(done=>child.once("exit",()=>done()));
 }finally{rmSync(directory,{recursive:true,force:true});}
},20000);

test("the heartbeat thread of this process writes and stops; a beat of another pid proves nothing",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"ready-beat-")),file=readyBeatFileV1(directory),running=startReadyBeatV1({file,thread:40,tick:20});
 try{
  for(let wait=0;readReadyBeatV1(file)===undefined&&wait<200;wait++)await Bun.sleep(25);
  const first=readReadyBeatV1(file)!;
  expect(first.pid).toBe(process.pid);
  await Bun.sleep(150);
  expect(readReadyBeatV1(file)!.atMs).toBeGreaterThan(first.atMs);
  expect(readyHangVerdictV1({beat:first,pid:process.pid+1,nowMs:Date.now()}).verdict).toBe("unproven");
  const broken=join(directory,"broken.json");writeFileSync(broken,"{broken");expect(readReadyBeatV1(broken)).toBeUndefined();
 }finally{running.stop();rmSync(directory,{recursive:true,force:true});}
});

const HANDS=`process.on("SIGTERM",()=>{process.stdout.write("handed\\n");process.exit(0);});process.stdout.write("up\\n");setInterval(()=>{},1000);`,DEAF=`process.on("SIGTERM",()=>{});process.stdout.write("up\\n");setInterval(()=>{},1000);`;
const launch=async(code:string)=>{const child=spawn(process.execPath,["-e",code],{stdio:["ignore","pipe","inherit"]}),lines:string[]=[],exited=new Promise<void>(done=>child.once("exit",()=>done()));child.stdout!.on("data",chunk=>lines.push(...String(chunk).split("\n").filter(Boolean)));for(let wait=0;!lines.includes("up")&&wait<200;wait++)await Bun.sleep(25);return{child,lines,exited};};

test("a child is asked to hand its work back first and is killed only when it does not leave within the grace",async()=>{
 const kind=await launch(HANDS);
 expect(await endReadyChildV1({kill:signal=>{kind.child.kill(signal);},exited:kind.exited},5000)).toBe("handed-back");
 expect(kind.lines).toContain("handed");
 const deaf=await launch(DEAF);
 expect(await endReadyChildV1({kill:signal=>{deaf.child.kill(signal);},exited:deaf.exited},300)).toBe("killed");
 await deaf.exited;expect(deaf.child.signalCode).toBe("SIGKILL");
},20000);

test("the notices say the numbers in both languages",()=>{
 const text=readyHangNoticeV1({verdict:"hung",part:"thread",standMs:301_000,loopAgeMs:301_000},{missedBeats:3,ageMs:95_000});
 expect(text).toContain("95 s");expect(text).toContain("301 s");expect(text).toContain(" / ");expect(text).toContain("SIGTERM");
 expect(readyHangNoticeV1({verdict:"busy",part:null,standMs:0,loopAgeMs:2000},{missedBeats:3,ageMs:95_000})).toContain("2 s");
 expect(readFileSync(join(import.meta.dir,"..","..","🧬️schema","🔣️.json"),"utf8")).toContain("ready-beat.json");
});

test("a busy child whose record stays silent for wedgedPublishMilliseconds while the store answers is restarted as wedged, matching the Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),"--decide"],{input:wedgedPublishCases.map(row=>JSON.stringify(row)).join("\n"),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=run.stdout.split("\n").filter(Boolean).map(line=>JSON.parse(line) as {action:string;notice:string|null});
 expect(oracle.length).toBe(wedgedPublishCases.length);
 const words={busy:["busy","beschäftigt"],wedged:["wedged","hängen"],hung:["stood still","stand"]} as const;
 wedgedPublishCases.forEach((row,index)=>{
  const status={ready:row.ready,state:row.ready?"ready":"running",updatedMs:now-row.silentMs},result=readyRestartDecisionV1({watch:readySilenceChildWatchV1(),status,beat:beat({atMs:now-row.heartbeat,loopAgeMs:row.loop}),pid:42,nowMs:now,childStartedMs:now-row.age,pressure:(row as {pressure?:boolean}).pressure===true});
  expect(oracle[index],JSON.stringify(row)).toEqual({action:row.action,notice:row.notice});
  expect(result.action,JSON.stringify(row)).toBe(row.action as never);
  if(row.notice!==null)for(const word of words[row.notice as keyof typeof words])expect(result.notice,JSON.stringify(row)).toContain(word);
 });
});

test("an unavailable shared status leaves the watchdog with only exact local child evidence",()=>{
 for(const row of unavailableStatusCases){
  const local=row.heartbeat===null?undefined:beat({pid:row.pid,atMs:now-row.heartbeat,loopAgeMs:row.loop});
  const watch=readySilenceChildWatchV1(),input={watch,status:undefined,beat:local,pid:42,nowMs:now,childStartedMs:now-row.age};
  const result=readyRestartDecisionV1(input);
  expect(result.action,JSON.stringify(row)).toBe(row.action as never);
  if(row.action==="restart"){
   expect(result.notice).toContain("SIGTERM");
   expect(readyRestartDecisionV1(input).action).toBe("wait");
  }
 }
});

test("an unresolved shared-store read expires without blocking the watchdog or opening another handle",async()=>{
 let time=now,calls=0;
 const read=createReadyWatchStatusV1("ready.json",{now:()=>time,read:async()=>{
  calls++;
  if(calls===1)return{state:"running",stage:"dependencies"};
  return new Promise(()=>undefined);
 }});
 expect(read(true)).toBeUndefined();
 await Bun.sleep(0);
 expect(read(true)).toEqual({state:"running",stage:"dependencies"});
 await Bun.sleep(0);
 expect(calls).toBe(2);
 expect(read(false)).toBeUndefined();
 time+=P.storeWriteDeadlineMilliseconds;
 for(let look=0;look<5;look++){expect(read(true)).toBeUndefined();await Bun.sleep(0);}
 expect(calls).toBe(2);
});

test("shared status reading accepts physical bounded JSON and gives up cleanly on malformed or oversized files",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-watch-status-")),path=join(root,"ready.json");
 try{
  const until=async(read:()=>unknown,wanted:unknown)=>{
   for(let look=0;look<200;look++){
    if(JSON.stringify(read())===JSON.stringify(wanted))return true;
    await Bun.sleep(5);
   }
   return false;
  };
  writeFileSync(path,'{"state":"running","stage":"tools"}');
  const read=createReadyWatchStatusV1(path);
  expect(await until(()=>read(true),{state:"running",stage:"tools"})).toBe(true);
  for(const body of ["{not JSON",JSON.stringify({state:"ready",stage:"x".repeat(300_000)})]){
   writeFileSync(path,body);
   expect(await until(()=>read(true),undefined)).toBe(true);
   writeFileSync(path,'{"state":"running","stage":"tools"}');
   expect(await until(()=>read(true),{state:"running",stage:"tools"})).toBe(true);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
