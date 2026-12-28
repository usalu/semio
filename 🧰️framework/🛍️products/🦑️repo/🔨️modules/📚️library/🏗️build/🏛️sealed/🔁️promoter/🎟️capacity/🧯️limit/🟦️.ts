import{execFile}from"node:child_process";
import{readFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{sealedPolicyV1,writeSealedFileV1}from"../../../🟦️.ts";

/** 🧯️ The declared rules of the limit a publication keeps by itself (`promotion.ownLimit` of the sealed policy). */
export type OwnLimitRulesV1=typeof sealedPolicyV1.promotion.ownLimit;
/** 🗒️ What a machine remembers of publications that passed their limit: how many, when the last one, and what it held. */
export type PublicationStopsV1=Readonly<{version:1;stops:number;atMs:number;peakMegabytes:number}>;
/** 🚥️ How the next publication runs: as ever (`full`), one entry at a time (`segmented`), not yet (`wait`) or not unasked any more (`stopped`). */
export type PublicationRetryV1=Readonly<{action:"full"|"segmented"|"wait"|"stopped";waitMilliseconds:number}>;

/** 🧯️ The most the process tree of a publication may hold: its booked memory, at least the floor, plus the margin. Pure.
 * @see ./🧪️tests/🟦️.py */
export const publicationOwnLimitV1=(bookedMegabytes:number,rules:OwnLimitRulesV1=sealedPolicyV1.promotion.ownLimit):number=>Math.max(bookedMegabytes,rules.floorMegabytes)+rules.marginMegabytes;

/** 🔁️ Whether and how a publication starts after earlier ones passed their limit: one somebody asked for runs at once with less in parallel; an unasked one waits, twice as long after every further stop, and after `maximumStops` does not start until the stops are forgotten. Pure.
 * @see ./🧪️tests/🟦️.py */
export function publicationRetryV1(record:PublicationStopsV1|undefined,facts:Readonly<{now:number;asked:boolean}>,rules:OwnLimitRulesV1=sealedPolicyV1.promotion.ownLimit):PublicationRetryV1{
 const age=record===undefined?Infinity:facts.now-record.atMs,answer=(action:PublicationRetryV1["action"],waitMilliseconds=0)=>Object.freeze({action,waitMilliseconds});
 if(record===undefined||age>=rules.forgetMilliseconds)return answer("full");
 if(facts.asked)return answer("segmented");
 if(record.stops>=rules.maximumStops)return answer("stopped",rules.forgetMilliseconds-age);
 const wait=rules.retryAfterMilliseconds*2**(record.stops-1)-age;
 return wait>0?answer("wait",wait):answer("segmented");
}

/** 🗒️ The record after one more publication passed its limit. Pure.
 * @see ./🧪️tests/🟦️.py */
export const publicationStoppedV1=(previous:PublicationStopsV1|undefined,facts:Readonly<{now:number;peakMegabytes:number}>,rules:OwnLimitRulesV1=sealedPolicyV1.promotion.ownLimit):PublicationStopsV1=>Object.freeze({version:1,stops:previous===undefined||facts.now-previous.atMs>=rules.forgetMilliseconds?1:previous.stops+1,atMs:facts.now,peakMegabytes:facts.peakMegabytes});

const stopsFileV1=(directory:string):string=>join(directory,"tooling-publication-stops.json");
/** 📖️ The record of the machine; a missing or torn one is none. */
export function readPublicationStopsV1(directory:string):PublicationStopsV1|undefined{
 try{const value=JSON.parse(readFileSync(stopsFileV1(directory),"utf8")) as PublicationStopsV1;return value.version===1&&Number.isSafeInteger(value.stops)&&value.stops>0&&Number.isFinite(value.atMs)?value:undefined;}catch{return undefined;}
}
/** 💾️ Keeps the record, or removes it after a publication that stayed inside its limit. */
export function writePublicationStopsV1(directory:string,record:PublicationStopsV1|undefined):void{
 try{if(record===undefined)rmSync(stopsFileV1(directory),{force:true});else writeSealedFileV1(stopsFileV1(directory),JSON.stringify(record));}catch{}
}

/** 📣️ What a publication says when it stops itself, in both languages. */
export const publicationOverLimitTextV1=(peakMegabytes:number,limitMegabytes:number):string=>`The tooling publication held ${peakMegabytes} MB, above its own limit of ${limitMegabytes} MB, and stops; it is tried again later, one entry at a time. / Die Veröffentlichung der Werkzeuge hielt ${peakMegabytes} MB, über ihrer eigenen Grenze von ${limitMegabytes} MB, und endet; sie wird später erneut versucht, ein Eintrag nach dem anderen.`;
/** 📣️ Why no publication starts now, in both languages. */
export const publicationRestingTextV1=(seconds:number):string=>`The tooling publication passed its memory limit and rests for ${seconds} s; the previous tools serve. / Die Veröffentlichung der Werkzeuge hat ihre Speichergrenze überschritten und ruht ${seconds} s; die bisherigen Werkzeuge bleiben in Betrieb.`;

/** 🌳️ The bytes a process and all its descendants hold. Pure.
 * @see ./🧪️tests/🟦️.py */
export function treeBytesV1(rows:readonly (readonly[pid:number,parent:number,bytes:number])[],root:number):number{
 const children=new Map<number,number[]>(),held=new Map<number,number>(),seen=new Set<number>(),pending=[root];let total=0;
 for(const[pid,parent,bytes]of rows){held.set(pid,bytes);const known=children.get(parent);if(known)known.push(pid);else children.set(parent,[pid]);}
 while(pending.length){const pid=pending.pop()!;if(seen.has(pid))continue;seen.add(pid);total+=held.get(pid)??0;pending.push(...children.get(pid)??[]);}
 return total;
}

/** 📏️ The megabytes this process and its children hold: the kernel footprint on macOS (it counts compressed pages), the resident size elsewhere, and only its own on Windows. */
export async function ownTreeMegabytesV1():Promise<number>{
 const own=[process.pid,process.ppid,process.memoryUsage.rss()] as const;
 const rows=process.platform==="win32"?[]:await new Promise<(readonly[number,number,number])[]>(accept=>execFile("ps",["-axo","pid=,ppid=,rss="],{maxBuffer:8388608},(error,out)=>accept(error?[]:out.split("\n").flatMap(line=>{const[pid,parent,kilobytes]=line.trim().split(/\s+/u).map(Number);return Number.isSafeInteger(kilobytes)?[[pid!,parent!,kilobytes!*1024] as const]:[];}))));
 const port=process.platform==="darwin"?(await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts")).systemDarwinFootprintPortV1():undefined;
 const sized=[...rows.filter(row=>row[0]!==process.pid),own].map(row=>[row[0],row[1],Math.max(row[2],port?.footprint(row[0])??0)] as const);
 return Math.ceil(treeBytesV1(sized,process.pid)/1048576);
}

/** 🛡️ Stops a publication whose own process tree passes its limit, whether or not memory is moving and whatever a guard of the machine does: it aborts the signal once and reports the peak. The stop is cooperative (the next boundary of the run sees it).
 * @see ./🧪️tests/🟦️.ts */
export function publicationLimitGuardV1(parent:AbortSignal,ports:Readonly<{booked:()=>number;held:()=>Promise<number>;every:(run:()=>void)=>()=>void;stopped:(peakMegabytes:number,text:string)=>void}>,rules:OwnLimitRulesV1=sealedPolicyV1.promotion.ownLimit):Readonly<{signal:AbortSignal;over:()=>boolean;close:()=>void}>{
 const controller=new AbortController();let busy=false,closed=false,cancel=()=>{};
 cancel=ports.every(()=>{
  if(busy||closed||controller.signal.aborted)return;busy=true;
  void ports.held().then(megabytes=>{
   const limit=publicationOwnLimitV1(ports.booked(),rules);
   if(closed||controller.signal.aborted||megabytes<=limit)return;
   const text=publicationOverLimitTextV1(megabytes,limit);cancel();ports.stopped(megabytes,text);controller.abort(Object.assign(Error(text),{code:"SEMIO_PUBLICATION_DEFERRED"}));
  }).catch(()=>{}).finally(()=>{busy=false;});
 });
 return Object.freeze({signal:AbortSignal.any([parent,controller.signal]),over:()=>controller.signal.aborted,close:()=>{closed=true;cancel();}});
}
