import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {ensureHostWardenV1,hostWardenDirectoryV1} from "../../🔁️loop/🟦️.ts";

export function exerciseWardenEnsure(directory:string,steps:readonly Readonly<{lock:string;code:string;memo?:boolean}>[]){
 const folder=hostWardenDirectoryV1(directory),lock=join(folder,"lock.json"),at=100000;
 mkdirSync(folder,{recursive:true});
 const state={version:1,atMs:at,pid:process.pid,code:"same",mode:"enforce",level:"calm",hold:false,
  host:{totalMegabytes:16384,availableMegabytes:8000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null},
  guardMegabytes:2048,dangerMegabytes:1024,resumeMegabytes:3072,swapRoomMegabytes:null,headroomMegabytes:null,headroomGuardMegabytes:2048,headroomDangerMegabytes:1024,
  subjects:{count:0,megabytes:0,byKind:{}},suspended:[],counters:{suspended:0,resumed:0,cancelled:0,ticks:1},lastAlarms:[],
  overhead:{tickMillisecondsP50:1,tickMillisecondsP95:1,cpuBasisPoints:0,residentMegabytes:4}};
 writeFileSync(join(folder,"state.json"),JSON.stringify(state));
 let forks=0,previous="";
 return steps.map((step,index)=>{
  if(step.lock!==previous){
   if(step.lock==="missing")rmSync(lock,{recursive:true,force:true});
   else if(step.lock==="invalid"){
    rmSync(lock,{force:true});
    mkdirSync(lock);
   }else{
    rmSync(lock,{recursive:true,force:true});
    writeFileSync(lock,JSON.stringify({pid:process.pid,start:step.lock==="held"?"":"different process birth"}));
   }
   previous=step.lock;
  }
  const outcome=ensureHostWardenV1({directory,code:step.code,nowMs:at+index,memoise:step.memo,spawn:()=>{forks++;}});
  return {...outcome,forks};
 });
}
