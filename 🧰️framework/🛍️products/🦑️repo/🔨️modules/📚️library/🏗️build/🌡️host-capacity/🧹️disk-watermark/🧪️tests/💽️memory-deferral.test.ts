import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./🧫️fixtures/💽️memory-deferral.json" with {type:"json"};
import schema from "./🧬️schema/💽️memory-deferral.json" with {type:"json"};
import {createDiskWatermarkV1,shouldDeferSoftReclaimV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,isDiskWatermarkStateV1} from "../🟦️.ts";

test("only discretionary soft work is deferred by an active hold",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:");
 try{for(const row of rows){const oracle=Boolean(db.query("select ?1 and ?2 != 'hard' and ?3 = 'soft' and ?4 = 0").values(row.hold,row.hostLevel,row.workLevel,row.pending)[0][0]);expect(shouldDeferSoftReclaimV1(row as Parameters<typeof shouldDeferSoftReclaimV1>[0])).toBe(row.defer);expect(row.defer).toBe(oracle);}}finally{db.close();}
});

test("memory hold defers soft scans but not hard, pending or existing work",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}},starts:string[]=[],logs:string[]=[];let free=20*G,pending=0,release:(()=>void)|undefined,aborted=false;
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free}),images:()=>[],now:()=>1,override:()=>({source:"machine-file",value:{soft:{bytes:30*G,percent:100},hard:{bytes:10*G,percent:100},hysteresis:{bytes:G,percent:100}}}),relief:{scope:()=>"/",pending:()=>pending},lease:()=>()=>{},run:async request=>{starts.push(request.level);request.signal.addEventListener("abort",()=>{aborted=true});await new Promise<void>(resolve=>{release=resolve});return{exitCode:0}},write:line=>logs.push(line),publish:()=>{}});
 controller.tick("enforce",{memoryHold:true});controller.tick("enforce",{memoryHold:true});expect(starts).toEqual([]);expect(controller.state().gc.state).toBe("idle");expect(isDiskWatermarkStateV1(controller.state())).toBe(true);expect(logs.filter(line=>line.includes("Deferring soft reclaim"))).toHaveLength(1);
 pending=1;controller.tick("enforce",{memoryHold:true});expect(logs.filter(line=>line.includes("no longer deferred"))).toHaveLength(1);expect(starts).toEqual(["soft"]);pending=0;controller.tick("enforce",{memoryHold:true});expect(aborted).toBe(false);release!();await new Promise(resolve=>setImmediate(resolve));
 free=5*G;controller.tick("enforce",{memoryHold:true});expect(starts).toEqual(["soft","hard"]);release!();await new Promise(resolve=>setImmediate(resolve));await controller.stop();
});

test("hard image and inode recovery remain reachable and soft resumes after hold",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
 for(const which of ["image","inode","floor","resume"]){
  const starts:{level:string;scope:string}[]=[];let hold=true;
  const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:20*G,...which==="inode"?{totalFiles:100000,freeFiles:1}:{}}),images:()=>which==="image"?[{id:"fixture",capacityBytes:32*G,freeBytes:100*1024**2,allocatedBytes:16*G}]:which==="floor"?[{id:"fixture",capacityBytes:100*G,freeBytes:100*G,allocatedBytes:0}]:[],now:()=>1,override:()=>({source:"machine-file",value:{soft:{bytes:30*G,percent:100},hard:{bytes:10*G,percent:100},hysteresis:{bytes:G,percent:100}}}),lease:()=>()=>{},run:async request=>{starts.push({level:request.level,scope:request.scope});return{exitCode:0}},write:()=>{},publish:()=>{}});
  controller.tick("enforce",{memoryHold:hold});
  if(which==="resume"){expect(starts).toEqual([]);hold=false;controller.tick("enforce",{memoryHold:hold});expect(starts).toEqual([{level:"soft",scope:"host"}]);}
  else expect(starts).toEqual([{level:"hard",scope:which==="image"?"image":"host"}]);
  await new Promise(resolve=>setImmediate(resolve));await controller.stop();
 }
});
