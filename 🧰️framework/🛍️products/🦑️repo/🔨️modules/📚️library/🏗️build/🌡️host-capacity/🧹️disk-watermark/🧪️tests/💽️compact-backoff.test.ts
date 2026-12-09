import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./💽️compact-backoff.json";
import Ajv from "ajv";
import schema from "./💽️compact-backoff.schema.json";
import {createDiskWatermarkV1,diskCompactFutileUntilV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../🟦️.ts";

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
 imageFree-=1;at=32000;await tick();expect(starts).toEqual(["compact","compact","host","compact"]);
 await controller.stop();
});
