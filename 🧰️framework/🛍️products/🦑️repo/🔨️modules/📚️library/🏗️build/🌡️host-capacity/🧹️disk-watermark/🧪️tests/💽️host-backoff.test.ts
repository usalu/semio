import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import cases from "./🧫️fixtures/💽️host-backoff.json";
import schema from "./🧬️schema/💽️host-backoff.json";
import {createDiskWatermarkV1,diskHostFutileUntilV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,decideDiskWatermarkV1} from "../🟦️.ts";

test("host futile backoff follows bounded independent arithmetic and refuses pressure",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x["ended"]+min(300000,15000*2**min(10,x["passes"]-1)) if x["free"]>=x["baseline"] and (x["free"]>=x["hard"] or x["bound"]) and not x["inode"] and not x["pending"] else x["ended"]+15000 for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.until));
 expect(cases.map(row=>diskHostFutileUntilV1(row,15000,300000))).toEqual(cases.map(row=>row.until));
});


test("measured host scans back off independently of image work and yield to declining space",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100,compactBeforeEvict:false}};
 let at=0,free=20*G,imageFree=12*G;const starts:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:imageFree,allocatedBytes:16*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async request=>{starts.push(request.scope);return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();expect(starts).toEqual(["host"]);
 at=15000;await tick();expect(starts).toEqual(["host","host"]);
 at=16000;imageFree=G;await tick();expect(starts).toEqual(["host","host","image"]);
 imageFree=12*G;at=16001;await tick();expect(starts).toEqual(["host","host","image"]);expect(controller.state().gc.nextMs).toBe(45000);
 free-=policy.usefulBytes+1;at=30000;await tick();expect(starts).toEqual(["host","host","image","host"]);
 await controller.stop();
});


test("an unreadable end sample cannot extend cooldown",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100,compactBeforeEvict:false}};
 let at=0,starts=0,missing=false;
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>{if(missing){missing=false;return undefined;}return{partition:"/",totalBytes:1000*G,freeBytes:20*G};},images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:12*G,allocatedBytes:16*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts++;if(starts===3)missing=true;return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();at=15000;await tick();at=45000;await tick();expect(starts).toBe(3);
 at=60000;await tick();expect(starts).toBe(4);await controller.stop();
});


test("explicit additional cooldown preserves the observed completion time",()=>{
 const last={level:"hard" as const,endedMs:15000,freedBytes:0,outcome:"futile" as const},input={freeBytes:10,marks:{softBytes:30,hardBytes:20,hysteresisBytes:2,targetBytes:32},memory:{level:"hard" as const,last},nowMs:31000,mode:"enforce" as const};
 expect(decideDiskWatermarkV1(input).action).toBe("start");
 expect(decideDiskWatermarkV1({...input,hostAdditionalCooldownMilliseconds:15000})).toMatchObject({action:"cool",untilMs:45000});
 expect(last.endedMs).toBe(15000);
});

test("a host-bound volume at 0 B free is not collected every fifteen seconds: the futile passes back off, a volume that is not host-bound keeps the fast retry",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
 const count=async(hostBound:boolean)=>{
  let at=0,starts=0;
  const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/cas",totalBytes:104*G,freeBytes:0,hostBound}),now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts++;return{exitCode:0};}});
  for(at=0;at<=300000;at+=1000){controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));}
  await controller.stop();
  return starts;
 };
 expect(await count(false)).toBeGreaterThanOrEqual(15);
 expect(await count(true)).toBeLessThanOrEqual(7);
});

const futileRig=()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
 let at=0,free=10*G,files=90000000;const starts:number[]=[],logs:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free,totalFiles:100000000,freeFiles:files}),images:()=>[],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:line=>logs.push(line),publish:()=>{},run:async()=>{starts.push(at);if(starts.length===1)free=18*G;return{exitCode:0};}});
 const tick=async(time:number,measured?:number,measuredFiles?:number)=>{at=time;if(measured!==undefined)free=measured;if(measuredFiles!==undefined)files=measuredFiles;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 return{G,starts,logs,controller,tick};
};

test("a futile hard reclaim stays backed off while the free space jitters by less than a useful reclaim",async()=>{
 const run=futileRig(),G=run.G;
 await run.tick(0);await run.tick(15000);await run.tick(30000);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(45000,18*G-100*1024**2);await run.tick(59999);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(60000);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(90000,18*G-100*1024**2);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(91000,18*G-300*1024**2);expect(run.starts).toEqual([0,15000,30000,60000,91000]);
 await run.controller.stop();
});

test("a start inside the hysteresis band names the mark it is leaving, not only the watermark",async()=>{
 const run=futileRig();
 await run.tick(0);await run.tick(15000);
 const [first,second]=run.logs.filter(line=>line.includes("starting"));
 expect(first).not.toContain("hysteresis");expect(second).toContain("hysteresis");expect(second).toContain("20 GiB");expect(second).toContain("15 GiB");
 await run.controller.stop();
});

test("a futile hard reclaim stays backed off while the free file slots jitter, and restarts when they fall by a useful count",async()=>{
 const run=futileRig();
 await run.tick(0);await run.tick(15000);await run.tick(30000);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(45000,undefined,90000000-5000);await run.tick(59999);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(60000);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(90000,undefined,90000000-30000);expect(run.starts).toEqual([0,15000,30000,60000,90000]);
 await run.controller.stop();
});
