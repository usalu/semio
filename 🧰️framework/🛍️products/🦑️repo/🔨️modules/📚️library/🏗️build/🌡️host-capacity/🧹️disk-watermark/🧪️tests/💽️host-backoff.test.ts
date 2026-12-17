import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import cases from "./🧫️fixtures/💽️host-backoff.json";
import schema from "./🧬️schema/💽️host-backoff.json";
import {createDiskWatermarkV1,diskHostFutileUntilV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,decideDiskWatermarkV1} from "../🟦️.ts";

test("host futile backoff follows bounded independent arithmetic and refuses pressure",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x["ended"]+min(300000,15000*2**min(10,x["passes"]-1)) if x["free"]>=x["baseline"] and x["free"]>=x["hard"] and not x["inode"] and not x["pending"] else x["ended"]+15000 for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.until));
 expect(cases.map(row=>diskHostFutileUntilV1(row,15000,300000))).toEqual(cases.map(row=>row.until));
});


test("declining space keeps the bounded repeat-scan delay",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
 let at=0,free=14*G;const starts:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free}),collectable:()=>"stable",now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts.push("host");return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();expect(starts).toEqual(["host"]);
 at=15000;await tick();expect(starts).toEqual(["host","host"]);
 at=16001;await tick();expect(starts).toEqual(["host","host"]);expect(controller.state().gc.nextMs).toBe(45000);
 free-=policy.usefulBytes+1;at=30000;await tick();expect(starts).toEqual(["host","host"]);
 at=45000;await tick();expect(starts).toEqual(["host","host","host"]);
 await controller.stop();
});


test("an unreadable end sample preserves the existing futile streak",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
 let at=0,starts=0,missing=false;
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>{if(missing){missing=false;return undefined;}return{partition:"/",totalBytes:1000*G,freeBytes:14*G};},collectable:()=>"stable",now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts++;if(starts===3)missing=true;return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 await tick();at=15000;await tick();at=45000;await tick();expect(starts).toBe(3);
 at=60000;await tick();expect(starts).toBe(3);
 at=105000;await tick();expect(starts).toBe(4);await controller.stop();
});


test("explicit additional cooldown preserves the observed completion time",()=>{
 const last={level:"hard" as const,endedMs:15000,freedBytes:0,outcome:"futile" as const},input={freeBytes:10,marks:{softBytes:30,hardBytes:20,hysteresisBytes:2,targetBytes:32},memory:{level:"hard" as const,last},nowMs:31000,mode:"enforce" as const};
 expect(decideDiskWatermarkV1(input).action).toBe("start");
 expect(decideDiskWatermarkV1({...input,hostAdditionalCooldownMilliseconds:15000})).toMatchObject({action:"cool",untilMs:45000});
 expect(last.endedMs).toBe(15000);
});

const futileRig=()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
 let at=0,free=10*G,files=90000000;const starts:number[]=[],logs:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free,totalFiles:100000000,freeFiles:files}),now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:line=>logs.push(line),publish:()=>{},run:async()=>{starts.push(at);if(starts.length===1)free=18*G;return{exitCode:0};}});
 const tick=async(time:number,measured?:number,measuredFiles?:number)=>{at=time;if(measured!==undefined)free=measured;if(measuredFiles!==undefined)files=measuredFiles;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 return{G,starts,logs,controller,tick};
};

test("a futile hard reclaim keeps its delay while free space falls within the same scope",async()=>{
 const run=futileRig(),G=run.G;
 await run.tick(0);await run.tick(15000);await run.tick(30000);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(45000,18*G-100*1024**2);await run.tick(59999);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(60000);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(90000,18*G-100*1024**2);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(91000,18*G-300*1024**2);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(120000);expect(run.starts).toEqual([0,15000,30000,60000,120000]);
 await run.controller.stop();
});

test("a start inside the hysteresis band names the mark it is leaving, not only the watermark",async()=>{
 const run=futileRig();
 await run.tick(0);await run.tick(15000);
 const [first,second]=run.logs.filter(line=>line.includes("starting"));
 expect(first).not.toContain("hysteresis");expect(second).toContain("hysteresis");expect(second).toContain("20 GiB");expect(second).toContain("15 GiB");
 await run.controller.stop();
});

test("falling file slots above the inode emergency mark keep the byte-scan delay",async()=>{
 const run=futileRig();
 await run.tick(0);await run.tick(15000);await run.tick(30000);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(45000,undefined,90000000-5000);await run.tick(59999);expect(run.starts).toEqual([0,15000,30000]);
 await run.tick(60000);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(90000,undefined,90000000-30000);expect(run.starts).toEqual([0,15000,30000,60000]);
 await run.tick(120000);expect(run.starts).toEqual([0,15000,30000,60000,120000]);
 await run.controller.stop();
});
