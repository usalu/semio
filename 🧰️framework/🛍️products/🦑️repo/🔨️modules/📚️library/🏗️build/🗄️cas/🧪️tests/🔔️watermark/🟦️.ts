/** 🧪️ Contract: a store never waits for a reader to ask before it collects: a write that crosses the start watermark (or leaves the partition below its reserve) triggers one debounced, single-flight cycle that sweeps what nobody references and what expired first and collects fully only when that is not enough; a periodic safety tick judges the measured facts; a cycle that stalls is replaced; a lock whose holder is dead or silent is taken over. */
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {collectCasV1} from "../../🧹️collector/🟦️.ts";
import {casReserveBytesV1,type CasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {casEnforceTickV1,createCasGuardV1,resetCasGuardsV1} from "../../🚦️guard/🟦️.ts";
import {createCasWatermarkV1,decideCasWatermarkV1,type CasWatermarkFactsV1,type CasWatermarkPortsV1} from "../../🔔️watermark/🟦️.ts";

const GiB=2**30,path=fileURLToPath(new URL("./🔣️.json",import.meta.url)),directories:string[]=[];
afterAll(()=>{for(const directory of directories)rmSync(directory,{recursive:true,force:true});});
const vectors=JSON.parse(readFileSync(path,"utf8")) as {rows:[number|null,number,number,number|null,number|null][];expected:[string,string,number][]};
const run=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:readFileSync(path),encoding:"utf8"});
const factsOf=(row:typeof vectors.rows[number]):CasWatermarkFactsV1=>({...row[0]===null?{}:{storeBytes:row[0]},capBytes:row[1],highWatermark:row[2],...row[3]===null||row[4]===null?{}:{freeBytes:row[3],reserveBytes:row[4]}});

test("the independent oracle ran and the verdict of every row equals it and the frozen values",()=>{
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(vectors.expected);expect(vectors.rows.length).toBe(80);
 vectors.rows.forEach((row,index)=>{const verdict=decideCasWatermarkV1(factsOf(row));expect<unknown>([verdict.action,verdict.reason,verdict.needBytes],JSON.stringify(row)).toEqual(vectors.expected[index] as unknown[]);});
});

const policy={watermarkTickMs:60_000,watermarkDebounceMs:2000,watermarkStallMs:600_000};
const cap=Math.floor(53.5*GiB),reserve=Math.floor(9.96*GiB);
function rig(initial:{store:number|undefined;free:number}){
 const state={store:initial.store,free:initial.free,clock:1_000_000,swept:0,collected:0,measured:0,freeable:0,collectFrees:0},timers:{at:number;run:()=>void;cancelled:boolean}[]=[],every:{ms:number;run:()=>void}[]=[],calls:string[]=[];
 const facts=():CasWatermarkFactsV1=>({...state.store===undefined?{}:{storeBytes:state.store},capBytes:cap,highWatermark:0.9,freeBytes:state.free,reserveBytes:reserve});
 const ports:CasWatermarkPortsV1&{gate?:Promise<void>}={
  now:()=>state.clock,peek:facts,facts:async()=>facts(),
  sweep:async()=>{calls.push("sweep");state.swept++;const freed=Math.min(state.freeable,state.store??0);state.store=(state.store??0)-freed;state.free+=freed;state.freeable-=freed;return freed;},
  collect:async()=>{calls.push("collect");state.collected++;const freed=state.collectFrees;state.store=(state.store??0)-freed;state.free+=freed;},
  measure:async()=>{calls.push("measure");state.measured++;},
  after:(ms,run)=>{const timer={at:state.clock+ms,run,cancelled:false};timers.push(timer);return()=>{timer.cancelled=true;};},
  every:(ms,run)=>{every.push({ms,run});return()=>{every.splice(0);};}
 };
 const mark=createCasWatermarkV1({policy,ports});
 const fire=async():Promise<void>=>{const due=timers.splice(0).filter(timer=>!timer.cancelled);for(const timer of due)timer.run();await mark.settle();};
 return{state,mark,ports,timers,every,calls,fire};
}

