import {spawn} from "node:child_process";
import {readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const HELD_PUTS_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
/** 🧱️ What the fleet reads of the files one machine keeps back from publishing: how many, why, a few of them, and since when and for how many passes anything has been held. */
export type HeldPutsPublicationV1=Readonly<{version:1;atMs:number;sinceMs:number;passes:number;count:number;reasons:Readonly<Record<string,number>>;paths:readonly string[];warm?:HeldPutsWarmRunV1}>;
/** 🔥️ One warming query and what it did: the files held for the history before it and two passes after it. */
export type HeldPutsWarmRunV1=Readonly<{runs:number;atMs:number;durationMs:number;outcome:"done"|"timeout"|"failed";heldBefore:number;heldAfter?:number}>;

const whole=(value:unknown):value is number=>Number.isSafeInteger(value)&&(value as number)>0;
/** 🧱️ The publication of the text of `.cache/f/held-puts.json`; nothing when it holds nothing or cannot be read. */
export function heldPutsPublicationV1(text:string,nowMs:number,before?:Readonly<{sinceMs?:unknown;passes?:unknown}>):HeldPutsPublicationV1|undefined{
 try{
  const held=JSON.parse(text) as {version?:unknown;count?:unknown;reasons?:Record<string,unknown>;paths?:unknown};
  if(held.version!==1||!whole(held.count))return undefined;
  const reasons=Object.fromEntries(HELD_PUTS_POLICY_V1.reasons.flatMap(reason=>{const count=held.reasons?.[reason];return whole(count)?[[reason,count]]:[];}));
  const paths=Array.isArray(held.paths)?held.paths.filter((path):path is string=>typeof path==="string").slice(0,HELD_PUTS_POLICY_V1.maximumPaths):[];
  const running=before!==undefined&&whole(before.passes)&&whole(before.sinceMs)&&before.sinceMs<=nowMs;
  return Object.freeze({version:1,atMs:nowMs,sinceMs:running?before.sinceMs as number:nowMs,passes:running?(before.passes as number)+1:1,count:held.count,reasons,paths});
 }catch{return undefined;}
}

/** 🧱️ Whether the hold has outlasted the passes a new file may need, so that the fleet reports it. */
export const heldPutsFindingV1=(publication:HeldPutsPublicationV1):boolean=>publication.passes>HELD_PUTS_POLICY_V1.findingAfterPasses;

/** 🧱️ Writes `v1/origins/<origin>/held-puts.json` of the machine that joined a store, or removes it when nothing is held; never throws. */
export function publishHeldPutsV1(root:string,nowMs:number,warm?:HeldPutsWarmRunV1):void{
 try{
  const local=join(root,".cache","f"),machine=JSON.parse(readFileSync(join(local,"machine.json"),"utf8")) as {originId?:unknown;storeRoot?:unknown};
  if(typeof machine.originId!=="string"||typeof machine.storeRoot!=="string")return;
  const file=join(machine.storeRoot,"v1","origins",machine.originId,"held-puts.json"),source=join(local,"held-puts.json");
  let publication:HeldPutsPublicationV1|undefined;
  let before:{sinceMs?:unknown;passes?:unknown}|undefined;
  try{before=JSON.parse(readFileSync(file,"utf8"));}catch{}
  try{if(statSync(source).size<=HELD_PUTS_POLICY_V1.maximumBytes)publication=heldPutsPublicationV1(readFileSync(source,"utf8"),nowMs,before);}catch{}
  if(publication===undefined){rmSync(file,{force:true});return;}
  writeFileSync(file+".tmp",JSON.stringify(warm===undefined?publication:{...publication,warm}));renameSync(file+".tmp",file);
 }catch{}
}

/** 🔥️ Whether to warm now: once after a start, then while files are held for the history, at most once per `everyMilliseconds`, twice as long after every run that freed nothing, never below the free memory floor. A pure function.
 * @see ./🧪️tests/🧫️vectors.json `warm` */
export function heldPutsWarmV1(input:Readonly<{nowMs:number;held:number;availableMegabytes:number|null;last?:Readonly<{atMs:number;pauseMs:number;heldBefore:number;heldAfter?:number}>}>):Readonly<{run:boolean;pauseMs:number}>{
 const policy=HELD_PUTS_POLICY_V1.warm,{last}=input,stuck=last?.heldAfter!==undefined&&last.heldAfter>=last.heldBefore&&last.heldBefore>0;
 const pauseMs=last===undefined||!stuck?policy.everyMilliseconds:Math.min(last.pauseMs*2,policy.maximumPauseMilliseconds);
 const wanted=last===undefined||input.held>0&&last.heldAfter!==undefined&&input.nowMs-last.atMs>=pauseMs;
 return Object.freeze({run:wanted&&(input.availableMegabytes===null||input.availableMegabytes>=policy.floorMegabytes),pauseMs});
}

/** 🔥️ The history query of the daemon run without its time limit, at low priority, so that the pages it reads are cached when the daemon asks. */
const query=(root:string,paths:readonly string[]):Promise<HeldPutsWarmRunV1["outcome"]>=>new Promise(done=>{
 const policy=HELD_PUTS_POLICY_V1.warm,git=["--no-optional-locks","-c","core.quotepath=false","log","--format=","--name-only","--no-renames",policy.refs.at(-1)!,"--",...(paths.length===0?["."]:paths)];
 const child=process.platform==="win32"?spawn("git",git,{cwd:root,stdio:"ignore",windowsHide:true}):spawn("nice",["-n","10","git",...git],{cwd:root,stdio:"ignore"});
 let late=false;const timer=setTimeout(()=>{late=true;child.kill();},policy.timeoutMilliseconds);
 child.on("error",()=>{clearTimeout(timer);done("failed");});child.on("close",code=>{clearTimeout(timer);done(late?"timeout":code===0?"done":"failed");});
});

/** 🔥️ The warmer of one checkout: `pass` is called after every publication and answers the last run; one query runs at a time. */
export function createHeldPutsWarmerV1(input:Readonly<{root:string;availableMegabytes():number|null;now?():number;run?(root:string,paths:readonly string[]):Promise<HeldPutsWarmRunV1["outcome"]>}>):Readonly<{pass():HeldPutsWarmRunV1|undefined}>{
 const now=input.now??Date.now,run=input.run??query;
 let record:HeldPutsWarmRunV1|undefined,pauseMs=0,busy=false,waited=0,runs=0;
 const held=():Readonly<{count:number;paths:readonly string[]}>=>{
  try{const seen=heldPutsPublicationV1(readFileSync(join(input.root,".cache","f","held-puts.json"),"utf8"),now());return{count:seen?.reasons[HELD_PUTS_POLICY_V1.warm.reason]??0,paths:seen?.paths??[]};}catch{return{count:0,paths:[]};}
 };
 return{pass(){
  const seen=held();
  if(!busy&&record!==undefined&&record.heldAfter===undefined&&++waited>=HELD_PUTS_POLICY_V1.warm.afterPasses)record={...record,heldAfter:seen.count};
  if(busy)return record;
  const verdict=heldPutsWarmV1({nowMs:now(),held:seen.count,availableMegabytes:input.availableMegabytes(),...record===undefined?{}:{last:{...record,pauseMs}}});
  if(!verdict.run)return record;
  busy=true;pauseMs=verdict.pauseMs;const atMs=now(),heldBefore=seen.count;
  void run(input.root,seen.paths).then(outcome=>{record={runs:++runs,atMs,durationMs:now()-atMs,outcome,heldBefore};waited=0;busy=false;});
  return record;
 }};
}
