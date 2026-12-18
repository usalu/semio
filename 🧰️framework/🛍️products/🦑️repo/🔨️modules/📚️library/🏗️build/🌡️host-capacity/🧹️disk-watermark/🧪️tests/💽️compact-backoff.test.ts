import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./💽️compact-backoff.json";
import drift from "./💽️compact-drift.json";
import failures from "./💽️failed-compact.json";
import failureSchema from "./💽️failed-compact.schema.json";
import Ajv from "ajv";
import schema from "./💽️compact-backoff.schema.json";
import {createDiskWatermarkV1,diskCompactFutileUntilV1,diskCompactSameEvidenceV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../🟦️.ts";

test("failed compaction yields to leased host reclaim",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}};
 expect(new Ajv().validate(failureSchema,failures)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([["host" if x["exitCode"] and i%2 else "compact" for i in range(len(x["ticks"]))] for x in r]))`],{input:JSON.stringify(failures),encoding:"utf8"});
 expect(oracle.status).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(failures.map(row=>row.scopes));
 for(const scenario of failures){
  let at=0,leases=0;const starts:string[]=[];
  const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:256*G,freeBytes:20*G}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:28*G,allocatedBytes:20*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>{leases++;return()=>undefined;},write:()=>{},publish:()=>{},run:async request=>{starts.push(request.scope);return{exitCode:request.scope==="compact"?scenario.exitCode:scenario.hostExitCode??0};}});
  for(at of scenario.ticks){controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));}
  expect(starts,scenario.name).toEqual(scenario.scopes);expect(leases).toBe(starts.length);await controller.stop();
 }
});

test("failed compaction preserves the lease and retries on changed image evidence",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}};
 let at=0,imageFree=28*G,available=true;const starts:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:256*G,freeBytes:20*G}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:imageFree,allocatedBytes:20*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>available?()=>undefined:undefined,write:()=>{},publish:()=>{},run:async request=>{starts.push(request.scope);return{exitCode:request.scope==="compact"?1:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();available=false;at=15000;await tick();expect(starts).toEqual(["compact"]);
 available=true;at=16000;await tick();expect(starts).toEqual(["compact","host"]);
 imageFree+=policy.usefulBytes;at=17000;await tick();expect(starts).toEqual(["compact","host","compact"]);await controller.stop();
});

test("compaction cooldown matches independent arithmetic",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x["ended"]+(min(300000,15000*2**min(10,x["passes"]-1)) if x["same"] and not x["emergency"] else 15000) for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.until));
 expect(cases.map(row=>diskCompactFutileUntilV1(row,15000,300000))).toEqual(cases.map(row=>row.until));
});

test("raw emergency and useful compact do not retain extra cooldown",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}};
 for(const scenario of ["emergency","useful"] as const){
  let at=0,free=20*G;const starts:string[]=[];
  const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:256*G,freeBytes:free}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:28*G,allocatedBytes:20*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async request=>{starts.push(request.scope);if(scenario==="useful"&&starts.length===2)free+=policy.usefulBytes;return{exitCode:0};}});
  const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
  await tick();at=15000;await tick();expect(starts).toEqual(["compact","compact"]);
  at=30000;await tick();expect(starts).toEqual(["compact","compact",scenario==="useful"?"compact":"host"]);
  if(scenario==="emergency"){free=10*G;at=31000;await tick();expect(starts.at(-1)).toBe("compact");}
  await controller.stop();
 }
});

test("the controller backs off each futile compact and admits changed evidence",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}};
 let at=0,free=20*G,imageFree=28*G;const starts:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:256*G,freeBytes:free}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:imageFree,allocatedBytes:20*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async request=>{starts.push(request.scope);return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();expect(starts).toEqual(["compact"]);
 at=15000;await tick();expect(starts).toEqual(["compact","compact"]);
 at=30000;await tick();expect(starts).toEqual(["compact","compact","host"]);
 at=31000;await tick();expect(starts).toEqual(["compact","compact","host"]);
 imageFree+=policy.usefulBytes;at=32000;await tick();expect(starts).toEqual(["compact","compact","host","compact"]);
 await controller.stop();
});

test("small image churn keeps futile history until growth reaches the original baseline",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}};
 let at=0,imageFree=28*G;const starts:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:256*G,freeBytes:20*G}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:imageFree,allocatedBytes:20*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async request=>{starts.push(request.scope);return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();at=15000;imageFree+=4096;await tick();at=30000;imageFree+=4096;await tick();expect(starts).toEqual(["compact","compact","host"]);
 at=31000;imageFree+=4096;await tick();expect(starts).toEqual(["compact","compact","host"]);
 at=32000;imageFree=28*G+policy.usefulBytes;await tick();expect(starts).toEqual(["compact","compact","host","compact"]);await controller.stop();
});

test("image evidence follows the neutral cases and independent arithmetic",()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys
d=json.load(sys.stdin); b=d['baseline']; print(json.dumps([max(0,b['allocatedBytes']+x['allocatedDelta']+b['freeBytes']+x['freeDelta']-b['capacityBytes']) < max(0,b['allocatedBytes']+b['freeBytes']-b['capacityBytes'])+d['usefulBytes'] for x in d['cases']]))`],{input:JSON.stringify(drift),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout) as boolean[];
 for(const [index,row] of drift.cases.entries()){
  const current={...drift.baseline,freeBytes:drift.baseline.freeBytes+row.freeDelta,allocatedBytes:drift.baseline.allocatedBytes+row.allocatedDelta};
  expect(diskCompactSameEvidenceV1(drift.baseline,current,drift.usefulBytes),row.name).toBe(expected[index]);expect(row.same).toBe(expected[index]);
 }
 expect(diskCompactSameEvidenceV1(drift.baseline,{...drift.baseline,id:"other"},drift.usefulBytes)).toBe(false);
 expect(diskCompactSameEvidenceV1(drift.baseline,{...drift.baseline,capacityBytes:drift.baseline.capacityBytes+1},drift.usefulBytes)).toBe(false);
});