test("the incident: 63.6 GiB held in a 53.5 GiB cap, the volume at 32 MiB free: the tick sweeps what nobody references first and does not collect fully when that is enough",async()=>{
 const {state,mark,calls}=rig({store:Math.floor(63.6*GiB),free:32*2**20});state.freeable=Math.floor(27.7*GiB);
 const outcome=await mark.tick();
 expect(calls).toEqual(["sweep"]);expect(outcome.verdict).toMatchObject({action:"sweep",reason:"volume-reserve"});
 expect(outcome.sweptBytes).toBe(Math.floor(27.7*GiB));expect(outcome.collected).toBe(false);expect(outcome.after.action).toBe("idle");expect(state.store).toBeLessThan(cap*0.9);
});

test("when the sweep is not enough the full collection follows once, and a cycle that ends above the start watermark is not repeated by writes before the next tick",async()=>{
 const {state,mark,calls,timers}=rig({store:Math.floor(63.6*GiB),free:32*2**20});state.freeable=2*GiB;state.collectFrees=2*GiB;
 const outcome=await mark.tick();
 expect(calls).toEqual(["sweep","collect"]);expect(outcome.collected).toBe(true);expect(outcome.after.action).toBe("sweep");
 mark.note(1);mark.note(1);expect(timers.length).toBe(0);
 state.clock+=policy.watermarkTickMs;mark.note(1);expect(timers.length).toBe(1);
});

test("a write below the start watermark schedules nothing; a burst of writes above it schedules one debounced cycle",async()=>{
 const low=rig({store:20*GiB,free:40*GiB});low.mark.note(2**20);expect(low.timers.length).toBe(0);
 const high=rig({store:Math.floor(50*GiB),free:40*GiB});high.state.freeable=10*GiB;
 for(let index=0;index<100;index++)high.mark.note(2**20);
 expect(high.timers.length).toBe(1);expect(high.timers[0]!.at-high.state.clock).toBe(policy.watermarkDebounceMs);expect(high.calls).toEqual([]);
 await high.fire();expect(high.calls).toEqual(["sweep"]);expect(high.state.store).toBeLessThanOrEqual(cap*0.9);
});

test("the periodic tick judges the facts whether or not anything wrote: idle stays idle, a store that grew behind its back is swept",async()=>{
 const {state,mark,every,calls}=rig({store:20*GiB,free:40*GiB});
 mark.start();mark.start();expect(every.length).toBe(1);expect(every[0]!.ms).toBe(policy.watermarkTickMs);
 every[0]!.run();await mark.settle();expect(calls).toEqual([]);
 state.store=Math.floor(52*GiB);state.freeable=6*GiB;every[0]!.run();await mark.settle();expect(calls).toEqual(["sweep"]);
 await mark.stop();expect(every.length).toBe(0);
});

test("a cycle runs once at a time and joins the next caller; an unknown store size is measured once in the background and never guessed",async()=>{
 const one=rig({store:Math.floor(60*GiB),free:40*GiB});one.state.freeable=30*GiB;
 const [first,second]=await Promise.all([one.mark.tick(),one.mark.tick()]);expect(first).toBe(second);expect(one.state.swept).toBe(1);
 const unknown=rig({store:undefined,free:40*GiB});
 const [a,b]=await Promise.all([unknown.mark.tick(),unknown.mark.tick()]);await unknown.mark.settle();
 expect(a.verdict.reason).toBe("unknown-store");expect(b).toBe(a);expect(unknown.state.measured).toBe(1);expect(unknown.state.swept).toBe(0);
});

test("a cycle that makes no progress is cancelled after the stall bound and replaced, so a hung walk never blocks the next cycle",async()=>{
 const {state,ports}=rig({store:Math.floor(60*GiB),free:40*GiB});state.freeable=30*GiB;
 let hung=true,signalSeen:AbortSignal|undefined;const mark=createCasWatermarkV1({policy,ports:{...ports,sweep:(signal,need)=>{if(hung){hung=false;signalSeen=signal;return new Promise<number>(()=>{});}return ports.sweep(signal,need);}}});
 const first=mark.tick();await new Promise(done=>setTimeout(done,20));state.clock+=policy.watermarkStallMs-1;expect(await Promise.race([first.then(()=>"done"),Promise.resolve("pending")])).toBe("pending");
 state.clock+=2;const second=await mark.tick();
 expect(signalSeen?.aborted).toBe(true);expect(second.abandoned).toBe(false);expect(second.sweptBytes).toBe(30*GiB);
 expect((await first).abandoned).toBe(true);
});

