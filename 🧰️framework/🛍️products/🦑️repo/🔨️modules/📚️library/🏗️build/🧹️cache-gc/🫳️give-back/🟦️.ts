import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,statfsSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryCacheBudgetV1,type RepositoryCachePartitionIdV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {repositoryPartitionReclaimRuleV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/♻️reclaim/🟦️.ts";
import {acquireResourceLease,ResourceLeaseTimeoutErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readLeaseQueuesV1,readLeaseReportV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/💽️disk/🟦️.ts";
import {NATIVE_IMAGE_KICK_V1,createNativeImageKickPortV1,kickNativeImageV1,nativeImageKickBackoffUntilV1,type NativeImageKickPortV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts";
import {nativeImageVolumeUsedBytesSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/📏️usage/🟦️.ts";
import {nativeImageRootV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {requireNativeStorageRootCapabilityV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";
import {nativeImageReclaimDueV1,type NativeImageReclaimRuleV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🧰️support/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🖼️ One partition whose image may give blocks back, with its directory. */
export type GiveBackImageV1=Readonly<{partition:string;directory:string}>;
/** 📏️ The measured numbers of one image file; `inside` is absent while the image is not mounted or its used bytes cannot be read. */
export type GiveBackFactsV1=Readonly<{allocatedBytes:number;mounted:boolean;inside?:Readonly<{capacityBytes:number;usedBytes:number;hostFreeBytes:number}>}>;
/** 📋️ One candidate of the choice; `facts` is absent for a partition without an image file. */
export type GiveBackRowV1=Readonly<{partition:string;facts?:GiveBackFactsV1;backedOff:boolean}>;
/** 🚦️ Why one image gives blocks back or does not. */
export type GiveBackVerdictV1=keyof typeof schema.definitions.Verdicts.const;
/** 🔌️ What the step needs from the machine, replaceable by a fixture; `lease` answers `undefined` when the image is busy. */
export type GiveBackPortsV1=Readonly<{platform:string;images():readonly GiveBackImageV1[];measure(image:GiveBackImageV1):GiveBackFactsV1|undefined;backedOffUntil(image:GiveBackImageV1):number;failures(image:GiveBackImageV1):number;backOff(image:GiveBackImageV1,until:number,failures:number):void;now():number;lease(image:GiveBackImageV1,signal:AbortSignal):Promise<(()=>void)|undefined>;waiting(image:GiveBackImageV1):boolean;port(image:GiveBackImageV1,signal:AbortSignal):NativeImageKickPortV1|null;sleep?(milliseconds:number):Promise<void>}>;
type OptionsV1=Readonly<{signal:AbortSignal;dryRun:boolean;progress?(partition:string,done:number,total:number):void}>;

const filled=(text:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string>>):readonly string[]=>[text.en,text.de].map(line=>line.replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??""));
/** 🗣️ One line of the step in English and German. */
export function giveBackLineV1(key:keyof typeof schema.definitions.Messages.const,values:Readonly<Record<string,string>>={}):string{return filled(schema.definitions.Messages.const[key],values).join(" / ");}

/** 🚦️ The verdict of one image under the reclaim rule and the limits of the kick: a slack that is a worthwhile share of the file, enough free space inside for its canary, a container it can reach and no running back-off. Pure; the Python oracle agrees. */
export function giveBackVerdictV1(rule:NativeImageReclaimRuleV1,row:GiveBackRowV1):GiveBackVerdictV1{
 const facts=row.facts,inside=facts?.inside;
 if(!facts?.mounted)return"unmounted";
 if(!inside)return"unmeasured";
 if(!nativeImageReclaimDueV1(rule,facts.allocatedBytes,inside.usedBytes,inside.hostFreeBytes))return"nothing";
 if((facts.allocatedBytes-inside.usedBytes)*100<facts.allocatedBytes*schema.definitions.Rule.const.minimumSlackPercent)return"small";
 if(inside.hostFreeBytes<schema.definitions.Rule.const.minimumHostFreeBytes)return"host-low";
 if(inside.capacityBytes>NATIVE_IMAGE_KICK_V1.maximumEffectiveContainerBytes)return"oversize";
 if(inside.capacityBytes-inside.usedBytes<schema.definitions.Rule.const.minimumInsideFreeBytes)return"full";
 return row.backedOff?"backed-off":"due";
}

/** ⏳️ How long an image is left alone after its `failures`-th kick without effect in a row: every such kick can leave its test file on the host, so the wait grows. */
export function giveBackHoursV1(failures:number):number{const hours=schema.definitions.Rule.const.backOffHours;return hours[Math.min(Math.max(failures,1),hours.length)-1]!;}

/** ⚖️ What one kick teaches: `ineffective` when its test file did not come back, `meagre` when it gave back less of the slack it started with than the declared share, so what is left is not what a kick can free, else `reset`. Pure; the Python oracle agrees. */
export function giveBackKickV1(kick:Readonly<{effective:boolean;slackBytes:number;givenBytes:number}>):"reset"|"meagre"|"ineffective"{
 if(!kick.effective)return"ineffective";
 return kick.givenBytes*100<kick.slackBytes*schema.definitions.Rule.const.meagreReturnPercent?"meagre":"reset";
}

/** 🧮️ The one image of this run: the largest slack among the due ones. */
export function giveBackChoiceV1(rule:NativeImageReclaimRuleV1,rows:readonly GiveBackRowV1[]):string|undefined{
 const slack=(row:GiveBackRowV1)=>row.facts!.allocatedBytes-row.facts!.inside!.usedBytes;
 return rows.filter(row=>giveBackVerdictV1(rule,row)==="due").sort((left,right)=>slack(right)-slack(left)||(left.partition<right.partition?-1:1))[0]?.partition;
}

/** 🔎️ The measurement of one image as one bilingual line: blocks of the file, bytes used inside, slack and verdict. */
export function giveBackMeasureLineV1(rule:NativeImageReclaimRuleV1,row:GiveBackRowV1,chosen:string|undefined):string{
 const facts=row.facts!,used=facts.inside?.usedBytes,verdict=giveBackVerdictV1(rule,row),text=schema.definitions.Verdicts.const[verdict==="due"&&row.partition!==chosen?"waits":verdict];
 const [en,de]=filled(text,{minimum:formatDiskBytesV1(schema.definitions.Rule.const.minimumHostFreeBytes),percent:String(schema.definitions.Rule.const.minimumSlackPercent)}),size=formatDiskBytesV1(facts.allocatedBytes);
 const values={partition:row.partition,size,used:used===undefined?"?":formatDiskBytesV1(used),slack:used===undefined?"?":formatDiskBytesV1(Math.max(0,facts.allocatedBytes-used))};
 const lines=filled(schema.definitions.Messages.const.measured,values);
 return lines[0]+": "+en+" / "+lines[1]+": "+de;
}

const imageResource=(image:GiveBackImageV1)=>"native-fixed-image:"+image.directory;
const sized=(bytes:number|undefined)=>bytes===undefined?"?":formatDiskBytesV1(bytes);
/** 🤝️ Ends a kick between two of its steps because someone waits for the image. */
class GiveBackYieldV1 extends Error{}

/** 📊️ File blocks, used inside and free on the host before and after one kick, as one bilingual line. */
export function giveBackChangeLineV1(partition:string,before:GiveBackFactsV1,after:GiveBackFactsV1|undefined):string{
 return giveBackLineV1("change",{partition,fileBefore:sized(before.allocatedBytes),fileAfter:sized(after?.allocatedBytes),usedBefore:sized(before.inside?.usedBytes),usedAfter:sized(after?.inside?.usedBytes),freeBefore:sized(before.inside?.hostFreeBytes),freeAfter:sized(after?.inside?.hostFreeBytes),given:sized(after&&Math.max(0,before.allocatedBytes-after.allocatedBytes))});
}

/** 🏭️ The real machine. Every command and lease runs under the plain cancellation signal and never under an issued loan of the invocation, so a busy image or a refused command stays a line and cannot fail the run. */
export function realGiveBackPortsV1(root:string):GiveBackPortsV1{
 const stamps=join(tmpdir(),"semio-kick-backoff"),stamp=(image:GiveBackImageV1)=>join(stamps,createHash("sha256").update(image.directory).digest("hex").slice(0,16)+".json");
 const backing=(image:GiveBackImageV1)=>join(image.directory,"fixed.dmg"),output={maximumBytes:1048576,maximumLines:32768};
 return{
  platform:process.platform,
  images:()=>{const partitions=repositoryCacheBudgetV1(root).partitions;return schema.definitions.Rule.const.partitions.flatMap(partition=>{const row=partitions[partition as RepositoryCachePartitionIdV1];return row===undefined?[]:[{partition,directory:row.directory}];});},
  measure:image=>{
   let allocatedBytes:number;
   try{const file=lstatSync(backing(image));if(!file.isFile())return undefined;allocatedBytes=file.blocks*512;}catch{return undefined;}
   try{
    const mountPoint=nativeImageRootV1(image.directory);
    if(lstatSync(mountPoint).dev===lstatSync(image.directory).dev)return{allocatedBytes,mounted:false};
    const volume=statfsSync(mountPoint),host=statfsSync(image.directory),usedBytes=nativeImageVolumeUsedBytesSyncV1(mountPoint,volume);
    return{allocatedBytes,mounted:true,...usedBytes===undefined?{}:{inside:{capacityBytes:volume.blocks*volume.bsize,usedBytes,hostFreeBytes:host.bavail*host.bsize}}};
   }catch{return{allocatedBytes,mounted:false};}
  },
  backedOffUntil:image=>{try{return Number((JSON.parse(readFileSync(stamp(image),"utf8")) as {until:number}).until)||0;}catch{return 0;}},
  failures:image=>{try{return Number((JSON.parse(readFileSync(stamp(image),"utf8")) as {failures:number}).failures)||0;}catch{return 0;}},
  backOff:(image,until,failures)=>{try{mkdirSync(stamps,{recursive:true});writeFileSync(stamp(image),JSON.stringify({until,failures}));}catch{}},
  now:Date.now,
  lease:async(image,signal)=>{
   const directory=repositoryLeaseDirectoryV1(root),held:{release():void}[]=[],release=()=>{for(const lease of held.splice(0).reverse())lease.release();};
   try{
    for(const[resource,mode]of[[imageResource(image),"shared"],["native-image-kick:"+image.directory,"exclusive"]] as const)held.push(await acquireResourceLease({directory,resource,mode,signal,timeoutMs:0}));
    return release;
   }catch(error){release();signal.throwIfAborted();if(error instanceof ResourceLeaseTimeoutErrorV1)return undefined;throw error;}
  },
  waiting:image=>{
   const directory=repositoryLeaseDirectoryV1(root),hash=createHash("sha256").update(imageResource(image)).digest("hex"),writer=(row:Readonly<{hash:string;mode:string}>)=>row.hash===hash&&row.mode==="exclusive";
   return readLeaseQueuesV1(directory).some(writer)||readLeaseReportV1(directory,process.env,Date.now(),0).waiters.some(writer);
  },
  port:(image,signal)=>{
   requireNativeStorageRootCapabilityV1(image.directory,"compact");
   const run=(program:string,args:readonly string[],bounded?:AbortSignal)=>captureOwnedCommandV1(program,args,image.directory,{...bounded===undefined?{}:{signal:bounded},output});
   return createNativeImageKickPortV1(process.platform,{image:backing(image),mountPoint:nativeImageRootV1(image.directory),run,cleanupRun:run,signal});
  },
 };
}

/** 🫳️ Says for every partition image what its file takes and what is used inside, then gives the freed blocks of the one with the largest due slack back to the host while its users keep working: the online kick under a nonwaiting shared image lease, never a detach and never a retirement. It does not start on a host below the declared minimum and ends between two steps, its own volume removed, as soon as someone waits for the exclusive lease of the image. Answers bilingual lines; only cancellation throws.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export async function giveImageSpaceBackV1(root:string,options:OptionsV1,ports:GiveBackPortsV1=realGiveBackPortsV1(root)):Promise<string>{
 const {signal}=options;signal.throwIfAborted();
 if(ports.platform!=="darwin")return giveBackLineV1("platform");
 const lines:string[]=[],answer=(...more:string[])=>[...lines,...more].join("\n");
 let partition="?",release:(()=>void)|undefined,chosen:GiveBackImageV1|undefined;
 try{
  const rule=repositoryPartitionReclaimRuleV1("dependencies"),images=ports.images();
  const rows=images.map(image=>{signal.throwIfAborted();return{partition:image.partition,facts:ports.measure(image),backedOff:ports.backedOffUntil(image)>ports.now()};});
  const choice=giveBackChoiceV1(rule,rows);
  for(const row of rows)if(row.facts)lines.push(giveBackMeasureLineV1(rule,row,choice));
  if(!lines.length)return giveBackLineV1("absent");
  chosen=images.find(image=>image.partition===choice);
  if(!chosen)return answer();
  const image=chosen;partition=image.partition;
  if(options.dryRun)return answer(giveBackLineV1("would",{partition}));
  if(ports.waiting(image))return answer(giveBackLineV1("waited",{partition}));
  release=await ports.lease(image,signal);
  if(!release)return answer(giveBackLineV1("busy",{partition}));
  if(ports.waiting(image))return answer(giveBackLineV1("waited",{partition}));
  const before=ports.measure(image);
  if(!before?.mounted||!before.inside)return answer(giveBackLineV1("gone",{partition}));
  if(before.inside.hostFreeBytes<schema.definitions.Rule.const.minimumHostFreeBytes)return answer(giveBackLineV1("host",{partition,free:sized(before.inside.hostFreeBytes),minimum:sized(schema.definitions.Rule.const.minimumHostFreeBytes)}));
  const port=ports.port(image,signal);
  if(!port)return answer(giveBackLineV1("gone",{partition}));
  let removed=false;
  const own:NativeImageKickPortV1={...port,dispose:async()=>{await port.dispose();removed=true;}};
  const check=()=>{signal.throwIfAborted();if(!removed&&ports.waiting(image))throw new GiveBackYieldV1();};
  try{
   const outcome=await kickNativeImageV1(own,{check,...ports.sleep?{sleep:ports.sleep}:{},...options.progress?{progress:(done:number,total:number)=>options.progress!(image.partition,done,total)}:{}});
   const after=ports.measure(image),change=giveBackChangeLineV1(partition,before,after);
   const slackBytes=Math.max(0,before.allocatedBytes-before.inside.usedBytes),givenBytes=after?Math.max(0,before.allocatedBytes-after.allocatedBytes):0;
   const taught=giveBackKickV1({effective:outcome.effective,slackBytes,givenBytes});
   if(taught==="reset"){if(ports.failures(image))ports.backOff(image,0,0);return answer(change);}
   const failures=ports.failures(image)+1,hours=giveBackHoursV1(failures);
   ports.backOff(image,ports.now()+hours*3600000,failures);
   return answer(change,giveBackLineV1(taught,{partition,hours:String(hours),given:sized(givenBytes),slack:sized(slackBytes)}));
  }catch(error){
   if(!(error instanceof GiveBackYieldV1))throw error;
   return answer(giveBackLineV1("yielded",{partition}),giveBackChangeLineV1(partition,before,ports.measure(image)));
  }
 }catch(error){
  signal.throwIfAborted();
  if(chosen)ports.backOff(chosen,nativeImageKickBackoffUntilV1(ports.now()),ports.failures(chosen));
  return answer(giveBackLineV1("failed",{partition,message:String((error as Error)?.message??error).split("\n")[0]!.slice(0,300)}));
 }finally{
  try{release?.();}catch{}
 }
}

/** 🧹️ The step as the clean-up runs it: writes the lines and never fails the run; only cancellation throws. */
export async function reportImageSpaceBackV1(root:string,options:OptionsV1,write:(line:string)=>void,ports?:GiveBackPortsV1):Promise<void>{
 try{write(await giveImageSpaceBackV1(root,options,ports));}
 catch(error){
  options.signal.throwIfAborted();
  write(giveBackLineV1("failed",{partition:"?",message:String((error as Error)?.message??error).split("\n")[0]!.slice(0,300)}));
 }
}
