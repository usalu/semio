import {dirname,join,relative,sep} from "node:path";
import {sidecarClosureIgnoredV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧮️closure/🟦️.ts";
import {graphReadCodeWatchV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🪪️read-identity/🟦️.ts";
import type {LandPolicyV1} from "../🟦️.ts";

/** 🏃️ A long operation that reads the code of the build system while it runs (a graph read holding the door): the staged paths inside its closure make a landing wait for it. `etaMs` is the estimated end (epoch milliseconds) or `null` when its progress allows no estimate. */
export type LandRunningV1=Readonly<{id:string;command:string;closure:ReadonlySet<string>;etaMs:number|null}>;
/** 🧮️ The paths of one changeset by cadence class. */
export type LandCadencePathsV1=Readonly<{closure:readonly string[];fixed:readonly string[]}>;
/** 🧮️ What one admission decision looks at; `running` is `undefined` when the running operations cannot be read, `offsetMinutes` the local clock offset east of UTC and `waitedMs` the time since the landing first had to wait. */
export type LandAdmissionInputV1=Readonly<{paths:LandCadencePathsV1;nowMs:number;beginMs:number;waitedMs:number;offsetMinutes:number;running:readonly LandRunningV1[]|undefined}>;
/** 🚦️ Why a landing may or may not apply now. */
export type LandAdmissionReasonV1="free"|"window"|"overrun"|"disjoint"|"safe-point"|"maximum-wait"|"closed"|"busy";
/** 🚦️ The verdict: `open` applies now; `nextMs` is when to look again (`null` when open), `next` the local `HH:MM` of the next fixed window or empty, `waiting` the operations a landing waits for. */
export type LandVerdictV1=Readonly<{open:boolean;reason:LandAdmissionReasonV1;nextMs:number|null;next:string;waiting:readonly Readonly<{id:string;command:string;paths:number;etaMs:number|null}>[]}>;

const MINUTE=60000,PRECEDENCE=["maximum-wait","safe-point","disjoint","overrun","window"] as const;
const mod=(value:number,by:number):number=>((value%by)+by)%by;
const phaseOf=(ms:number,offsetMinutes:number,every:number):number=>mod(mod(Math.floor(ms/MINUTE)+offsetMinutes,60),every);
const clock=(ms:number,offsetMinutes:number):string=>{const minute=mod(Math.floor(ms/MINUTE)+offsetMinutes,1440);return String(Math.floor(minute/60)).padStart(2,"0")+":"+String(minute%60).padStart(2,"0");};

/** 🪟️ Whether the fixed window is open at `ms`, or open for a landing that began at `beginMs` inside one and is still within the overrun: the reason and the next opening. */
export function landFixedWindowV1(ms:number,beginMs:number,offsetMinutes:number,limits:LandPolicyV1):Readonly<{open:boolean;reason:"window"|"overrun"|"closed";nextMs:number}>{
 const rule=limits.cadence.fixed,startOf=(at:number):number=>at-mod(at,MINUTE)-phaseOf(at,offsetMinutes,rule.everyMinutes)*MINUTE;
 if(phaseOf(ms,offsetMinutes,rule.everyMinutes)<rule.windowMinutes)return {open:true,reason:"window",nextMs:ms};
 const began=startOf(beginMs);
 if(phaseOf(beginMs,offsetMinutes,rule.everyMinutes)<rule.windowMinutes&&ms<began+(rule.windowMinutes+rule.overrunMinutes)*MINUTE)return {open:true,reason:"overrun",nextMs:ms};
 return {open:false,reason:"closed",nextMs:startOf(ms)+rule.everyMinutes*MINUTE};
}

/** ⏱️ The estimated end of an operation that has done `done` of `total` units since `startedMs`; `null` without progress or total. */
export function landEtaMsV1(startedMs:number,done:number,total:number,nowMs:number):number|null{
 if(done<=0||total<=done||nowMs<=startedMs)return done>0&&total>0&&done>=total?nowMs:null;
 return Math.round(nowMs+(nowMs-startedMs)*(total-done)/done);
}

/** 🚦️ Decides whether a landing may apply now. Paths of no class land at once. A `fixed` path needs the window. A `closure` path needs that no running operation has it in its closure (or the operation ended, or the maximum wait passed); when the running operations are unknown it is treated as `fixed`. Pure: the clock, the offset and the operations are inputs.
 * @see ../🧬️schema/🔣️.json Cadence */
export function landAdmitV1(input:LandAdmissionInputV1,limits:LandPolicyV1):LandVerdictV1{
 const rule=limits.cadence,unknown=input.running===undefined,fixedPaths=[...input.paths.fixed,...(unknown?input.paths.closure:[])];
 if(!fixedPaths.length&&!input.paths.closure.length)return {open:true,reason:"free",nextMs:null,next:"",waiting:[]};
 const open:LandAdmissionReasonV1[]=[],wake:number[]=[];let next="",busy=false;
 const waiting=(unknown?[]:input.running!).map(row=>({row,paths:input.paths.closure.filter(path=>row.closure.has(path)).length})).filter(row=>row.paths>0).map(row=>({id:row.row.id,command:row.row.command,paths:row.paths,etaMs:row.row.etaMs})).sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0);
 if(fixedPaths.length){
  const window=landFixedWindowV1(input.nowMs,input.beginMs,input.offsetMinutes,limits);
  if(window.open)open.push(window.reason as "window"|"overrun");else{wake.push(window.nextMs);next=clock(window.nextMs,input.offsetMinutes);}
 }
 if(input.paths.closure.length&&!unknown){
  const left=rule.closure.maximumWaitMinutes*MINUTE-input.waitedMs;
  if(!waiting.length)open.push(input.waitedMs>0?"safe-point":"disjoint");
  else if(left<=0)open.push("maximum-wait");
  else{busy=true;wake.push(input.nowMs+Math.min(rule.closure.pollSeconds*1000,left));}
 }
 if(wake.length)return {open:false,reason:busy?"busy":"closed",nextMs:Math.min(...wake),next,waiting};
 return {open:true,reason:PRECEDENCE.find(reason=>open.includes(reason))!,nextMs:null,next:"",waiting};
}

/** 🔌️ The seams of an admission wait: the judgement, the clock, the sleep, the cancellation guard, the mark of the first wait and the report of each wait. */
export type LandAwaitPortsV1=Readonly<{judge:()=>Promise<LandVerdictV1>;now:()=>number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;noWait:boolean;guard:()=>void;begin:()=>void;report:(verdict:LandVerdictV1)=>void}>;

/** ⏳️ Judges, and while the landing is not admitted waits (looking again at the verdict's own time, at most a minute apart) until it is; with `noWait` the first closed verdict is returned at once. */
export async function landAwaitAdmissionV1(ports:LandAwaitPortsV1):Promise<LandVerdictV1>{
 let verdict=await ports.judge();
 if(verdict.open||ports.noWait)return verdict;
 ports.begin();
 while(!verdict.open){
  ports.guard();
  ports.report(verdict);
  await ports.sleep(Math.min(60000,Math.max(1000,verdict.nextMs!-ports.now())),ports.signal);
  verdict=await ports.judge();
 }
 return verdict;
}

/** 🔌️ The seams of the reader of running operations: the door directory of the graph claims, the reader of its holders and the closure of the code a read runs (repository-relative paths); tests replace all three. */
export type LandRunningPortsV1=Readonly<{door?:string;read?:(directory:string)=>readonly Readonly<{holder?:Readonly<{pid:number;command:string;startedMs:number}>;progress?:Readonly<{done:number;total:number}>}>[];closure?:(root:string)=>ReadonlySet<string>;now?:()=>number}>;

/** 👀 The long operations that read the build system right now: the live holders of the graph door, each with the import closure of the code a graph read runs and its estimated end; an empty list when none runs, `undefined` when they cannot be read (the landing then follows the fixed window).
 * @see ../../🕸️graph/🪪️read-identity/🟦️.ts the closure
 * @see ../../🕸️graph/🕰️generations/🪧️door-board/🟨️.mjs the holders */
export async function landRunningReadsV1(root:string,ports:LandRunningPortsV1={}):Promise<readonly LandRunningV1[]|undefined>{
 try{
  const door=ports.door??join(dirname((await import("../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📜️contract/🟦️.ts")).buildGraphPathV1(root)),"generations"),read=ports.read??(await import("../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🪧️door-board/🟨️.mjs")).readDoorV1 as NonNullable<LandRunningPortsV1["read"]>;
  const holders=read(door).filter(row=>row.holder!==undefined);
  if(!holders.length)return [];
  const closure=(ports.closure??landReadClosureV1)(root),now=(ports.now??Date.now)();
  return holders.map(row=>({id:"pid "+row.holder!.pid,command:row.holder!.command,closure,etaMs:row.progress===undefined?null:landEtaMsV1(row.holder!.startedMs,row.progress.done,row.progress.total,now)}));
 }catch{return undefined;}
}

/** 🧬️ The repository-relative paths in the import closure of the code a graph read runs (the entries and excluded services of the read identity), the texts folders left out like in the identity.
 * @see ../../🕸️graph/🪪️read-identity/🟦️.ts */
export function landReadClosureV1(root:string):ReadonlySet<string>{
 return new Set([...graphReadCodeWatchV1().closure().files.keys()].filter(path=>!sidecarClosureIgnoredV1(path)).map(path=>relative(root,path).split(sep).join("/")));
}
