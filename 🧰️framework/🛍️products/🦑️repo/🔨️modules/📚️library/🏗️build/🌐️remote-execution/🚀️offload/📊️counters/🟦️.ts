import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {appendFileSync,mkdirSync,readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {OFFLOAD_POLICY_V1,OFFLOAD_REASONS_V1} from "../📐️policy/🟦️.ts";

/** 📊️ The offload counters of this machine as the load reporter reads them: units handed to another machine, units the fleet refused for lack of headroom, units that fell back to a local compile after a fault. */
export type OffloadCountersV1=Readonly<{out:number;refused:number;fellBack:number}>;
const KINDS=["out","refused","fellBack"] as const;
const directory=(root:string)=>machinePathV1(root,".cache","f","offload-counters");

/** 📂️ The directory of the offload counters of a workspace; the verdict memo (`🧠️verdicts`) keeps its directory beside it. */
export const offloadCountersDirectoryV1=directory;

/** 🔖️ Why units did not leave: the count of every decline or fall-back reason of the closed list `OFFLOAD_REASONS_V1` (any other name is dropped) (`no-idle-machine`, `worker-policy`, `incomplete-inputs`, `infrastructure`, ...), one file per reason below `.cache/f/offload-counters/reason/`, so the sum of `refused` and `fellBack` can be told apart by cause. */
export function readOffloadReasonCountersV1(root:string):Readonly<Record<string,number>>{
 const found:Record<string,number>={};
 try{for(const name of readdirSync(join(directory(root),"reason")))try{found[name]=statSync(join(directory(root),"reason",name)).size;}catch{}}catch{}
 return Object.freeze(found);
}

/** 🔢️ The counts as the sizes of one file per kind (a byte per event, appended: POSIX makes that atomic across processes, so nothing is lost and no lock is taken). */
export function readOffloadCountersV1(root:string):OffloadCountersV1{
 const size=(name:string)=>{try{return statSync(join(directory(root),name)).size;}catch{return 0;}};
 return Object.freeze({out:size("out"),refused:size("refused"),fellBack:size("fellBack")});
}

/** 🗺️ How an unmapped-path decline is told apart (`unmappedPath` of the offload policy): the closed list of its classes, the components of the path prefix kept and the most prefixes one machine keeps. */
export const UNMAPPED_PATH_V1=OFFLOAD_POLICY_V1.unmappedPath;
/** 🗺️ The class of an unmapped-path decline, from the words of its detail: `module-dir` (no remap covers the directory of its module), `working-dir`, `outside-manifest` (its source lies outside the package directory), `environment` (a variable carries a path), `manifest` (the manifest path) or `argument` (a compiler argument). */
export function unmappedPathClassV1(detail:string):string{
 if(detail.startsWith("no --remap-path-prefix covers the module directory"))return "module-dir";
 if(detail.startsWith("no --remap-path-prefix covers the working directory"))return "working-dir";
 if(detail.startsWith("source outside CARGO_MANIFEST_DIR"))return "outside-manifest";
 if(detail.startsWith("environment "))return "environment";
 if(detail.startsWith("CARGO_MANIFEST_"))return "manifest";
 return "argument";
}
/** 🗺️ The first `prefixComponents` components of the first absolute path of a detail: the bounded name under which the paths that cannot be mapped are counted together; `undefined` when the detail names no path. */
export function unmappedPathPrefixV1(detail:string):string|undefined{
 const found=/\/[^\s:,]+/u.exec(detail);if(found===null)return undefined;
 return "/"+found[0].split("/").filter(part=>part!=="").slice(0,UNMAPPED_PATH_V1.prefixComponents).join("/");
}
const prefixDirectory=(root:string)=>join(directory(root),"prefix");
/** 🗺️ The most counted path prefixes of the unmapped-path declines of this machine (one file per prefix below `prefix/`, a byte per decline, at most `maximumPrefixes` files), the largest first. */
export function readOffloadUnmappedPrefixesV1(root:string,limit:number):readonly Readonly<{prefix:string;count:number}>[]{
 const rows:{prefix:string;count:number}[]=[];
 try{for(const name of readdirSync(prefixDirectory(root)))try{rows.push({prefix:decodeURIComponent(name),count:statSync(join(prefixDirectory(root),name)).size});}catch{}}catch{}
 return rows.sort((left,right)=>right.count-left.count||(left.prefix<right.prefix?-1:1)).slice(0,limit);
}
const countFile=(directoryPath:string,name:string):void=>{try{appendFileSync(join(directoryPath,name),"1");}catch{mkdirSync(directoryPath,{recursive:true});appendFileSync(join(directoryPath,name),"1");}};

/** 🤐️ Counts a refusal whose sender stated no reason (a scheduler of an older generation), beside the reasons under `reason-not-stated`. Never throws. */
export function countOffloadUnstatedRefusalV1(root:string):void{
 try{countFile(join(directory(root),"reason"),"reason-not-stated");}catch{}
}

/** ➕️ Counts events and mirrors the absolute counts into the `offload` object of `.cache/f/build-counters.json`, keeping every other field of that file (the unit cache counters). A decline for `unmapped-path` is also counted by its class (`unmapped-path.<class>`) and, from the `detail`, by its path prefix. The file is written atomically from the monotonic count files, so a concurrent writer of the same file at worst shows a stale count until the next event. Never throws. */
export function bumpOffloadCountersV1(root:string,add:Partial<OffloadCountersV1>,reason?:string,detail?:string):void{
 try{
  const base=directory(root);
  if(reason!==undefined&&OFFLOAD_REASONS_V1.includes(reason)){
   countFile(join(base,"reason"),reason);
   if((reason==="local-slot"||reason==="path-mapped")&&detail!==undefined&&OFFLOAD_REASONS_V1.includes(reason+"."+detail))countFile(join(base,"reason"),reason+"."+detail);
   if(reason==="unmapped-path"&&detail!==undefined){
    countFile(join(base,"reason"),"unmapped-path."+unmappedPathClassV1(detail));
    const prefix=unmappedPathPrefixV1(detail);
    if(prefix!==undefined){const name=encodeURIComponent(prefix).slice(0,200),known=(()=>{try{return readdirSync(prefixDirectory(root));}catch{return[] as string[];}})();if(known.includes(name)||known.length<UNMAPPED_PATH_V1.maximumPrefixes)countFile(prefixDirectory(root),name);}
   }
  }
  if(KINDS.every(kind=>(add[kind]??0)<1))return;
  for(const kind of KINDS){
   const count=add[kind]??0;if(count<1)continue;
   try{appendFileSync(join(base,kind),"1".repeat(count));}catch{mkdirSync(base,{recursive:true});appendFileSync(join(base,kind),"1".repeat(count));}
  }
  const path=machinePathV1(root,".cache","f","build-counters.json");let value:Record<string,unknown>={version:1};
  try{value=JSON.parse(readFileSync(path,"utf8")) as Record<string,unknown>;}catch{}
  const temporary=path+"."+process.pid+"."+Math.random().toString(16).slice(2,8);
  writeFileSync(temporary,JSON.stringify({...value,version:1,unit:value.unit??{localHit:0,remoteHit:0,miss:0,stored:0},offload:readOffloadCountersV1(root)})+"\n");renameSync(temporary,path);
 }catch{}
}
