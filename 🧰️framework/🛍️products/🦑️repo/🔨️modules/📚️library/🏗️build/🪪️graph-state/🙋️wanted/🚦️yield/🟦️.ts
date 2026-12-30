import{createHash}from"node:crypto";
import{mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

/** 🚦️ When a background refresh gives way: the schema file is the single source.
 * @see ../🧬️schema/🔣️.json */
export const refreshYieldPolicyV1=Object.freeze({...schema.definitions.Server.const.refreshYield});
export type RefreshYieldPolicyV1=typeof refreshYieldPolicyV1;
export type RefreshYieldReasonV1="landing"|"interactive"|"asked";

/** 📁️ Where waiting landings announce themselves, beneath the graph server directory of the checkout. */
export function landingReadyDirectoryV1(root:string):string{return join(machinePathV1(root,".cache","f","graph-server"),"landing-ready");}

/** 📣️ A verified landing says it waits for a graph read until `expiresMs` (`LandingReady` of the schema). Never throws: a landing does not depend on the notice. */
export function announceLandingReadyV1(directory:string,pid:number,expiresMs:number):void{
 const file=join(directory,pid+".json"),temporary=file+".tmp";
 try{mkdirSync(directory,{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,pid,expiresMs}));renameSync(temporary,file);}catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 🧹️ Takes the announcement of this landing back once it applied. */
export function withdrawLandingReadyV1(directory:string,pid:number):void{try{rmSync(join(directory,pid+".json"),{force:true});}catch{}}

/** 👀️ Whether any landing still waits: one unexpired announcement. Expired and unreadable files are ignored. */
export function landingReadyV1(directory:string,nowMs:number):boolean{
 let names:readonly string[];
 try{names=readdirSync(directory);}catch{return false;}
 return names.some(name=>{
  if(!name.endsWith(".json"))return false;
  try{const row=JSON.parse(readFileSync(join(directory,name),"utf8")) as{version?:unknown;expiresMs?:unknown};return row.version===1&&typeof row.expiresMs==="number"&&row.expiresMs>nowMs;}catch{return false;}
 });
}

/** ⏳️ How long the oldest interactive request has waited at the capacity gate; elastic and quiet requests are the workers of builds and do not count. */
export function interactiveWaitingMillisecondsV1(waiters:readonly Readonly<{arrivedAtMs:number;request:Readonly<{priority:string;elastic?:boolean;quiet?:boolean}>}>[],nowMs:number):number{
 return waiters.reduce((most,row)=>row.request.priority==="interactive"&&row.request.elastic!==true&&row.request.quiet!==true?Math.max(most,nowMs-row.arrivedAtMs):most,0);
}

/** 🧘️ Why a refresh that has run `ranMilliseconds` gives way now, if it does: a ready landing at once; an interactive request after it waited `interactiveWaitMilliseconds` and the refresh ran `interactiveRunMinimumMilliseconds`, so a busy host still gets a read through. */
export function refreshYieldV1(input:Readonly<{landing:boolean;interactiveWaitingMilliseconds:number;ranMilliseconds:number}>,policy:RefreshYieldPolicyV1=refreshYieldPolicyV1):RefreshYieldReasonV1|undefined{
 if(input.landing)return"landing";
 return input.interactiveWaitingMilliseconds>=policy.interactiveWaitMilliseconds&&input.ranMilliseconds>=policy.interactiveRunMinimumMilliseconds?"interactive":undefined;
}

/** ⏱️ The time a refresh has worked, as {@link refreshYieldV1} counts it: from the beginning of its graph part, because the preparation before it is lost with every stop; a preparation counts only beyond `preparationMaximumMilliseconds` from the moment the read got its memory, and a read that still waits for memory holds nothing and has not worked. */
export function refreshRanMillisecondsV1(input:Readonly<{preparingMs:number|undefined;graphBeganMs:number|undefined;nowMs:number}>,policy:RefreshYieldPolicyV1=refreshYieldPolicyV1):number{
 const from=input.graphBeganMs??(input.preparingMs===undefined?undefined:input.preparingMs+policy.preparationMaximumMilliseconds);
 return from===undefined?0:Math.max(0,input.nowMs-from);
}

/** 🔑️ The digest of what decides how a refresh ends: the code of the read, its declared limits and the files of `refreshInputFiles` (a missing file counts as missing). */
export function refreshInputsV1(root:string,codeDigest:string,policy:Readonly<{inferStallMilliseconds:number;refreshMaximumMilliseconds:number;refreshInputFiles:readonly string[]}>=schema.definitions.Server.const):string{
 const files=policy.refreshInputFiles.map(name=>{try{return[name,createHash("sha256").update(readFileSync(join(root,name))).digest("hex")];}catch{return[name,null];}});
 return createHash("sha256").update(JSON.stringify([codeDigest,policy.inferStallMilliseconds,policy.refreshMaximumMilliseconds,files])).digest("hex");
}
