import {darwinCompilerChildUndersizedV1} from "../../../📍️layout/🟦️.ts";
import substrate from "../../../🧬️schema/🔣️.json" with {type:"json"};

/** 🔄️ The declared rebirth rules of an undersized funded compiler child: pace and bound of the wait, which top-level names of its store are rebuildable, and the bilingual texts.
 * @see ../../../🧬️schema/🔣️.json */
export const DARWIN_COMPILER_CHILD_REBIRTH_V1=Object.freeze(substrate.definitions.Rebirth.const);
const rule=DARWIN_COMPILER_CHILD_REBIRTH_V1,MEBIBYTE=1048576;

/** 🎚️ The mode of the rebirth a command was explicitly asked for, since a rebirth deletes the child with its published binaries: `waiting` when the command was started with the declared variable set to the declared value (on any compiler-lane command, such as `SEMIO_COMPILER_CHILD_REBIRTH=waiting repo dev playground <variant> react prototype`), `opportunistic` when set to that word, otherwise none and the child is kept. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.json */
export function compilerChildRebirthModeV1(environment:Readonly<Record<string,string|undefined>>):CompilerChildRebirthModeV1|undefined{
 const asked=environment[rule.modeVariable];
 return asked===rule.waitingValue?"waiting":asked==="opportunistic"?"opportunistic":undefined;
}

/** 🧺️ What a top-level name of the compiler store is: `cache` refills from the unit cache, `output` is a rebuildable product or receipt that the next compile writes again, `system` is volume metadata, `unknown` is declared by no rule. */
export type CompilerChildContentV1="cache"|"output"|"system"|"unknown";

/** 🧺️ Classifies one top-level name of the compiler store by the declared rule. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.json */
export function compilerChildContentKindV1(name:string):CompilerChildContentV1{
 for(const kind of ["cache","output","system"] as const)if((rule.content[kind] as readonly string[]).includes(name))return kind;
 return "unknown";
}

/** 🔭️ What the decision knows: whether a child is committed, the size it was born with, the size the policy quotes now, and (once the store was seen) its top-level names. */
export type CompilerChildRebirthFactsV1=Readonly<{committed:boolean;pinnedFilesystemBytes?:number;quotedFilesystemBytes?:number;content?:readonly string[]}>;
/** ⚖️ `absent` no committed child (the ordinary birth acts), `unfunded` no valid quote, `fit` not smaller than the quote, `unknown-content` the store holds a name no rule declares rebuildable, `rebirth` retire and birth again. */
export type CompilerChildRebirthVerdictV1="absent"|"unfunded"|"fit"|"unknown-content"|"rebirth";

/** ⚖️ Decides whether a funded compiler child is retired and born again at the quoted size: only a committed child that is smaller than the quote and holds nothing but declared rebuildable content. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.json */
export function decideCompilerChildRebirthV1(facts:CompilerChildRebirthFactsV1):CompilerChildRebirthVerdictV1{
 if(!facts.committed||facts.pinnedFilesystemBytes===undefined)return "absent";
 if(facts.quotedFilesystemBytes===undefined)return "unfunded";
 if(!darwinCompilerChildUndersizedV1(facts.pinnedFilesystemBytes,facts.quotedFilesystemBytes))return "fit";
 return (facts.content??[]).some(name=>compilerChildContentKindV1(name)==="unknown")?"unknown-content":"rebirth";
}

/** 🛡️ Whether the birth that follows the retirement finds its room: with the backing of the retired child freed, the host still holds what the birth commitment asks above its floor (`neededBytes`) and what the image tool needs to create the new envelope (`creationBytes`). Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.json */
export function compilerChildRebirthRoomV1(input:Readonly<{freeBytes:number;reclaimedBytes:number;neededBytes:number;floorBytes:number;creationBytes:number}>):boolean{
 const afterBytes=input.freeBytes+input.reclaimedBytes;
 return afterBytes-input.neededBytes>=input.floorBytes&&afterBytes>=input.creationBytes;
}

