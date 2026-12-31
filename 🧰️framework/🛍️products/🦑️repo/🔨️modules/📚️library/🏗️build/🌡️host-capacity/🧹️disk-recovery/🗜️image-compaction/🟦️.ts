import {lstatSync,readdirSync,statfsSync,statSync} from "node:fs";
import {basename,join} from "node:path";
import {spawn} from "node:child_process";
import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {nativeImageReclaimDueV1,type NativeImageReclaimRuleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/📋️policy/🟦️.ts";
import {realOrphanImagePortsV1,type OrphanImagePortsV1} from "../../../🧹️cache-gc/🧟️orphan-images/🟦️.ts";
import {diskTextV1,type DiskLanguageV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const IMAGE_COMPACTION_POLICY_V1=schema.policy;
const P=IMAGE_COMPACTION_POLICY_V1;
/** 🗜️ The rule that decides for every partition and every sparse image whether it holds host blocks it no longer uses; a partition without an authored rule uses this one. */
export const IMAGE_COMPACTION_RULE_V1:NativeImageReclaimRuleV1=Object.freeze({...P.rule});

/** 🗜️ Whether an image holds host blocks it no longer uses: the allocation exceeds the bytes used inside by at least the floor and the ratio (tight host: an eighth of the floor, no ratio). Pure; the Python model of the tests agrees.
 * @see ./🧪️tests/🟦️.ts */
export function imageCompactionDueV1(allocatedBytes:number,usedBytes:number,hostFreeBytes:number,rule:NativeImageReclaimRuleV1=IMAGE_COMPACTION_RULE_V1):boolean{return nativeImageReclaimDueV1(rule,allocatedBytes,usedBytes,hostFreeBytes);}

export type ImageCompactionPlanV1=Readonly<{mechanism:"hdiutil-compact"|"optimize-vhd"|"in-place-reclaim"|"none";program:string;arguments:readonly string[]}>;
/** 🗜️ The mechanism that returns the blocks of one image on one platform: `hdiutil compact` for macOS sparse images and bundles, `Optimize-VHD` for Windows virtual disks, the product's in-place reclaim for the raw fixed images, none otherwise. Pure.
 * @see https://ss64.com/mac/hdiutil.html */
export function imageCompactionPlanV1(platform:string,image:string):ImageCompactionPlanV1{
 const name=basename(image).toLowerCase(),row=P.mechanisms.find(item=>item.platform===platform&&item.extensions.some(extension=>name.endsWith(extension)));
 return row===undefined?{mechanism:"none",program:"",arguments:[]}:{mechanism:row.mechanism as ImageCompactionPlanV1["mechanism"],program:row.program,arguments:row.arguments.map(argument=>argument.replace("{image}",()=>image))};
}

export type ImageCompactionCandidateV1=Readonly<{image:string;allocatedBytes:number;usedBytes:number|undefined}>;
export type ImageCompactionPortsV1=Readonly<Pick<OrphanImagePortsV1,"attached"|"holders">&{platform:string;hostFreeBytes(path?:string):number|undefined;volumeDevice(path:string):number|undefined;candidates(root:string,signal?:AbortSignal):Promise<readonly ImageCompactionCandidateV1[]>;allocatedBytes(image:string):number;run(program:string,arguments_:readonly string[],signal?:AbortSignal):Promise<boolean>}>;
export type ImageCompactionRowV1=Readonly<{image:string;result:"compacted"|"would-compact"|"kept"|"failed";reason:string;beforeBytes:number;afterBytes:number}>;

/** 🗜️ Compacts every detached sparse image that is far below its allocation: an attached image, a held one, one whose use is unknown below the floor and one without a mechanism on this platform stay; a dry run only names them; at most `maximumPerSweep` per sweep, progress per image in the language asked for, cancellation between images.
 * @see ./🧪️tests/🟦️.ts */
export async function compactSparseImagesV1(root:string,ports:ImageCompactionPortsV1,options:Readonly<{dryRun:boolean;language:DiskLanguageV1;pressure?:Readonly<{path:string;requiredFreeBytes:number}>;report?(line:string):void;signal?:AbortSignal}>):Promise<readonly ImageCompactionRowV1[]>{
 const write=options.report??(()=>undefined),text=(key:string,values:Record<string,string|number>)=>diskTextV1(key,options.language,values),rows:ImageCompactionRowV1[]=[];
 options.signal?.throwIfAborted();
 const pressure=options.pressure,path=pressure?.path,device=path===undefined?undefined:ports.volumeDevice(path),free=path===undefined?undefined:ports.hostFreeBytes(path);
 if(pressure!==undefined&&(device===undefined||!Number.isSafeInteger(device)||device<=0||free===undefined||!Number.isFinite(free)||free<0||!Number.isFinite(pressure.requiredFreeBytes)||pressure.requiredFreeBytes<0||free>=pressure.requiredFreeBytes))return[];
 const candidates=await ports.candidates(root,options.signal);if(candidates.length===0)return[];
 const table=await ports.attached();let taken=0;
 for(const candidate of [...candidates].sort((first,second)=>second.allocatedBytes-first.allocatedBytes||(first.image<second.image?-1:1))){
  options.signal?.throwIfAborted();
  const finish=(result:ImageCompactionRowV1["result"],reason:string,afterBytes:number=candidate.allocatedBytes,message:string="")=>{
   rows.push({image:candidate.image,result,reason,beforeBytes:candidate.allocatedBytes,afterBytes});
   const reasonText=diskTextV1("compaction.reason-"+reason,options.language,{}),sizes={before:formatDiskBytesV1(candidate.allocatedBytes),after:formatDiskBytesV1(afterBytes)};
   write(result==="compacted"?text("compaction.compacted",{image:candidate.image,...sizes}):result==="would-compact"?text("compaction.would-compact",{image:candidate.image,allocated:sizes.before,used:candidate.usedBytes===undefined?"?":formatDiskBytesV1(candidate.usedBytes)}):result==="failed"?text("compaction.failed",{image:candidate.image,reason:reasonText,message}):text("compaction.kept",{image:candidate.image,reason:reasonText}));
  };
  if(pressure!==undefined&&ports.volumeDevice(candidate.image)!==device)continue;
  const plan=imageCompactionPlanV1(ports.platform,candidate.image);
  if(plan.mechanism==="none"){finish("kept","platform");continue;}
  if(plan.mechanism==="in-place-reclaim"){finish("kept","in-place");continue;}

  if(table===null||table.some(row=>row.image===candidate.image)){finish("kept",table===null?"holders-unknown":"attached");continue;}
  const holders=await ports.holders([candidate.image]);
  if(holders.kind!=="free"){finish("kept",holders.kind==="unknown"?"holders-unknown":"held");continue;}
  options.signal?.throwIfAborted();
  const host=ports.hostFreeBytes(path);
  if(pressure!==undefined&&(ports.volumeDevice(path!)!==device||ports.volumeDevice(candidate.image)!==device||host===undefined||!Number.isFinite(host)||host<0))continue;
  if(pressure!==undefined&&host!>=pressure.requiredFreeBytes)break;
  const due=candidate.usedBytes===undefined?candidate.allocatedBytes>=IMAGE_COMPACTION_RULE_V1.reclaimFloorBytes:imageCompactionDueV1(candidate.allocatedBytes,candidate.usedBytes,host??Number.MAX_SAFE_INTEGER);
  if(!due){finish("kept","not-due");continue;}
  if(taken>=P.maximumPerSweep)break;
  taken++;
  if(options.dryRun){finish("would-compact","not-due");continue;}
  try{
   const ok=await ports.run(plan.program,plan.arguments,options.signal);
   options.signal?.throwIfAborted();
   if(ok)finish("compacted","not-due",ports.allocatedBytes(candidate.image));else finish("failed","compact-failed");
  }catch(error){if(options.signal?.aborted)throw error;finish("failed","compact-failed",candidate.allocatedBytes,String((error as Error)?.message??error).slice(0,200));}
 }
 return Object.freeze(rows);
}

/** 🗜️ The machine as the sweep asks it: the sparse images below the roots of the checkout found without following links (never below a skipped name, within the depth and entry bounds), the allocation of a file by its blocks, the attach table and holders of the orphan-image ports and the compaction command bounded by its time. */
export function realImageCompactionPortsV1(signal?:AbortSignal):ImageCompactionPortsV1{
 const real=realOrphanImagePortsV1(signal),allocated=(image:string)=>{const row=lstatSync(image);return process.platform==="win32"||!(row.blocks>0)?row.size:row.blocks*512;};
 const named=(name:string)=>P.mechanisms.some(row=>row.platform===process.platform&&row.mechanism!=="in-place-reclaim"&&row.extensions.some(extension=>name.toLowerCase().endsWith(extension)));
 return Object.freeze({
  platform:process.platform,attached:real.attached,holders:real.holders,
  hostFreeBytes:(path=".")=>{try{const row=statfsSync(path),free=Number(row.bavail)*Number(row.bsize);return Number.isFinite(free)&&free>=0?free:undefined;}catch{return undefined;}},
  volumeDevice:path=>{try{const device=Number(statSync(path).dev);return Number.isSafeInteger(device)&&device>0?device:undefined;}catch{return undefined;}},
  allocatedBytes:allocated,
  candidates:async(root,abort)=>{
   const rows:ImageCompactionCandidateV1[]=[];let left=P.entryBudget;
   const walk=(directory:string,depth:number)=>{
    let entries;try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
    for(const entry of entries){
     abort?.throwIfAborted();
     if(left--<=0||entry.isSymbolicLink())continue;
     const path=join(directory,entry.name);
     if(named(entry.name)){try{rows.push({image:path,allocatedBytes:entry.isDirectory()?directoryBytes(path):allocated(path),usedBytes:undefined});}catch(error){if(abort?.aborted)throw error;}continue;}
     if(entry.isDirectory()&&depth<P.maximumDepth&&!P.skipNames.includes(entry.name))walk(path,depth+1);
    }
   };
   const directoryBytes=(directory:string):number=>readdirSync(directory,{withFileTypes:true}).reduce((sum,entry)=>{abort?.throwIfAborted();return sum+(entry.isDirectory()?directoryBytes(join(directory,entry.name)):allocated(join(directory,entry.name)));},0);
   for(const name of P.roots)walk(join(root,name),0);
   return rows;
  },
  run:(program,arguments_,abort)=>new Promise(done=>{
   try{const child=spawn(program,[...arguments_],{stdio:"ignore",windowsHide:true,timeout:P.commandMilliseconds,killSignal:"SIGKILL",...abort===undefined?{}:{signal:abort}});child.on("error",()=>done(false));child.on("close",code=>done(code===0));}catch{done(false);}
  }),
 });
}
