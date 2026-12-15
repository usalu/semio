import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createDiskWatermarkV1,diskFailureUntilV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,isDiskWatermarkStateV1,type DiskWatermarkStateV1} from "../🟦️.ts";

const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
const marks={source:"machine-file" as const,value:{soft:{bytes:30*G,percent:100},hard:{bytes:10*G,percent:100},hysteresis:{bytes:G,percent:100}}};
const rig=(options:{free:number;exitCode?:()=>number|null;images?:boolean;previous?:DiskWatermarkStateV1})=>{
 let at=1000;const starts:string[]=[],logs:string[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:options.free}),images:()=>options.images===true?[{id:"fixture",capacityBytes:100*G,freeBytes:100*G,allocatedBytes:0}]:[],now:()=>at,override:()=>marks,lease:()=>()=>{},...options.previous===undefined?{}:{previous:()=>options.previous},run:async request=>{starts.push(request.level);return{exitCode:options.exitCode?.()??0};},write:line=>logs.push(line),publish:()=>{}});
 const tick=async(advance:number,danger=false)=>{at+=advance;controller.tick("enforce",{memoryDanger:danger});await new Promise(resolve=>setImmediate(resolve));await new Promise(resolve=>setImmediate(resolve));};
 return{controller,starts,logs,tick,at:()=>at};
};

test("failure backoff doubles from the cooldown, is capped and matches an independent calculation",()=>{
 const cases=[1,2,3,4,5,8,12,40].map(passes=>({passes,ended:7000}));
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x["ended"]+min(1800000,15000*2**min(10,x["passes"]-1)) for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(cases.map(row=>diskFailureUntilV1(row,15000,1800000))).toEqual(JSON.parse(oracle.stdout));
});

test("a reclaim that keeps failing is not relaunched every pass: the wait grows and is published",async()=>{
 const run=rig({free:5*G,exitCode:()=>137});
 await run.tick(0);expect(run.starts).toEqual(["hard"]);
 await run.tick(1000);await run.tick(5000);expect(run.starts).toHaveLength(1);
 const state=run.controller.state();expect(isDiskWatermarkStateV1(state)).toBe(true);expect(state.backoff?.[0]).toMatchObject({key:"host",passes:1});
 await run.tick(20000);expect(run.starts).toHaveLength(2);
 await run.tick(20000);expect(run.starts).toHaveLength(2);
 await run.tick(20000);expect(run.starts).toHaveLength(3);
 expect(run.controller.state().backoff?.[0]).toMatchObject({passes:3});
 expect(run.logs.filter(line=>line.includes("without result")).length).toBe(3);
 await run.controller.stop();
});

test("a success resets the backoff and a restarted warden keeps it from the published state",async()=>{
 let code:number|null=137;const run=rig({free:5*G,exitCode:()=>code});
 await run.tick(0);await run.tick(16000);expect(run.starts).toHaveLength(2);
 const published=run.controller.state();expect(published.backoff?.[0]?.passes).toBe(2);
 const successor=rig({free:5*G,previous:published});
 await successor.tick(0);expect(successor.starts).toEqual([]);
 await run.tick(20000);expect(run.starts).toHaveLength(2);code=0;await run.tick(11000);expect(run.starts).toHaveLength(3);expect(run.controller.state().backoff).toBeUndefined();
 await run.controller.stop();
});

test("no reclaim starts while the memory guard is at its danger level, then it starts",async()=>{
 const run=rig({free:5*G});
 await run.tick(0,true);await run.tick(1000,true);expect(run.starts).toEqual([]);expect(run.logs.filter(line=>line.includes("danger level"))).toHaveLength(1);
 await run.tick(1000,false);expect(run.starts).toEqual(["hard"]);
 await run.controller.stop();
});

test("the start line names the free space the verdict judged, not only the measured one",async()=>{
 const run=rig({free:20*G,images:true});
 await run.tick(0);expect(run.starts).toEqual(["hard"]);
 const line=run.logs.find(entry=>entry.includes("starting"))!;
 expect(line).toContain("20 GiB");expect(line).toContain("minus");expect(line).toContain("may still claim");
 const plain=rig({free:5*G});await plain.tick(0);expect(plain.logs.find(entry=>entry.includes("starting"))).not.toContain("minus");
 await run.controller.stop();await plain.controller.stop();
});
