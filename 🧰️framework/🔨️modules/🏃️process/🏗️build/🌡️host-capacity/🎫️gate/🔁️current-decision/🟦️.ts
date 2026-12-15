import {realHostScheduleV1} from "../⏱️schedule/🟦️.ts";
import type {HostScheduleV1} from "../📋️contract/🟦️.ts";
import {spawn,type ChildProcess} from "node:child_process";
import {evaluateHostCapacityV1,type HostEvaluationV1} from "../../📏️decision/🟦️.ts";
import type {HostCapacityPolicyV1,HostGrantV1,HostSampleV1,HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {materializeSealedDecisionV1,sealedCurrentDigestV1,sealedRunOfV1} from "./🏛️sealed/🟦️.ts";

/** 🔁️ What one admission evaluation reads: data only (the policy, the host sample, the ledger, the queue with the arrival time of every waiter, and the clock), so any process of any code version decides the same verdict from the same facts and a waiter keeps its place and age whoever evaluates. */
export type HostDecisionInputV1=Readonly<{policy:HostCapacityPolicyV1;host:HostSampleV1;ledger:readonly HostGrantV1[];waiters:readonly HostWaiterV1[];nowMs:number}>;
/** 🔁️ Who evaluates: the loaded code of this process (`local`, identified by `loaded`), or a fresh evaluator that runs the decision code of the sealed snapshot that is current (`fresh`, `undefined` when it could not answer); `current` is the digest of that snapshot now, `undefined` when there is none (a process that does not run sealed, an unreadable pointer). */
export type HostCurrentDecisionPortsV1=Readonly<{loaded:string;current:()=>string|undefined;local:(input:HostDecisionInputV1)=>HostEvaluationV1;fresh:(input:HostDecisionInputV1)=>Promise<HostEvaluationV1|undefined>}>;

/** 🔁️ Whether a waiter keeps deciding with the code it loaded (`keep`: the sealed snapshot is the one it loaded or there is none) or asks a fresh evaluator (`fresh`): the rule of the vectors shared with the Python oracle and the Rust twin.
 * @see ../../🧪️tests/🔁️current-decision/🐍️oracle/🐍️.py
 * @see ../../🎫️gate/🚪️selection/current.rs */
export function hostDecisionStanceV1(loaded:string,current:string|undefined):"keep"|"fresh"{
 return current===undefined||current===loaded?"keep":"fresh";
}

/** 🔁️ Evaluates with the current decision code: in this process while its loaded snapshot is the current one, otherwise in the fresh evaluator (and in this process when it cannot answer, never worse than before); the input carries the whole queue, so the fresh verdict is for the same place and age. */
export async function evaluateCurrentHostCapacityV1(input:HostDecisionInputV1,ports:HostCurrentDecisionPortsV1):Promise<HostEvaluationV1>{
 if(hostDecisionStanceV1(ports.loaded,ports.current())==="keep")return ports.local(input);
 return await ports.fresh(input)??ports.local(input);
}

/** 🔁️ One fresh evaluator: a child process that loads the decision code once and answers one JSON line per request (the same child serves every poll of the snapshot, so a promotion costs one process start, not one per poll); it ends itself when idle, is started again on the next request, and after a failure or a timeout it is not started again for `retryMilliseconds` (the caller decides with its own code meanwhile). */
export function freshHostEvaluatorV1(spec:Readonly<{execPath?:string;program:string;entry:string;timeoutMilliseconds?:number;idleMilliseconds?:number;retryMilliseconds?:number;onSpawn?:()=>void;nowMs?:()=>number;schedule?:HostScheduleV1}>):(input:HostDecisionInputV1)=>Promise<HostEvaluationV1|undefined>{
 let child:ChildProcess|undefined,pending:((line:string|undefined)=>void)|undefined,buffer="",failedAt=-Infinity,chain:Promise<unknown>=Promise.resolve();
 const schedule=spec.schedule??realHostScheduleV1,now=spec.nowMs??schedule.now,answer=(line:string|undefined)=>{const done=pending;pending=undefined;done?.(line);};
 const start=():ChildProcess=>{
  spec.onSpawn?.();
  const started=spawn(spec.execPath??process.execPath,[spec.program,spec.entry,String(spec.idleMilliseconds??30_000)],{stdio:["pipe","pipe","ignore"]});
  buffer="";let served=false;
  started.stdout!.on("data",chunk=>{buffer+=String(chunk);const end=buffer.indexOf("\n");if(end>=0){const line=buffer.slice(0,end);buffer=buffer.slice(end+1);served=true;answer(line);}});
  started.on("error",()=>{failedAt=now();if(child===started)child=undefined;answer(undefined);});
  started.on("close",()=>{if(!served)failedAt=now();if(child===started)child=undefined;answer(undefined);});
  started.stdin!.on("error",()=>{});
  started.unref();
  return started;
 };
 const once=(input:HostDecisionInputV1):Promise<HostEvaluationV1|undefined>=>new Promise(done=>{
  if(now()-failedAt<(spec.retryMilliseconds??30_000))return done(undefined);
  const running=child??=start();let expired=false;
  const stopTimer=schedule.after(()=>{expired=true;failedAt=now();running.kill("SIGKILL");},spec.timeoutMilliseconds??10_000);
  pending=line=>{
   stopTimer();
   if(line===undefined||expired)return done(undefined);
   try{const value=JSON.parse(line) as {evaluation?:HostEvaluationV1};if(value.evaluation===undefined){failedAt=now();return done(undefined);}done(value.evaluation);}catch{failedAt=now();done(undefined);}
  };
  running.stdin!.write(JSON.stringify(input)+"\n");
 });
 return input=>{const next=chain.then(()=>once(input),()=>once(input));chain=next;return next;};
}

const HOST_CAPACITY="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity",DECISION_RELATIVE=HOST_CAPACITY+"/📏️decision/🟦️.ts";

/** 🔁️ The ports of this process: it runs from the sealed snapshot its command line names (`loaded`), the current snapshot is the one the pointer of its store names now (a promotion moves it, an edit of the live tree never does, so a waiter asks a fresh evaluator at most once per promotion), and the fresh evaluator runs the decision code taken out of that snapshot. A process that does not run from a sealed loader never asks. */
export function defaultCurrentDecisionPortsV1(argv:readonly string[]=process.argv,hooks:Readonly<{onSpawn?:()=>void}>={}):HostCurrentDecisionPortsV1{
 const local=(input:HostDecisionInputV1)=>evaluateHostCapacityV1(input.policy,input.host,input.ledger,input.waiters,input.nowMs),run=sealedRunOfV1(argv);
 if(run===undefined)return Object.freeze({loaded:"",current:()=>undefined,local,fresh:async()=>undefined});
 const evaluators=new Map<string,(input:HostDecisionInputV1)=>Promise<HostEvaluationV1|undefined>>();
 return Object.freeze({loaded:run.digest,current:()=>sealedCurrentDigestV1(run.directory),local,fresh:async(input:HostDecisionInputV1)=>{
  const digest=sealedCurrentDigestV1(run.directory);if(digest===undefined)return undefined;
  let evaluate=evaluators.get(digest);
  if(evaluate===undefined){
   const code=materializeSealedDecisionV1(run.directory,digest,DECISION_RELATIVE);if(code===undefined)return undefined;
   evaluate=freshHostEvaluatorV1({program:code.program,entry:code.entry,...hooks});evaluators.clear();evaluators.set(digest,evaluate);
  }
  return evaluate(input);
 }});
}