/** 🕵️ Who holds the child: the named holders, nobody, or unknown with the reason. Only `free` lets the rebirth go on. */
export type CompilerChildCensusV1=Readonly<{kind:"held";holders:readonly CompilerChildHolderV1[]}|{kind:"free"}|{kind:"unknown";reason:string;detail:string}>;

/** 🗣️ One bilingual line `en / de` of the declared texts, its placeholders filled. */
export function compilerChildRebirthTextV1(key:keyof typeof rule.texts,values:Readonly<Record<string,string|number>>):string{
 const fill=(text:string)=>text.replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]??""));
 return fill(rule.texts[key].en)+" / "+fill(rule.texts[key].de);
}

/** 🫳️ A live holder of the child as the observation names it. */
export type CompilerChildHolderV1=Readonly<{pid:number;command?:string}>;
/** 🔌️ Everything the sequence touches; the real ports bind the parent store, the leases and the mount, the tests bind fakes.
 * `gate` is the exclusive queued request on the child image (it waits behind every holder, at most `timeoutMs`; commands that arrive later queue behind it) and answers `undefined` when it was not granted in time; `retire` discharges the child through the funded retirement and removes its backing; `birth` creates and mounts the child at the new quote. */
export type CompilerChildRebirthPortsV1=Readonly<{
 path:string;
 facts:()=>CompilerChildRebirthFactsV1;
 content:()=>Promise<readonly string[]>;
 cleanupEmpty:()=>Promise<void>;
 room:()=>Readonly<{fits:boolean;floorBytes:number}>;
 holders:()=>CompilerChildCensusV1;
 gate:(wait:boolean,timeoutMs:number)=>Promise<Readonly<{release:()=>void}>|undefined>;
 retire:()=>Promise<void>;
 birth:()=>Promise<void>;
 born:()=>boolean;
 publish:(stage:string,elapsedMs:number)=>Promise<void>;
 say:(line:string)=>void;
 pause:(milliseconds:number,signal:AbortSignal)=>Promise<void>;
 now:()=>number;
}>;
/** 🕰️ `opportunistic` acts only when the child is idle this very moment; `waiting` queues behind the holders for the declared bound. */
export type CompilerChildRebirthModeV1="opportunistic"|"waiting";
/** 🧾️ What became of the child: a verdict of the decision, `busy` (still held after the bound), `no-room` (the host floor) or `reborn`. */
export type CompilerChildRebirthOutcomeV1=Readonly<{verdict:CompilerChildRebirthVerdictV1|"busy"|"no-room"|"reborn";waitedMilliseconds?:number;holders?:readonly CompilerChildHolderV1[]}>;

const listed=(census:CompilerChildCensusV1|undefined):readonly CompilerChildHolderV1[]=>census?.kind==="held"?census.holders:[];
const named=(census:CompilerChildCensusV1|undefined):string=>listed(census).map(row=>`${row.pid}${row.command===undefined?"":" ("+row.command+")"}`).join(", ")||(census?.kind==="unknown"?`unknown: ${census.reason}`:"unknown");

/** 🔄️ Retires an undersized funded compiler child and births it again at the quoted size, under exclusive custody and without ever stopping a holder: the exclusive queued gate on the child image is granted only after every running compiler and held lane released it, and commands that arrive meanwhile wait in the queue instead of failing; while it waits, each poll publishes progress and the holders are named once. A child that is still held after the bound stays as it is (`busy`), `opportunistic` mode never waits. Once the gate is granted and the store holds nothing but declared rebuildable content, the gate is released and the child is retired (parent charge discharged, backing removed) and born again, mounted and verified. A failure after the retirement leaves no child, which the next command that needs the lane births at the new quote.
 * @see ./🧪️tests/🟦️.json
 * @see ../💀️birth.ts */
