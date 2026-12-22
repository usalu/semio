import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createDiskWatermarkV1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {createWardenOfferV1} from "../../🤝️handover/🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import {TEST_WARDEN_INPUT_V1,TEST_WARDEN_POLICY_V1} from "../🎛️policy/🟦️.ts";

type Change="source"|"candidate"|"none";
export async function exerciseDiskHandover(directory:string,change:Change){
 const code="0123456789abcdef",gib=1024**3,lock=join(directory,"lock.json");
 let now=1000,alive=true,source=code,settled=false,held=false,after=0,owned=true,aborted=false,releases=0;
 const host={totalMegabytes:16384,availableMegabytes:9000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:2500,swapVolumeFreeMegabytes:35000} as const;
 const watermark=createDiskWatermarkV1({
  platform:"darwin",pid:process.pid,policy:{...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce"},now:()=>now,
  facts:()=>{
   if(settled){after++;owned&&=JSON.parse(readFileSync(lock,"utf8")).pid===process.pid;}
   return{partition:"/",totalBytes:1000*gib,freeBytes:900*gib};
  },
  override:()=>({source:"default"}),lease:()=>{
   if(held)throw Error("duplicate disk lease");
   held=true;return()=>{held=false;releases++;};
  },
  write:()=>{},publish:()=>{},run:async()=>{throw Error("unexpected reclaim");},
  orphans:{intervalMilliseconds:1000,sweep:signal=>new Promise(resolve=>signal.addEventListener("abort",()=>{
   aborted=true;
   if(change==="source")source="fedcba9876543210";
   if(change==="candidate")alive=false;
   settled=true;resolve([]);
  },{once:true}))},
 });
 const result=await runHostWardenLoopV1({
  ...TEST_WARDEN_INPUT_V1,policy:{...TEST_WARDEN_POLICY_V1,codeCheckMilliseconds:0,idleMilliseconds:60000},
  tables:{roots:["^/never"],never:[],kinds:[]},platform:"linux",grants:()=>[],waiters:()=>[],workspaces:[],
  code:"0000000000000000",sources:()=>source,maxTicks:5,watermark,
  ports:{directory,now:()=>now,write:()=>{},mode:()=>"enforce",sample:async()=>host,table:async()=>[],signal:()=>{throw Error("unexpected signal");},sleep:async()=>{now++;}},
  successor:(owner,wanted,deadline)=>{
   const fields={pid:20,parent:owner.pid,start:owner.start,code:wanted};
   const offer=createWardenOfferV1({pid:20,live:()=>alive,send:(_message,done)=>{done(null);offer.receive({kind:"warden-armed-v1",...fields},now);},disconnect:()=>{}},owner,wanted,deadline);
   offer.receive({kind:"warden-ready-v1",...fields},now);return offer;
  },
 });
 const {outcome}=JSON.parse(readFileSync(join(directory,"handover-status.json"),"utf8"));
 return {outcome,reason:result.reason,diskTicked:after>0,owned,aborted,releases};
}
