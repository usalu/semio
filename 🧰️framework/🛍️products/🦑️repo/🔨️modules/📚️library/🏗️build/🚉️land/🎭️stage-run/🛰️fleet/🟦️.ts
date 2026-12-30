/** 🛰️ `repo stage test` on workers: every file is offered to the fleet by itself, and this machine runs only what no worker answered. An overlay costs minutes on this machine, a worker applies the stage to its own replica and refuses when a base differs.
 * @see ../../🛰️remote/🟦️.ts `landRemoteFleetV1` */
import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";
import type {LandTestCountsV1} from "../../🔬️gates/🟦️.ts";
import {landFleetCircuitV1} from "../../🛰️remote/🛑️circuit/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../../🛰️remote/🟦️.ts";
import protocol from "./🔣️.json" with {type:"json"};

type LandRemoteFieldsV1=Omit<Extract<LandRemoteOutcomeV1,Readonly<{kind:"verdict"}>>,"kind">;
/** ✅️ What a worker found for one file: green, or red with the lines of the run. */
export type StageFleetVerdictV1=Readonly<{file:string;worker:string;seconds:number;passed:boolean;counts?:LandTestCountsV1;lines:readonly string[]}>;
/** 🎛️ How long this machine waits for a first and for every further answer before it starts itself, and how many files are offered at once. */
export type StageFleetPolicyV1=Readonly<{headStartMilliseconds:number;silenceMilliseconds:number;parallel:number}>;
export const STAGE_FLEET_POLICY_V1:StageFleetPolicyV1=Object.freeze({...protocol.policy});
/** 📨️ The offers of one run: `verdicts` as they arrive; `take` withdraws a file from the fleet and answers the verdict it already has. */
export type StageFleetOffersV1=Readonly<{verdicts:ReadonlyMap<string,StageFleetVerdictV1>;settled:()=>Promise<void>;take:(file:string)=>StageFleetVerdictV1|undefined;close:()=>void}>;

/** ⚖️ The verdict a worker's answer holds for `file`; nothing when the file did not run to its end there: only a run that names no gap for the file counts. */
export function stageFleetVerdictV1(file:string,fields:LandRemoteFieldsV1,open:readonly Readonly<{file:string}>[]=[]):StageFleetVerdictV1|undefined{
 if([...open,...fields.notVerified??[],...fields.expired??[]].some(row=>row.file===file))return undefined;
 const red=fields.failures?.some(row=>row.file===file)===true;
 if(!red&&!fields.passed)return undefined;
 return Object.freeze({file,worker:fields.worker,seconds:fields.seconds,passed:!red,...fields.counts===undefined?{}:{counts:fields.counts},lines:fields.lines});
}

/** 📨️ Offers each file of `files` by itself, `policy.parallel` at once; after the circuit's number of refusals without a scheduler nothing more is offered. */
export function stageFleetOffersV1(input:Readonly<{files:readonly string[];changeset:LandChangesetV1;language:"en"|"de";notice:(line:string)=>void;answered:(verdict:StageFleetVerdictV1)=>void;signal?:AbortSignal}>,port:LandRemotePortV1,limits:LandPolicyV1,policy:StageFleetPolicyV1=STAGE_FLEET_POLICY_V1,now:()=>number=Date.now):StageFleetOffersV1{
 const verdicts=new Map<string,StageFleetVerdictV1>(),stops=new Map(input.files.map(file=>[file,new AbortController()] as const)),circuit=landFleetCircuitV1(limits.gates.fleetCircuit),queue=[...input.files],begin=now();
 let last=begin;
 const work=async():Promise<void>=>{
  for(let file=queue.shift();file!==undefined;file=queue.shift()){
   const own=stops.get(file)!.signal;
   if(own.aborted||input.signal?.aborted||circuit.open())continue;
   const answer=await port({gate:{kind:"tests",paths:[file]},changeset:input.changeset,language:input.language,notice:input.notice,signal:input.signal===undefined?own:AbortSignal.any([own,input.signal])}).catch(()=>undefined);
   if(own.aborted||answer===undefined)continue;
   circuit.record(answer);
   const verdict=answer.kind==="unavailable"?undefined:stageFleetVerdictV1(file,answer,answer.kind==="partial"?answer.open:[]);
   if(verdict===undefined)continue;
   last=now();verdicts.set(file,verdict);input.answered(verdict);
  }
 };
 const done=Promise.all(Array.from({length:Math.min(policy.parallel,input.files.length)},work)).then(()=>{});
 const settled=async():Promise<void>=>{
  let over=false;void done.then(()=>{over=true;});
  while(!over&&!input.signal?.aborted&&now()-last<(verdicts.size?policy.silenceMilliseconds:policy.headStartMilliseconds))await Promise.race([done,new Promise(next=>setTimeout(next,Math.min(250,policy.headStartMilliseconds)))]);
 };
 return Object.freeze({verdicts,settled,take:(file:string)=>{const held=verdicts.get(file);if(held===undefined)stops.get(file)?.abort();return held;},close:()=>{queue.length=0;for(const stop of stops.values())stop.abort();}});
}
