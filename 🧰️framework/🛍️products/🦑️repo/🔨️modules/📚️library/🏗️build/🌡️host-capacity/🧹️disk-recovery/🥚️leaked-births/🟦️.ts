import {chmodSync,lstatSync,readdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {repositoryPartitionRowDirectoryV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🏠️short-root.ts";
import budgetPolicy from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {realOrphanImagePortsV1,type OrphanImageAttachV1,type OrphanImagePortsV1} from "../../../🧹️cache-gc/🧟️orphan-images/🟦️.ts";
import type{HolderAnswerV1}from"../../../../../../../../🔨️modules/🏃️process/🔎️holder-census/🟦️.ts";
import {diskTextV1,type DiskLanguageV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const LEAKED_BIRTH_POLICY_V1=schema.policy;
const P=LEAKED_BIRTH_POLICY_V1;

/** 🏚️ The layouts no version writes any more, as declared by the schema: the cache ledger law accepts their names as to be reclaimed and never written.
 * @see ./🧬️schema/🔣️.json */
export const OBSOLETE_LAYOUTS_V1=P.obsolete;
type ScopeV1=Readonly<{id:string;directory:string;pattern:string;entries:readonly string[]}>;
const SCOPES:readonly ScopeV1[]=[...P.scopes,...P.obsolete.filter(row=>row.reclaim==="image-sweep").map(row=>({id:row.id,directory:row.directory,pattern:row.pattern!,entries:row.entries!}))];

/** 🥚️ What is known about one candidate directory: its name and kind fit a leak, it is a declared partition, it holds only known entries, its backing is a declared partition's backing, whether it is attached or mounted (`null` = unreadable), whether a device was found for it, the processes holding a file of it (`null` = unreadable) and the time its newest entry was unchanged. */
export type LeakedBirthFactsV1=Readonly<{shape:boolean;declared:boolean;entries:"known"|"foreign";claimed:boolean;attached:boolean|null;device:boolean;holders:HolderAnswerV1["kind"];idleMs:number}>;
export type LeakedBirthReasonV1="not-a-leak-shape"|"declared"|"foreign-entry"|"claimed"|"attach-unknown"|"no-device"|"holders-unknown"|"held"|"young"|"owner-gone"|"attached-owner-gone";
export type LeakedBirthVerdictV1=Readonly<{action:"remove"|"keep";reason:LeakedBirthReasonV1}>;

/** ⚖️ The decision table, first matching row wins: a name or kind that is no leak, a declared partition, a foreign entry, the backing of a declared partition, an unreadable attach table, an attached image without a device, unreadable holders, a live opener, a directory written within the idle time; otherwise the owner is provably gone and it is removed (`attached-` when it is detached first). Pure; the Python model of the tests agrees.
 * @see ./🧪️tests/🟦️.ts */
export function leakedBirthVerdictV1(facts:LeakedBirthFactsV1,minimumIdleMilliseconds:number=P.minimumIdleMilliseconds):LeakedBirthVerdictV1{
 const keep=(reason:LeakedBirthReasonV1):LeakedBirthVerdictV1=>({action:"keep",reason});
 if(!facts.shape)return keep("not-a-leak-shape");
 if(facts.declared)return keep("declared");
 if(facts.entries==="foreign")return keep("foreign-entry");
 if(facts.claimed)return keep("claimed");
 if(facts.attached===null)return keep("attach-unknown");
 if(facts.attached&&!facts.device)return keep("no-device");
 if(facts.holders==="unknown")return keep("holders-unknown");
 if(facts.holders==="held")return keep("held");
 if(facts.idleMs<minimumIdleMilliseconds)return keep("young");
 return{action:"remove",reason:facts.attached?"attached-owner-gone":"owner-gone"};
}

/** 🥚️ One directory judged by the sweep: what the file system says of it before the machine is asked. */
export type LeakedBirthCandidateV1=Readonly<{scope:string;name:string;directory:string;image:string;mount:string;shape:boolean;declared:boolean;entries:"known"|"foreign";claimed:boolean;mounted:boolean;idleMs:number;bytes:number}>;
export type LeakedBirthPortsV1=Readonly<OrphanImagePortsV1&{candidates(root:string):readonly LeakedBirthCandidateV1[];remove(directory:string):Promise<void>}>;
export type LeakedBirthRowV1=Readonly<{name:string;directory:string;bytes:number;result:"removed"|"would-remove"|"kept"|"failed";reason:string}>;

/** 🥚️ Finds the candidates below the scopes of the checkout by the file system alone: a name that fits no leak is not listed; the declared partition directories of the current budget policy, the backing identity of every declared partition and the entries are read here, without following links. */
export function readLeakedBirthCandidatesV1(root:string,now:number=Date.now()):readonly LeakedBirthCandidateV1[]{
 const declared=new Set((Object.values(budgetPolicy.partitions) as readonly {directory:string;placement?:string}[]).map(row=>repositoryPartitionRowDirectoryV1(root,row))),backings=new Set<string>();
 for(const directory of declared){const row=lstatSync(join(directory,"fixed.dmg"),{throwIfNoEntry:false,bigint:true});if(row!==undefined)backings.add(row.dev+":"+row.ino);}
 const rows:LeakedBirthCandidateV1[]=[];
 for(const scope of SCOPES){
  const base=join(root,...scope.directory.split("/")),pattern=new RegExp(scope.pattern,"u");
  let names:string[]=[];try{names=readdirSync(base).sort();}catch{continue;}
  for(const name of names){
   if(!pattern.test(name))continue;
   const directory=join(base,name),row=lstatSync(directory,{throwIfNoEntry:false,bigint:true});
   if(row===undefined)continue;
   const image=join(directory,"fixed.dmg"),mount=join(directory,"m"),shape=row.isDirectory()&&!row.isSymbolicLink();
   let entries:"known"|"foreign"="known",newest=Number(row.mtimeMs),bytes=0,claimed=false,mounted=false;
   if(shape){
    try{
     for(const entry of readdirSync(directory)){
      if(!scope.entries.includes(entry))entries="foreign";
      const child=lstatSync(join(directory,entry),{bigint:true});newest=Math.max(newest,Number(child.mtimeMs));
      if(entry==="fixed.dmg"){bytes=Number(child.blocks*512n);claimed=backings.has(child.dev+":"+child.ino);}
      if(entry==="m")mounted=child.isDirectory()&&child.dev!==row.dev;
     }
    }catch{entries="foreign";}
   }
   rows.push({scope:scope.id,name,directory,image,mount,shape,declared:declared.has(directory),entries,claimed,mounted,idleMs:Math.max(0,now-newest),bytes});
  }
 }
 return Object.freeze(rows);
}

/** 🥚️ Reaps every directory whose owner is provably gone: an attached one is detached politely first (by force only while no holder appeared), a dry run only names what would go, each answer is reported in the language asked for, progress is the report of every directory, at most `maximumPerSweep` are reaped and cancellation stops between directories. Nothing declared, claimed, held, foreign or young is ever touched.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepLeakedBirthsV1(root:string,ports:LeakedBirthPortsV1,options:Readonly<{dryRun:boolean;language:DiskLanguageV1;report?(line:string):void;signal?:AbortSignal}>):Promise<readonly LeakedBirthRowV1[]>{
 const write=options.report??(()=>undefined),text=(key:string,values:Record<string,string|number>)=>diskTextV1(key,options.language,values),rows:LeakedBirthRowV1[]=[];
 const candidates=ports.candidates(root);if(candidates.length===0)return[];
 const table=await ports.attached(),attachedRows=(candidate:LeakedBirthCandidateV1):readonly OrphanImageAttachV1[]=>(table??[]).filter(row=>row.image===candidate.image||row.mounts.some(mount=>mount===candidate.mount));
 let taken=0;
 const finish=(candidate:LeakedBirthCandidateV1,result:LeakedBirthRowV1["result"],reason_:string,message?:string)=>{
  rows.push({name:candidate.name,directory:candidate.directory,bytes:candidate.bytes,result,reason:reason_});
  const reason=diskTextV1("birth.reason-"+reason_,options.language,{}),named={name:candidate.name,bytes:formatDiskBytesV1(candidate.bytes),reason};
  write(result==="failed"?text("birth.failed",{...named,message:message??""}):text(result==="removed"?"birth.removed":result==="would-remove"?"birth.would-remove":"birth.kept",named));
 };
 for(const candidate of candidates){
  options.signal?.throwIfAborted();
  const hits=attachedRows(candidate),attached=table===null?null:hits.length>0||candidate.mounted,device=hits.some(row=>row.device!==undefined);
  const base:LeakedBirthFactsV1={shape:candidate.shape,declared:candidate.declared,entries:candidate.entries,claimed:candidate.claimed,attached,device,holders:"free",idleMs:candidate.idleMs};
  let verdict=leakedBirthVerdictV1(base);
  if(verdict.action==="remove"){
   const paths=[candidate.image,...hits.flatMap(row=>row.mounts),...candidate.mounted?[candidate.mount]:[]];
   verdict=leakedBirthVerdictV1({...base,holders:(await ports.holders([...new Set(paths)])).kind});
  }
  if(verdict.action==="keep"){if(verdict.reason!=="not-a-leak-shape")finish(candidate,"kept",verdict.reason);continue;}
  if(taken>=P.maximumPerSweep){finish(candidate,"kept","limit");continue;}
  taken++;
  if(options.dryRun){finish(candidate,"would-remove",verdict.reason);continue;}
  try{
   if(attached===true){
    const hit=hits.find(row=>row.device!==undefined)!;
    if(!await ports.detach(hit.device!,false,hit.image)){
     const again=(await ports.holders([candidate.image,...hits.flatMap(row=>row.mounts)])).kind;
     if(again!=="free"){finish(candidate,"kept",again==="unknown"?"holders-unknown":"held");continue;}
     if(!await ports.detach(hit.device!,true,hit.image)){finish(candidate,"failed","detach-failed","detach");continue;}
    }
    write(text("birth.detached",{name:candidate.name,device:hit.device!}));
   }
   const after=ports.candidates(root).find(row=>row.directory===candidate.directory);
   if(after!==undefined&&(after.mounted||after.declared||after.claimed)){finish(candidate,"kept","held");continue;}
   await ports.remove(candidate.directory);
   finish(candidate,"removed",verdict.reason);
  }catch(error){finish(candidate,"failed","remove-failed",String((error as Error)?.message??error).slice(0,200));}
 }
 return Object.freeze(rows);
}

/** 🔓️ Gives the owner back every directory below `directory` that a dependency seal left without its access bits, so its entries can be removed; links are not followed.
 * @see ../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🔒️seal/🟦️.ts */
function unsealDirectoriesV1(directory:string):void{
 const mode=lstatSync(directory).mode&0o7777;
 if((mode&0o700)!==0o700)chmodSync(directory,mode|0o700);
 for(const entry of readdirSync(directory,{withFileTypes:true}))if(entry.isDirectory())unsealDirectoriesV1(join(directory,entry.name));
}

/** 🥚️ The machine as the sweep asks it: the real orphan-image ports (`hdiutil info -plist`, `lsof` without the disk image helper, `hdiutil detach`, each bounded) and the file system. */
export function realLeakedBirthPortsV1(signal?:AbortSignal):LeakedBirthPortsV1{
 const real=realOrphanImagePortsV1(signal);
 return Object.freeze({...real,candidates:root=>readLeakedBirthCandidatesV1(root),remove:async directory=>{if(process.platform!=="win32")unsealDirectoriesV1(directory);rmSync(directory,{recursive:true,force:true,maxRetries:2});}});
}
