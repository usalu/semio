import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {waitForHeavyCommandDiskV1} from "../🟦️.ts";
import type {DiskWatermarkStateV1} from "../../🧹️disk-watermark/🟦️.ts";

const G=1024**3;

test("a heavy command on a machine whose disk reclaim is stuck is refused at once with the reason in both languages, not after thirty minutes",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"stuck-"));
 try{
  const state:DiskWatermarkStateV1={version:1,atMs:0,pid:1,mode:"enforce",enabled:true,platform:"darwin",source:"default",level:"hard",gc:{state:"cooling",level:"hard",scope:"host",nextMs:90000},counters:{started:3,escalated:0,cancelled:0,failed:0,futile:3},stuck:{level:"hard",sinceMs:0,passes:3,nextMs:90000,help:{kind:"build-images",bytes:59*G}}};
  let slept=0;const lines:string[]=[];
  const run=waitForHeavyCommandDiskV1({SEMIO_CAS_ROOT:join(folder,"cas"),LANG:"en"},["cargo","build"],{workspace:folder,expectedBytes:4*G,partition:()=>({partition:"/",totalBytes:228*G,freeBytes:7*G,usedFraction:0} as never),mount:()=>"/",write:line=>lines.push(line),watermark:{state:()=>state,override:()=>({}),images:()=>[],now:()=>0,sleep:async()=>{slept++;}}});
  const error=await run.then(()=>undefined,reason=>reason as Error);
  expect(error).toBeInstanceOf(Error);
  expect(error!.message).toContain("only the build images, 59 GiB, could free space; that needs a decision by a person");
  expect(error!.message).toContain("nur die Build-Images, 59 GiB, könnten Platz schaffen; das braucht eine Entscheidung durch eine Person");
  expect(slept).toBe(0);
 }finally{rmSync(folder,{recursive:true,force:true});}
});