test("a failing port never throws out of the trigger",async()=>{
 const {ports}=rig({store:Math.floor(60*GiB),free:40*GiB});
 const mark=createCasWatermarkV1({policy,ports:{...ports,sweep:async()=>{throw Error("boom");}}});
 expect(await mark.tick()).toMatchObject({failed:true,abandoned:false});
});

const scratch=(name:string):string=>{const directory=mkdtempSync(join(tmpdir(),`cas-watermark-${name}-`));directories.push(directory);return directory;};
const object=(root:string,digit:string,bytes:number,ageMs:number):string=>{
 const hash=digit.repeat(64),directory=join(root,"v1","o",hash.slice(0,2)),file=join(directory,hash.slice(2));mkdirSync(directory,{recursive:true});writeFileSync(file,"x");truncateSync(file,bytes);
 const at=(Date.now()-ageMs)/1000;utimesSync(file,at,at);return file;
};

test("end to end through the guard: a store root whose volume is below its reserve loses its old unreferenced objects at the tick and keeps the young one, with the measured partition and no walk of the store waited for",async()=>{
 resetCasGuardsV1();
 const root=scratch("tick");mkdirSync(join(root,"v1"),{recursive:true});
 const old=[object(root,"a",5*GiB,3_600_000),object(root,"b",5*GiB,3_600_000),object(root,"c",5*GiB,3_600_000)],young=object(root,"d",5*GiB,1000);
 const total=83*GiB,reserveBytes=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:total,role:"cache-host"});const free=():number=>2**25+old.filter(file=>!existsSync(file)).length*5*GiB;
 const partition=():CasPartitionV1=>({partition:"/volume",totalBytes:total,freeBytes:free(),role:"cache-host"});
 await casEnforceTickV1({root,partition,usage:async()=>20*GiB});
 expect(old.some(file=>existsSync(file))).toBe(false);expect(existsSync(young)).toBe(true);expect(reserveBytes).toBeGreaterThan(2**25);
});

test("end to end through the guard: a write that crosses the start watermark triggers the sweep without any tick, debounced",async()=>{
 resetCasGuardsV1();
 const root=scratch("note");mkdirSync(join(root,"v1"),{recursive:true});
 const old=object(root,"e",5*GiB,3_600_000);const total=83*GiB;
 const guard=createCasGuardV1({root,policy:{...CAS_POLICY_V1,watermarkDebounceMs:5},partition:()=>({partition:"/volume",totalBytes:total,freeBytes:2**25,role:"cache-host"}),usage:async()=>20*GiB});
 guard.account(4096);guard.account(4096);
 for(let wait=0;wait<200&&existsSync(old);wait++)await new Promise(done=>setTimeout(done,25));
 await guard.watermark.settle();expect(existsSync(old)).toBe(false);
});

test("a lock whose holder is dead, and a lock of a live holder that made no progress for the stale bound, are taken over; a fresh live holder keeps it",async()=>{
 const root=scratch("lock"),lock=join(root,"v1","gc.lock");mkdirSync(join(root,"v1"),{recursive:true});
 const clock={value:Date.now()},held=(identity:object,atMs:number)=>writeFileSync(lock,JSON.stringify({...identity,atMs}));
 held({pid:2_147_483_000,startMs:1},clock.value);
 expect((await collectCasV1({root,policy:CAS_POLICY_V1,now:()=>clock.value})).status).not.toBe("locked");
 held(ownProcessIdentityV1(),clock.value);
 expect((await collectCasV1({root,policy:CAS_POLICY_V1,now:()=>clock.value})).status).toBe("locked");
 clock.value+=CAS_POLICY_V1.lockStaleMs+1;
 expect((await collectCasV1({root,policy:CAS_POLICY_V1,now:()=>clock.value})).status).not.toBe("locked");
});
