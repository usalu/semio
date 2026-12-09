import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Worker} from "node:worker_threads";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readySidecarSilenceV1,readySilenceChildNoticeV1,type readySilenceChildWatchV1} from "../💔️silence/🟦️.ts";

const P=schema.definitions.Policy.const,T=schema.definitions.SilenceTexts.const;

/** 💓️ What the heartbeat thread writes: the process it speaks for, when it wrote, and how long ago the event loop of the main thread last ticked. */
export type ReadyBeatV1=Readonly<{version:1;pid:number;atMs:number;loopAgeMs:number}>;

/** 💓️ The verdict on a supervisor whose record `ready.json` is silent: `busy` (its heartbeat thread writes and its event loop ticks, so it is alive and at work), `hung` (the thread stood still, so the process is stopped or starved, or the loop stood still for `hangMilliseconds`), `unproven` (no beat of this process: old code, a new child, an unreadable file; the judge falls back to the silence alone). */
export type ReadyHangV1=Readonly<{verdict:"busy"|"hung"|"unproven";part:"thread"|"loop"|null;standMs:number;loopAgeMs:number}>;

/** 💓️ The path of the beat file next to the readiness state of the machine (local, never on the store, so a stalled network volume cannot silence it). */
export const readyBeatFileV1=(directory:string):string=>join(directory,P.beatName);
/** 💓️ The path of the beat file of the agent role, the process that executes the collections of the fleet: next to the readiness beat, local, declared as `agentBeatName`, so a hung or stale agent is told from a busy one by the same proof. */
export const agentBeatFileV1=(directory:string):string=>join(directory,P.agentBeatName);

/** 💓️ Reads a beat file; `undefined` when it is not there or not a beat.
 * @see ./🧪️tests/🟦️.ts */
export function readReadyBeatV1(file:string):ReadyBeatV1|undefined{
 try{
  const row=JSON.parse(readFileSync(file,"utf8")) as Partial<ReadyBeatV1>;
  return row.version===1&&Number.isInteger(row.pid)&&Number.isFinite(row.atMs)&&Number.isFinite(row.loopAgeMs)?row as ReadyBeatV1:undefined;
 }catch{return undefined;}
}

/** 💓️ Tells alive-and-busy from hung: a silent record only counts against the supervisor when its heartbeat thread stood still for `hangMilliseconds` (the process is stopped or starved) or its event loop did (blocked for that long). A beat of another process proves nothing. A pure function.
 * @see ./🧪️tests/🟦️.ts, ./🧪️tests/🐍️.py the independent oracle */
export function readyHangVerdictV1(input:Readonly<{beat:unknown;pid:number|undefined;nowMs:number;policy?:Pick<typeof P,"hangMilliseconds">}>):ReadyHangV1{
 const limit=(input.policy??P).hangMilliseconds,row=input.beat as Partial<ReadyBeatV1>|null|undefined;
 if(row===null||typeof row!=="object"||row.version!==1||!Number.isFinite(row.atMs)||!Number.isFinite(row.loopAgeMs)||input.pid===undefined||row.pid!==input.pid)return{verdict:"unproven",part:null,standMs:0,loopAgeMs:0};
 const thread=Math.max(0,input.nowMs-row.atMs!),loop=Math.max(0,row.loopAgeMs!)+thread;
 if(thread>=limit)return{verdict:"hung",part:"thread",standMs:thread,loopAgeMs:loop};
 if(loop>=limit)return{verdict:"hung",part:"loop",standMs:loop,loopAgeMs:loop};
 return{verdict:"busy",part:null,standMs:0,loopAgeMs:loop};
}

/** 💓️ The bilingual line the launcher says about a silent record: `busy` (left alone) or `hung` (handed back, then ended). */
export function readyHangNoticeV1(hang:ReadyHangV1,silence?:Readonly<{missedBeats:number;ageMs:number}>,wedgedAfterMs:number=P.wedgedPublishMilliseconds):string{
 const parts={en:{thread:"heartbeat thread",loop:"event loop"},de:{thread:"Herzschlag-Thread",loop:"Ereignisschleife"}} as const,key=hang.verdict==="busy"?(silence!==undefined&&silence.ageMs>=wedgedAfterMs?"wedged":"busy"):silence===undefined?"localHung":"hung";
 const fill=(language:"en"|"de"):string=>T[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>name==="seconds"?String(Math.round((silence?.ageMs??0)/1000)):name==="beats"?String(silence?.missedBeats??0):name==="loop"?String(Math.round(hang.loopAgeMs/1000)):name==="stood"?String(Math.round(hang.standMs/1000)):name==="part"?parts[language][hang.part??"loop"]:"");
 return `${fill("en")} / ${fill("de")}`;
}

/** 🫀️ Starts the beat of this process: a timer on the main thread stamps the shared clock (so the thread can say how long the loop stood still) and a worker thread writes the beat file. Returns `stop`; a runtime without worker threads returns a no-op (the judge then sees no beat and falls back to the silence alone).
 * @see ./🧵️thread/🟦️.ts */
