import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import rows from "./💽️repeat-futile.json";
import schema from "./💽️repeat-futile.schema.json";
import {diskRepeatFutileUntilV1} from "../🎛️controller/🟦️.ts";

test("same-scope futile floor agrees with SQLite and grants one evidenced retry",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sqlite3,sys\ndb=sqlite3.connect(':memory:')\nrows=json.load(sys.stdin)\nprint(json.dumps([db.execute('select 1000 + case when ? or (? and not ?) then 15000 else min(300000, 15000 * (1 << min(10, ? - 1))) end',(r['inode'],r['evidence'],r['used'],r['passes'])).fetchone()[0] for r in rows]))`],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(rows.map(row=>row.until));
 expect(rows.map(row=>diskRepeatFutileUntilV1({...row,ended:1000},15000,300000))).toEqual(rows.map(row=>row.until));
});

test("changing eligibility earns only one early retry and unknown samples preserve the streak",async()=>{
 const {createDiskWatermarkV1}=await import("../🎛️controller/🟦️.ts");
 const {DISK_WATERMARK_POLICY_V1}=await import("../🟦️.ts");
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
 let at=0,fingerprint="a",missing=false;const starts:number[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>{if(missing){missing=false;return undefined}return {partition:"/",totalBytes:100*G,freeBytes:0}},collectable:()=>fingerprint,now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts.push(at);if(starts.length===3)missing=true;return{exitCode:0}}});
 const tick=async(time:number,entry:string)=>{at=time;fingerprint=entry;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve))};
 await tick(0,"a");await tick(15000,"a");await tick(30000,"b");expect(starts).toEqual([0,15000,30000]);
 await tick(45000,"c");expect(starts).toEqual([0,15000,30000]);expect(controller.state().gc.nextMs).toBe(90000);
 await tick(90000,"d");expect(starts).toEqual([0,15000,30000,90000]);await controller.stop();
});

test("an urgent inode shortage still bypasses the repeated byte-scan floor",async()=>{
 const {createDiskWatermarkV1}=await import("../🎛️controller/🟦️.ts");
 const {DISK_WATERMARK_POLICY_V1}=await import("../🟦️.ts");
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
 let at=0,files=90000000;const starts:number[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:100*G,freeBytes:0,totalFiles:100000000,freeFiles:files}),now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts.push(at);return{exitCode:0}}});
 const tick=async(time:number)=>{at=time;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve))};
 await tick(0);await tick(15000);files=0;await tick(30000);expect(starts).toEqual([0,15000,30000]);await controller.stop();
});

test("an ordinary retry after its full delay does not spend the early retry",async()=>{
 const {createDiskWatermarkV1}=await import("../🎛️controller/🟦️.ts");
 const {DISK_WATERMARK_POLICY_V1}=await import("../🟦️.ts");
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};
 let at=0,fingerprint="a";const starts:number[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:100*G,freeBytes:0}),collectable:()=>fingerprint,now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{starts.push(at);return{exitCode:0}}});
 const tick=async(time:number,entry:string)=>{at=time;fingerprint=entry;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve))};
 await tick(0,"a");await tick(15000,"a");await tick(45000,"b");await tick(60000,"c");expect(starts).toEqual([0,15000,45000,60000]);await controller.stop();
});
