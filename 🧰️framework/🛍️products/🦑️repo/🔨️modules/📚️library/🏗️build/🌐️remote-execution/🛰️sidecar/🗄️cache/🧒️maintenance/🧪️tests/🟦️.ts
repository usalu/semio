import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CACHE_MAINTENANCE_POLICY_V1,cacheMaintenanceStalledV1,cacheMaintenanceVerdictV1,runCacheMaintenanceChildV1,runCacheMaintenanceV1,type CacheMaintenanceSpecV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

/** 🧒️ Contract: a maintenance pass runs in a child process, so the event loop of the host never blocks while it walks; its verdict and its stall equal the independent Python model; cancellation and silence end the child.
 * @see ../🟦️.ts */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const MAIN=join(import.meta.dir,"..","🟦️.ts"),SPEC:CacheMaintenanceSpecV1={job:"remeasure-usage",root:"/x",nowMs:1};
const entry=(body:string)=>{const dir=mkdtempSync(join(tmpdir(),"cache-maintenance-"));scratch.push(dir);const file=join(dir,"entry.ts");writeFileSync(file,`import{runCacheMaintenanceChildV1}from${JSON.stringify(MAIN)};
const spec=JSON.parse(process.argv[2]!),controller=new AbortController();process.on("SIGTERM",()=>controller.abort());
${body}
process.exit(await runCacheMaintenanceChildV1(spec,jobs,line=>{process.stdout.write(JSON.stringify(line)+"\\n");},controller.signal,50));`);return file;};
const run=(file:string,signal?:AbortSignal,policy=CACHE_MAINTENANCE_POLICY_V1)=>{const reports:string[]=[];let beats=0;return runCacheMaintenanceV1(SPEC,{entry:file,environment:{},...signal===undefined?{}:{signal},policy,report:line=>reports.push(line),beat:()=>{beats++;}}).then(result=>({result,reports,get beats(){return beats;}}));};

test("the verdict and the stall equal the vectors and the independent Python model",()=>{
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]).stdout.toString()) as {verdicts:string[];stalls:boolean[]};
 const verdicts=vectors.verdicts.map(row=>cacheMaintenanceVerdictV1(row as never)),stalls=vectors.stalls.map(row=>cacheMaintenanceStalledV1(row.nowMs,row.lastBeatMs,row.stallMilliseconds));
 expect<readonly string[]>(verdicts).toEqual(oracle.verdicts);expect(stalls).toEqual(oracle.stalls);
 expect<readonly string[]>(verdicts).toEqual(vectors.verdicts.map(row=>row.expected));expect(stalls).toEqual(vectors.stalls.map(row=>row.expected));
});

test("the job runs in a child: its result and reports arrive while the host loop keeps turning during a blocking walk",async()=>{
 const file=entry('const jobs={"remeasure-usage":async(_:any,__:any,report:any)=>{report("walking");const until=Date.now()+1200;while(Date.now()<until){}return 41;}};');
 let worst=0,last=performance.now();const timer=setInterval(()=>{const at=performance.now();worst=Math.max(worst,at-last);last=at;},20);
 const outcome=await run(file);clearInterval(timer);
 expect(outcome.result).toBe(41);expect(outcome.reports).toEqual(["walking"]);expect(worst).toBeLessThan(400);
});

test("a failure and a child without an answer reject with both languages",async()=>{
 await expect(run(entry('const jobs={"remeasure-usage":async()=>{throw new Error("disk exploded");}};'))).rejects.toThrow("disk exploded");
 await expect(run(entry('const jobs={};'))).rejects.toThrow("Aufgabe");
 await expect(run(entry('const jobs={};process.exit(3);'))).rejects.toThrow("without an answer");
});