export function startReadyBeatV1(input:Readonly<{file:string;pid?:number;thread?:number;tick?:number}>):Readonly<{stop():void}>{
 const shared=new SharedArrayBuffer(8),clock=new BigInt64Array(shared),stamp=():void=>{Atomics.store(clock,0,BigInt(Date.now()));};
 stamp();
 const timer=setInterval(stamp,input.tick??P.loopTickMilliseconds);timer.unref();
 let worker:Worker|undefined;
 try{
  worker=new Worker(join(import.meta.dir,"🧵️thread","🟦️.ts"),{workerData:{file:input.file,pid:input.pid??process.pid,shared,intervalMilliseconds:input.thread??P.beatThreadMilliseconds}});
  worker.on("error",()=>undefined);worker.unref();
 }catch{worker=undefined;}
 return Object.freeze({stop(){clearInterval(timer);try{void worker?.terminate();}catch{}}});
}

/** 🔪️ What the launcher does with a readiness child at one look at its record: `wait`, `busy` (the record is silent but the child proves itself alive, so it is left alone and the notice says why) or `restart` (silent record and a heartbeat thread or event loop that stood still, or no beat to prove otherwise: stalled progress plus a missed heartbeat; or a busy child whose record stayed silent for `wedgedPublishMilliseconds` although the store answered this read: its store writes are wedged, a hung network write it awaits forever, and only a new process publishes again). The cooldown of `watch` is only spent on a `restart`. A pure function of the records.
 * While the host warden sheds load (`pressure`) the busy-but-silent limit is `pressureWedgedPublishMilliseconds` instead of `wedgedPublishMilliseconds`: a supervisor that cannot publish on a swapping host is deaf to the fleet, and handing its work back costs less than waiting.
 * @see ./🧪️tests/🟦️.ts */
export function readyRestartDecisionV1(input:Readonly<{watch:ReturnType<typeof readySilenceChildWatchV1>;status:unknown;beat:unknown;pid:number|undefined;nowMs:number;childStartedMs:number;graceMilliseconds?:number;pressure?:boolean}>):Readonly<{action:"wait"|"busy"|"restart";notice?:string}>{
 const silence=readySidecarSilenceV1({status:input.status,nowMs:input.nowMs});
 const local=input.beat as Partial<ReadyBeatV1>|null|undefined;
 const current=local!=null&&typeof local.atMs==="number"&&local.atMs>=input.childStartedMs&&local.atMs<=input.nowMs?local:undefined;
 const hang=readyHangVerdictV1({beat:current,pid:input.pid,nowMs:input.nowMs});
 const localHung=silence.state==="absent"&&hang.part==="loop"&&current!==undefined&&
  current.loopAgeMs!>=P.hangMilliseconds&&input.nowMs-current.atMs!<P.beatThreadMilliseconds*P.silentBeatsMaximum;
 if(silence.state!=="silent"&&!localHung)return{action:"wait"};
 const limit=input.pressure===true?P.pressureWedgedPublishMilliseconds:P.wedgedPublishMilliseconds,wedged=hang.verdict==="busy"&&silence.state==="silent"&&silence.ageMs>=limit;
 if(hang.verdict==="busy"&&!wedged)return input.nowMs-input.childStartedMs<(input.graceMilliseconds??P.silenceChildGraceMilliseconds)?{action:"wait"}:{action:"busy",notice:readyHangNoticeV1(hang,silence,limit)};
 if(input.watch.observe(input.status,input.nowMs,input.childStartedMs,localHung)!=="restart")return{action:"wait"};
 return{action:"restart",notice:hang.verdict==="busy"||hang.verdict==="hung"?readyHangNoticeV1(hang,localHung?undefined:silence,limit):readySilenceChildNoticeV1(silence)};
}

/** 🤲️ Ends a child by handing its work back: SIGTERM first (the readiness child aborts its loop and leaves the stage it supervises running under its detached wrapper, so the next child adopts it), SIGKILL only when it did not exit within `graceMilliseconds` (a blocked event loop cannot hear the first signal). Returns `done`, which resolves when the child is gone.
 * @see ./🧪️tests/🟦️.ts */
export function endReadyChildV1(child:Readonly<{kill(signal?:NodeJS.Signals):void;exited:Promise<unknown>}>,graceMilliseconds:number=P.terminateGraceMilliseconds):Promise<"handed-back"|"killed">{
 let gone=false;
 try{child.kill("SIGTERM");}catch{}
 return new Promise(done=>{
  const timer=setTimeout(()=>{if(gone)return;try{child.kill("SIGKILL");}catch{}done("killed");},graceMilliseconds);
  void child.exited.then(()=>{gone=true;clearTimeout(timer);done("handed-back");},()=>{gone=true;clearTimeout(timer);done("handed-back");});
 });
}
