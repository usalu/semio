import {appendFileSync,existsSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {DISK_RESERVATION_POLICY_V1,diskTargetKeyV1,openDiskReservationV1,readDiskGrowthHistoryV1,watchDiskReservationV1,type DiskReservationV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {bindCatalogV1,handleTextV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {isRepoErrorV1,repoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import type {CasPartitionV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../../🧹️disk-watermark/🟦️.ts";
import policyDocument from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The authored policy of the booking: whether a build waits for the builds before it or only says that it would have, whether a certain shortage warns or refuses, how many measured runs make it certain, the longest wait and the record of the verdicts. @see ./🧬️schema/🔣️.json */
export type DiskBookingPolicyV1=Readonly<{version:1;waiting:"warn"|"wait";refusal:"warn"|"refuse";minimumSamples:number;maximumWaitMilliseconds:number;keepFreeBytes:number;consumerMilliseconds:number;recordFile:string;recordKeep:number}>;
export const DISK_BOOKING_POLICY_V1:DiskBookingPolicyV1=policyDocument as DiskBookingPolicyV1;
const PROTOCOL=schema.definitions.Protocol.const,MESSAGES=bindCatalogV1("disk-booking",schema.definitions.Messages.const);

/** 🚦️ Whether a build may start as far as the disk goes: the builds before it can still take what they booked and the volume keeps its hard watermark after this one too. A build without others before it is left to the disk admission, and one that already holds memory never waits, because a build before it may be waiting for that memory. Pure and language-agnostic.
 * @see ./🧪️tests/🔣️.json */
export const diskBookingStartsV1=(input:Readonly<{freeBytes:number;hardBytes:number;needBytes:number;aheadBytes:number;holdsCapacity:boolean}>):boolean=>input.holdsCapacity||input.aheadBytes===0||input.freeBytes-input.aheadBytes>=input.hardBytes+input.needBytes;

/** ⚖️ What the free space means for one build. Only the smallest growth among enough measured successful runs of exactly this build is certain, because the ledger cannot tell a warm run from a cold one, and only a certain need refuses; an estimate that does not fit warns. Pure and language-agnostic.
 * @see ./🧪️tests/🔣️verdicts.json */
export function diskBookingVerdictV1(input:Readonly<{freeBytes:number;keepFreeBytes:number;samples:readonly number[];guessBytes:number;minimumSamples:number}>):Readonly<{verdict:"admit"|"warn"|"refuse";needBytes:number}>{
 const certain=input.samples.length>=input.minimumSamples?Math.min(...input.samples):undefined,short=(need:number)=>input.freeBytes-need<input.keepFreeBytes;
 if(certain!==undefined&&short(certain))return Object.freeze({verdict:"refuse",needBytes:certain});
 return Object.freeze({verdict:short(input.guessBytes)?"warn":"admit",needBytes:input.guessBytes});
}

/** 🎟️ The booked disk need of one build: the bytes it is expected to write, the environment its nested commands share the booking through, the wait for the builds before it, the verdict on the free space, its start and its release, which teaches the ledger when the build succeeded. */
export type DiskBookingV1=Readonly<{needBytes:number;environment:Readonly<Record<string,string>>;wait():Promise<void>;judge():Promise<void>;start():void;release(succeeded:boolean):void}>;

/** 🔌️ What a booking is made of: the build, the ledger directory, the measurement of its volume, the hard watermark and what can be freed on the machine. */
export type DiskBookingInputV1=Readonly<{environment:Readonly<Record<string,string|undefined>>;capacityDirectory:string;workspace:string;operation:string;configuration:string;args:readonly string[];targets:readonly string[];expectedBytes:number;measure():CasPartitionV1|undefined;hardBytes(partition:CasPartitionV1):number;consumers(signal:AbortSignal):Promise<string>;policy?:DiskBookingPolicyV1;sleep(milliseconds:number,signal?:AbortSignal):Promise<void>;now():number;write(line:string):void;language:"en"|"de";signal?:AbortSignal}>;

/** 🎯️ The identity a need is measured under: the target of the ledger with the resolved build configuration beside its checkout, the one part that a sibling key keeps too, so that a release build never lends its growth to a prototype one. */
export const diskBookingKeyV1=(input:Pick<DiskBookingInputV1,"operation"|"configuration"|"args"|"targets"|"workspace">):string=>diskTargetKeyV1({operation:input.operation,args:input.args,targets:input.targets,workspace:input.workspace+"#"+input.configuration});

/** 🔎️ Requires the row a build has just entered; the ledger swallows a failed write, so the same write is made once more to learn why. */
function requireLedgerRowV1(directory:string,id:string):void{
 if(existsSync(join(directory,id+".json")))return;
 const probe=join(directory,id+".probe");
 mkdirSync(directory,{recursive:true});
 try{writeFileSync(probe,"{}");}finally{rmSync(probe,{force:true});}
 throw Error("EIO");
}

/** 🗣️ Says once, in the language of the build, why its disk need is not booked; the build itself goes on. */
export function sayUnbookedV1(input:Pick<DiskBookingInputV1,"write"|"language">,error:unknown):void{
 const reason=String((error as NodeJS.ErrnoException)?.code??(error as Error)?.message??error).split("\n",1)[0]!.slice(0,120);
 try{input.write(handleTextV1(MESSAGES,"unbooked",input.language,{reason}));}catch{}
}

/** 🛟️ Books the disk need of a heavy build so that no fault of the booking reaches the build: a ledger that is damaged, not writable or full, and any other error, books nothing, is said in one line and lets the build go on. Only a cancelled build and the refusal the policy asks for end it.
 * @see ./🧪️tests/🟦️.ts */
export function bookBuildDiskV1(input:DiskBookingInputV1):DiskBookingV1|undefined{
 let said=false;const unbooked=(error:unknown):void=>{if(!said){said=true;sayUnbookedV1(input,error);}};
 let booking:DiskBookingV1|undefined;
 try{booking=openBookingV1(input);}catch(error){unbooked(error);return undefined;}
 if(booking===undefined)return undefined;
 const open=booking,keep=(work:()=>void):void=>{try{work();}catch(error){unbooked(error);}},settle=async(work:()=>Promise<void>):Promise<void>=>{try{await work();}catch(error){if(input.signal?.aborted===true||isRepoErrorV1(error))throw error;unbooked(error);}};
 return Object.freeze({needBytes:open.needBytes,environment:open.environment,wait:()=>settle(()=>open.wait()),judge:()=>settle(()=>open.judge()),start:()=>{keep(()=>{open.start();});},release:(succeeded:boolean)=>{keep(()=>{open.release(succeeded);});}});
}

/** 🎟️ Enters the disk need of a heavy build in the ledger of its host volume before it waits for memory: what builds of the same target grew the volume by, never less than `expectedBytes`; a need named by the environment is taken as it is and teaches nothing. A nested build shares the booking of the build around it. Without a measurable volume there is nothing to book.
 * @see ./🧬️schema/🔣️.json */
function openBookingV1(input:DiskBookingInputV1):DiskBookingV1|undefined{
 const partition=input.measure();
 if(partition===undefined)return undefined;
 const used=()=>{const facts=input.measure();return facts?.partition===partition.partition?facts.totalBytes-facts.freeBytes:undefined;};
 const named=input.environment[PROTOCOL.expectedEnvironment]!==undefined,held=input.environment[PROTOCOL.environment],holdsCapacity=input.environment[PROTOCOL.grantEnvironment]!==undefined;
 const policy=input.policy??DISK_BOOKING_POLICY_V1,key=diskBookingKeyV1(input);
 const reservation:DiskReservationV1=openDiskReservationV1(input.capacityDirectory,{operation:input.operation,image:partition.partition,...named?{}:{key},...held===undefined?{}:{held},expectedBytes:input.expectedBytes,imageCapacityBytes:partition.totalBytes,usedBytes:partition.totalBytes-partition.freeBytes,nowMs:input.now(),clock:input.now});
 if(!reservation.nested){requireLedgerRowV1(join(input.capacityDirectory,DISK_RESERVATION_POLICY_V1.directory),reservation.row.id);reservation.raise(input.expectedBytes);}
 const needBytes=reservation.nested?input.expectedBytes:reservation.row.projectedBytes,rules=DISK_WATERMARK_POLICY_V1.admission;
 let stop:(()=>void)|undefined,judged:Readonly<{verdict:"wait"|"warn"|"refuse";needBytes:number;samples:number;freeBytes:number}>|undefined;
 const record=(succeeded:boolean,grownBytes?:number)=>{
  if(judged===undefined)return;
  try{
   const directory=join(input.capacityDirectory,DISK_RESERVATION_POLICY_V1.directory),file=join(directory,policy.recordFile);mkdirSync(directory,{recursive:true});
   appendFileSync(file,JSON.stringify({version:1,atMs:input.now(),key,mode:policy.refusal,...judged,succeeded,...grownBytes===undefined?{}:{grownBytes}})+"\n");
   const lines=readFileSync(file,"utf8").trimEnd().split("\n");
   if(lines.length>policy.recordKeep*2){const next=`${file}.${process.pid}.tmp`;writeFileSync(next,lines.slice(-policy.recordKeep).join("\n")+"\n");renameSync(next,file);}
  }catch{}
 };
 return Object.freeze({needBytes,environment:Object.freeze({[PROTOCOL.environment]:reservation.row.id}),
  async wait(){
   if(reservation.nested||holdsCapacity)return;
   const began=input.now();let said=Number.NEGATIVE_INFINITY;
   for(;;){
    input.signal?.throwIfAborted();
    const facts=input.measure();
    if(facts===undefined||facts.partition!==partition.partition)return;
    const hardBytes=input.hardBytes(facts),nowMs=input.now(),ahead=reservation.ahead(facts.totalBytes-facts.freeBytes,{freeBytes:facts.freeBytes,hardBytes,nowMs});
    if(diskBookingStartsV1({freeBytes:facts.freeBytes,hardBytes,needBytes,aheadBytes:ahead.aheadBytes,holdsCapacity})){
     if(said!==Number.NEGATIVE_INFINITY)input.write(handleTextV1(MESSAGES,"waited",input.language,{free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition}));
     return;
    }
    if(policy.waiting==="warn"){
     judged={verdict:"wait",needBytes,samples:readDiskGrowthHistoryV1(input.capacityDirectory,key).length,freeBytes:facts.freeBytes};
     input.write(handleTextV1(MESSAGES,"wouldWait",input.language,{free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition,rows:ahead.rows,ahead:formatDiskBytesV1(ahead.aheadBytes),need:formatDiskBytesV1(needBytes),hard:formatDiskBytesV1(hardBytes)}));
     return;
    }
    if(nowMs-began>=policy.maximumWaitMilliseconds){input.write(handleTextV1(MESSAGES,"waitedMaximum",input.language,{seconds:Math.round((nowMs-began)/1000),free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition}));return;}
    if(nowMs-said>=rules.progressMilliseconds){said=nowMs;input.write(handleTextV1(MESSAGES,"waiting",input.language,{free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition,rows:ahead.rows,ahead:formatDiskBytesV1(ahead.aheadBytes),need:formatDiskBytesV1(needBytes),hard:formatDiskBytesV1(hardBytes),seconds:Math.round((nowMs-began)/1000)}));}
    await input.sleep(rules.pollMilliseconds,input.signal);
   }
  },
  async judge(){
   if(reservation.nested||holdsCapacity||named)return;
   const facts=input.measure();
   if(facts===undefined||facts.partition!==partition.partition)return;
   const samples=readDiskGrowthHistoryV1(input.capacityDirectory,key),found=diskBookingVerdictV1({freeBytes:facts.freeBytes,keepFreeBytes:policy.keepFreeBytes,samples,guessBytes:needBytes,minimumSamples:policy.minimumSamples});
   if(found.verdict==="admit")return;
   judged={verdict:found.verdict,needBytes:found.needBytes,samples:samples.length,freeBytes:facts.freeBytes};
   const bound=AbortSignal.timeout(policy.consumerMilliseconds),consumers=await Promise.race([input.consumers(input.signal===undefined?bound:AbortSignal.any([bound,input.signal])).catch(()=>"-"),new Promise<string>(accept=>{bound.addEventListener("abort",()=>{accept("-");},{once:true});})]);
   input.signal?.throwIfAborted();
   const values={need:formatDiskBytesV1(found.needBytes),free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition,samples:samples.length,consumers:consumers||"-"},certain={...values,keep:formatDiskBytesV1(policy.keepFreeBytes),variable:PROTOCOL.expectedEnvironment};
   if(found.verdict==="refuse"&&policy.refusal==="refuse"){record(false);throw repoErrorV1(MESSAGES,"refused","refused",certain);}
   input.write(found.verdict==="refuse"?handleTextV1(MESSAGES,"wouldRefuse",input.language,certain):handleTextV1(MESSAGES,"guess",input.language,values));
  },
  start(){if(stop!==undefined||reservation.nested)return;reservation.start(used());stop=watchDiskReservationV1(reservation,{used});},
  release(succeeded){
   stop?.();
   if(reservation.nested||stop===undefined)return reservation.release(undefined,0);
   const end=used();reservation.observe(end);const grownBytes=reservation.row.observedBytes??0;
   reservation.release(end,succeeded?Math.max(1,grownBytes):0);record(succeeded,grownBytes);
  },
 });
}