test("the signal ends a child that is walking and the run answers the cancellation",async()=>{
 const file=entry('const jobs={"remeasure-usage":async(_:any,signal:any)=>{await new Promise((_,reject)=>signal.addEventListener("abort",()=>reject(new Error("aborted"))));return 0;}};'),controller=new AbortController();
 const pending=run(file,controller.signal).catch(error=>error);setTimeout(()=>controller.abort(),600);
 expect(((await pending) as Error).message).toContain("cancelled");
 expect(((await run(file,AbortSignal.abort()).catch(error=>error)) as Error).message).toContain("abgebrochen");
});

test("a child that never beats is killed at the stall bound",async()=>{
 const silent=entry('process.on("SIGTERM",()=>{});await new Promise(()=>{});');
 const error=await run(silent,undefined,{...CACHE_MAINTENANCE_POLICY_V1,beatMilliseconds:50,stallMilliseconds:600}).catch(failure=>failure) as Error;
 expect(error.message).toContain("gave no sign of life");
});

test("an unknown job is a typed failure of the child",async()=>{
 const lines:unknown[]=[];
 expect(await runCacheMaintenanceChildV1({job:"nope"} as never,{},line=>lines.push(line),new AbortController().signal)).toBe(1);
 expect(JSON.stringify(lines)).toContain("unknown job nope");
});

test("the real entry measures a store root in its child and answers whether it measured",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cache-maintenance-root-"));scratch.push(root);
 const answer=await runCacheMaintenanceV1({job:"remeasure-usage",root,nowMs:Date.now()},{entry:join(import.meta.dir,"..","🧿️entry","🟦️.ts"),environment:{}});
 expect(typeof answer).toBe("boolean");
});

test("the real entry relieves a volume in its child: a target the partition already meets runs no collector and answers true",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cache-maintenance-relief-"));scratch.push(root);
 const lines:string[]=[];
 const answer=await runCacheMaintenanceV1({job:"relieve-volume",root,workspace:root,nowMs:Date.now(),targetFreeBytes:1,home:root,tmp:root,uid:process.getuid?.()??0},{entry:join(import.meta.dir,"..","🧿️entry","🟦️.ts"),environment:{},report:line=>lines.push(line)});
 expect(answer).toBe(true);expect(lines.join("\n")).not.toContain("Starting collector");
});

test("the real entry collects the host store in its child down to the low watermark and answers the collection with the hint",async()=>{
 const {CAS_POLICY_V1}=await import("../../../../../🗄️cas/🧬️schema/🟦️.ts"),{casCollectHostV1}=await import("../../../../../🗄️cas/🚦️guard/🟦️.ts"),{createCasStoreV1}=await import("../../../../../🗄️cas/🗃️store/🟦️.ts"),{casUsageV1}=await import("../../../../../🗄️cas/🗃️store/📏️usage/🟦️.ts");
 const root=mkdtempSync(join(tmpdir(),"cache-maintenance-collect-"));scratch.push(root);
 const MIB=1024*1024,policy={...CAS_POLICY_V1,capBytes:40*MIB,minimumCapBytes:MIB,minAgeMs:0,areas:[]},store=createCasStoreV1({root});
 for(let index=0;index<48;index++){await store.put(Buffer.alloc(MIB,index+1));await new Promise(done=>setTimeout(done,2));}
 const request={root,home:root,policy,partition:undefined,automatic:false};
 const answer=await runCacheMaintenanceV1({job:"collect-store",nowMs:Date.now(),...request},{entry:join(import.meta.dir,"..","🧿️entry","🟦️.ts"),environment:{}}) as {collection:{status:string;freedBytes:number;partial:boolean}};
 expect(answer.collection.status).toBe("collected");expect(answer.collection.partial).toBe(false);
 const left=(await casUsageV1(root)).bytes;expect(left).toBeLessThanOrEqual(policy.capBytes*policy.lowWatermark+MIB);expect(answer.collection.freedBytes).toBeGreaterThanOrEqual(48*MIB-left-MIB);
 expect(typeof casCollectHostV1).toBe("function");
});