export async function rebirthCompilerChildV1(ports:CompilerChildRebirthPortsV1,control:Readonly<{signal:AbortSignal}>,mode:CompilerChildRebirthModeV1):Promise<CompilerChildRebirthOutcomeV1>{
 control.signal.throwIfAborted();
 const first=ports.facts(),verdict=decideCompilerChildRebirthV1(first);
 if(verdict!=="rebirth")return {verdict};
 const waiting=mode==="waiting",bound=waiting?rule.waitMilliseconds:0,began=ports.now();
 const values=(extra:Readonly<Record<string,string|number>>={})=>({path:ports.path,have:Math.round((first.pinnedFilesystemBytes??0)/MEBIBYTE),want:Math.round((first.quotedFilesystemBytes??0)/MEBIBYTE),...extra});
 const deadline=waiting?AbortSignal.any([control.signal,AbortSignal.timeout(bound)]):control.signal;
 const stop=new AbortController();
 let lease:Readonly<{release:()=>void}>|undefined,polling=waiting,observed:CompilerChildCensusV1|undefined;
 const progress=waiting?(async()=>{
  ports.say(compilerChildRebirthTextV1("waiting",values({holders:named(ports.holders())})));
  while(polling){
   await ports.publish("compiler-child:rebirth-wait",ports.now()-began);
   try{await ports.pause(rule.pollMilliseconds,AbortSignal.any([deadline,stop.signal]));}catch{return;}
  }
 })():Promise.resolve();
 try{
  for(;;){
   control.signal.throwIfAborted();
   lease=await ports.gate(waiting,Math.max(1,bound-(ports.now()-began)));
   if(lease!==undefined){
    observed=ports.holders();
    if(observed.kind==="free")break;
    lease.release();lease=undefined;
   }else if(waiting)observed=ports.holders();
   if(!waiting||ports.now()-began>=bound||deadline.aborted){
    const waited=ports.now()-began;
    if(waiting)ports.say(compilerChildRebirthTextV1("busy",values({holders:named(observed),seconds:Math.round(waited/1000)})));
    return {verdict:"busy",waitedMilliseconds:waited,holders:listed(observed)};
   }
   try{await ports.pause(rule.pollMilliseconds,deadline);}catch{control.signal.throwIfAborted();}
  }
 }finally{polling=false;stop.abort();await progress;}
 const held=lease;
 let content:readonly string[];
 try{
  content=await ports.content();
  let settled=decideCompilerChildRebirthV1({...ports.facts(),content});
  if(settled==="unknown-content"){
   const base=decideCompilerChildRebirthV1(ports.facts());
   if(base!=="rebirth")return {verdict:base};
   const room=ports.room();
   if(!room.fits){ports.say(compilerChildRebirthTextV1("room",values({floor:Math.round(room.floorBytes/MEBIBYTE)})));return {verdict:"no-room"};}
   control.signal.throwIfAborted();
   await ports.cleanupEmpty();
   control.signal.throwIfAborted();
   content=await ports.content();
   settled=decideCompilerChildRebirthV1({...ports.facts(),content});
  }else if(settled==="rebirth"){
   const room=ports.room();
   if(!room.fits){ports.say(compilerChildRebirthTextV1("room",values({floor:Math.round(room.floorBytes/MEBIBYTE)})));return {verdict:"no-room"};}
  }
  if(settled!=="rebirth"){
   if(settled==="unknown-content")ports.say(compilerChildRebirthTextV1("unknown",values({names:content.filter(name=>compilerChildContentKindV1(name)==="unknown").join(", ")})));
   return {verdict:settled};
  }
 }finally{held?.release();}
 ports.say(compilerChildRebirthTextV1("retiring",values()));
 await ports.publish("compiler-child:rebirth-retiring",ports.now()-began);
 await ports.retire();
 await ports.publish("compiler-child:rebirth-birth",ports.now()-began);
 try{await ports.birth();}catch(error){ports.say(compilerChildRebirthTextV1("failed",values()));throw error;}
 if(!ports.born()){ports.say(compilerChildRebirthTextV1("failed",values()));throw Error("Born again compiler child of the quoted size required");}
 ports.say(compilerChildRebirthTextV1("born",values()));
 return {verdict:"reborn",waitedMilliseconds:ports.now()-began};
}
