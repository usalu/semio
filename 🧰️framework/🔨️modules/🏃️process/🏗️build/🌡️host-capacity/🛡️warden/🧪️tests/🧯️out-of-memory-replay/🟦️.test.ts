/** 🧯️ Law test of the out-of-memory incident of 2026-11-29: the recorded host numbers of 15:14 to 15:24 (the kernel critical, 1,678 to 2,700 MB available, the macOS panel for too little application memory from 15:21) are replayed tick by tick against the decision law with a simulated kernel and simulated memory. The independent oracle (`./🐍️.py`, which replays with the independent decision of `../🐍️.py`) and the TypeScript law must produce the same trajectory, and with the repaired law the available memory recovers within the first ticks, no victim is a process whose end frees under the declared minimum, nothing is suspended at danger and no subject is suspended again and again.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {decideHostWardenV1,HOST_WARDEN_POLICY_V1,HOST_WARDEN_TABLES_V1,type HostWardenHostV1,type HostWardenPreviousV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type TraceRowV1=Readonly<{second:number;availableMegabytes:number;pressure:string;level:string;actions:readonly (readonly [string,number,string,number])[]}>;
type ReplayV1=Readonly<{trace:readonly TraceRowV1[];freedMegabytes:number;finalAvailableMegabytes:number;remaining:readonly number[]}>;

const policy=HOST_WARDEN_POLICY_V1,kinds=new Map(HOST_WARDEN_TABLES_V1.kinds.map(kind=>[kind.name,kind] as const));

type LiveV1=Omit<HostWardenSubjectV1,"suspended"|"suspendedSeconds">&{suspended:boolean;suspendedSeconds:number};
const subjectOf=(row:(typeof fixture.subjects)[number]):LiveV1=>{
 const kind=kinds.get(row.kind),base={id:`p${row.pid}`,pid:row.pid,kind:row.kind,elapsedSeconds:row.kind==="slice-worker"?2400:300,megabytes:row.megabytes,suspended:row.suspendedAtStart,suspendedSeconds:row.suspendedAtStart?400:0};
 if(kind===undefined)return{...base,rank:70,canSuspend:true,canCancel:true,keepsProgress:true,lastResort:true,grantMegabytes:2000};
 return{...base,rank:kind.rank,canSuspend:kind.actions.includes("suspend"),canCancel:kind.actions.includes("cancel"),...kind.capMegabytes===undefined?{}:{capMegabytes:kind.capMegabytes},...kind.capBasisPoints===undefined?{}:{capBasisPoints:kind.capBasisPoints},...kind.capCritical===true?{capCritical:true}:{}};
};

const replay=(variant:{exclude:readonly number[]}):ReplayV1=>{
 const total=fixture.totalMegabytes,clear=fixture.model.criticalBelowAvailableMegabytes;
 let subjects=fixture.subjects.filter(row=>!variant.exclude.includes(row.pid)).map(subjectOf);
 let previous:HostWardenPreviousV1={level:"calm",calmTicks:0},freed=0,before:number|undefined;
 const flaps=new Map<string,number[]>(),resumed=new Map<string,number>(),trace:TraceRowV1[]=[];
 for(const tick of fixture.ticks){
  const seconds=tick.second,step=before===undefined?1:Math.max(1,seconds-before);before=seconds;
  for(const subject of subjects){if(subject.suspended)subject.suspendedSeconds+=step;if(resumed.has(subject.id))resumed.set(subject.id,resumed.get(subject.id)!+step);}
  const available=tick.availableMegabytes+freed,host:HostWardenHostV1={totalMegabytes:total,availableMegabytes:available,swapUsedMegabytes:fixture.host.swapUsedMegabytes,swapOutMegabytesPerSecond:tick.swapOutMegabytesPerSecond,compressedMegabytes:fixture.host.compressedMegabytes,pressure:available<clear?"critical":"normal",swapFreeMegabytes:fixture.host.swapFreeMegabytes,swapVolumeFreeMegabytes:fixture.host.swapVolumeFreeMegabytes,intervalMilliseconds:step*1000};
  const shown=subjects.map(subject=>{
   const recent=(flaps.get(subject.id)??[]).filter(at=>seconds-at<policy.flapWindowSeconds),since=resumed.get(subject.id);
   return{...subject,...recent.length>0?{suspensions:recent.length}:{},...since!==undefined&&since<policy.flapWindowSeconds?{resumedSeconds:since}:{}};
  });
  const decision=decideHostWardenV1(policy,host,shown,previous),taken:(readonly [string,number,string,number])[]=[];
  for(const action of decision.actions){
   const subject=subjects.find(candidate=>candidate.id===action.id)!;
   taken.push([action.action,subject.pid,action.reason,subject.megabytes]);
   if(action.action==="cancel"){freed+=subject.megabytes;subjects=subjects.filter(candidate=>candidate!==subject);}
   else if(action.action==="suspend"){subject.suspended=true;subject.suspendedSeconds=0;flaps.set(subject.id,[...flaps.get(subject.id)??[],seconds]);}
   else if(action.action==="resume"){subject.suspended=false;subject.suspendedSeconds=0;resumed.set(subject.id,0);}
  }
  const last=trace.at(-1);
  if(taken.length>0||last===undefined||last.level!==decision.level||last.pressure!==host.pressure)trace.push({second:seconds,availableMegabytes:available,pressure:host.pressure,level:decision.level,actions:taken});
  previous={level:decision.level,calmTicks:decision.calmTicks,swapMilliseconds:decision.swapMilliseconds};
 }
 return{trace,freedMegabytes:freed,finalAvailableMegabytes:fixture.ticks.at(-1)!.availableMegabytes+freed,remaining:subjects.map(subject=>subject.pid).sort((a,b)=>a-b)};
};

const oracle=(()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--replay"]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 return JSON.parse(done.stdout.toString()) as ReplayV1[];
})();

test("the replay of the recorded incident equals the independent oracle and the stored expectation, variant by variant",()=>{
 fixture.variants.forEach((variant,index)=>{
  const result=JSON.parse(JSON.stringify(replay(variant)));
  expect(result,variant.name).toEqual(oracle[index]);
  expect(oracle[index],`stored expectation of ${variant.name}`).toEqual(variant.expect as never);
 });
});

test("with the repaired law the available memory recovers at once, by ending the largest consumers, and stays recovered",()=>{
 for(const variant of fixture.variants){
  const result=replay(variant),first=result.trace[0]!;
  expect(first.second,variant.name).toBe(0);
  expect(first.pressure,`${variant.name}: the kernel is critical in the first sample`).toBe("critical");
  expect(first.level).toBe("danger");
  expect(first.actions.length,`${variant.name}: the first tick already ends consumers`).toBeGreaterThan(0);
  expect(first.actions.every(([action])=>action==="cancel"),"critical ends consumers, it never suspends").toBe(true);
  expect(result.finalAvailableMegabytes,`${variant.name}: recovered above the resume line`).toBeGreaterThanOrEqual(Math.floor(fixture.totalMegabytes*policy.resumeBasisPoints/10000));
  expect(result.finalAvailableMegabytes).toBeGreaterThanOrEqual(fixture.model.criticalBelowAvailableMegabytes);
  const recoveredAt=result.trace.find(row=>row.pressure==="normal");
  expect(recoveredAt,`${variant.name}: the simulated kernel leaves critical`).toBeDefined();
  expect(recoveredAt!.second,`${variant.name}: within the first seconds, the record shows 8 minutes of critical`).toBeLessThanOrEqual(60);
  expect(result.trace.at(-1)!.pressure).toBe("normal");
  for(const row of result.trace.filter(candidate=>candidate.actions.some(([action])=>action==="cancel"))){
   const sizes=row.actions.filter(([action])=>action==="cancel").map(entry=>entry[3]);
   expect(sizes,`${variant.name} at ${row.second} s: victims go by the memory their end frees, largest first`).toEqual([...sizes].sort((a,b)=>b-a));
  }
 }
});

test("no victim and no suspended subject frees or holds less than the declared minimum, nothing is suspended at danger and no subject is suspended more than the flap maximum",()=>{
 for(const variant of fixture.variants){
  const result=replay(variant),suspends=new Map<number,number>();
  for(const row of result.trace)for(const [action,pid,,megabytes] of row.actions){
   if(action==="cancel"||action==="suspend")expect(megabytes,`${variant.name}: pid ${pid} ${action} frees ${megabytes} MB`).toBeGreaterThanOrEqual(policy.victimMinimumMegabytes);
   if(action==="suspend"){
    expect(row.level,`${variant.name}: a suspension only at guard, never at ${row.level}`).toBe("guard");
    expect(megabytes,"a suspension only of what cannot hold a large footprint").toBeLessThanOrEqual(policy.suspendFootprintMaximumMegabytes);
    suspends.set(pid,(suspends.get(pid)??0)+1);
   }
  }
  for(const [pid,count] of suspends)expect(count,`${variant.name}: pid ${pid} suspended ${count} times`).toBeLessThanOrEqual(policy.flapMaximumSuspensions);
  const tiny=fixture.subjects.filter(row=>row.megabytes<policy.victimMinimumMegabytes&&!variant.exclude.includes(row.pid)).map(row=>row.pid);
  expect(tiny.length,"the record holds many processes of 0 to 63 MB").toBeGreaterThan(15);
  expect(result.remaining.filter(pid=>tiny.includes(pid)),`${variant.name}: no tiny subject was touched`).toEqual(tiny);
 }
});

test("the record itself: most recorded actions hit processes of 0 to 63 MB and the host never recovered, which the repaired law makes impossible",()=>{
 const recorded=fixture.recorded,tiny=recorded.filter(row=>row.megabytes<policy.victimMinimumMegabytes);
 expect(recorded.length).toBe(279);
 expect(tiny.length/recorded.length,"86 percent of the recorded actions acted on a subject that frees under 64 MB").toBeGreaterThan(0.85);
 expect(recorded.filter(row=>row.action==="suspend"&&row.kind==="slice-worker"&&row.megabytes===0).length,"one slice worker of 0 MB was suspended again and again").toBeGreaterThanOrEqual(200);
 expect(Math.max(...fixture.ticks.map(row=>row.availableMegabytes)),"the host never exceeded 3000 MB available in the window").toBeLessThan(3000);
 expect(fixture.ticks.every(row=>row.pressure!=="normal"),"the kernel never reported normal").toBe(true);
 const text=readFileSync(fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url)),"utf8");
 for(const word of["/Users","ueli","semio","/private",".app","bun ","localhost","@"])expect(text.includes(word),`privacy: the fixture holds no "${word}"`).toBe(false);
});
