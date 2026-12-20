import type{FleetCollectClassOutcomeV1}from"../🟦️.ts";
import{FLEET_COLLECT_POLICY_V1 as P}from"../🟦️.ts";
import{collectImplementationV1,type ImplementationPortsV1}from"../🚀️implementation/🟦️.ts";

/** 🏡️ One live generation of the resident host service of this checkout: the implementation it runs, its process, when it started (ms) and its running requests. */
export type ResidentGenerationV1=Readonly<{implementation:string;pid:number;startedAt:number;busy:number}>;

/** 🔌️ What the refresh needs beyond the promotion: the clock, the live resident generations and the retirement of one (SIGTERM, which drains its running requests). */
export interface ImplementationRefreshPortsV1 extends ImplementationPortsV1{
 now():number;
 generations():readonly ResidentGenerationV1[];
 retire(generation:ResidentGenerationV1,signal:AbortSignal):Promise<boolean>;
}

/** 🏡️ The generations that run code older than a promotion: every generation that started before the promotion ended, oldest first. A generation that started after it was started by the new implementation and stays. Pure; the independent Python oracle reads the same vectors.
 * @see ./🧪️tests/🟦️.ts */
export const staleGenerationsV1=(generations:readonly ResidentGenerationV1[],promotedAtMs:number):readonly ResidentGenerationV1[]=>generations.filter(row=>row.startedAt<promotedAtMs).sort((left,right)=>left.startedAt-right.startedAt||left.pid-right.pid);

/** 🔁️ Makes this worker run the implementation of its live tree now: it promotes (the `implementation` class, which no settle window defers) and then retires every resident host service generation that started before the promotion ended, so the next `repo` command starts its service from the new snapshot instead of finding a resident service that still runs the code it started with. A dry run only reports the promotion and the generations that would end. A generation that cannot be retired is kept as `retire-failed` and fails nothing: its own reload retires it once it drained.
 * @see ../🚀️implementation/🟦️.ts, ../../🏡️resident/🔄️reload/🟨️.mjs, ./🧪️tests/🟦️.ts */
export async function collectImplementationRefreshV1(root:string,ports:ImplementationRefreshPortsV1,input:Readonly<{dryRun:boolean;signal:AbortSignal;report(line:string):void;environment:NodeJS.ProcessEnv}>):Promise<FleetCollectClassOutcomeV1>{
 const promotion=await collectImplementationV1(root,ports,input),promotedAtMs=ports.now(),stale=staleGenerationsV1(ports.generations(),promotedAtMs),retired:string[]=[],kept:string[]=[];
 for(const row of stale){
  input.signal.throwIfAborted();
  const label=`resident host ${row.implementation.slice(0,12)} pid ${row.pid} busy ${row.busy}`;
  if(input.dryRun){input.report(`would retire ${label}`);retired.push(label);continue;}
  if(await ports.retire(row,input.signal)){input.report(`retired ${label}`);retired.push(label);}else{input.report(`could not retire ${label}`);kept.push(label);}
 }
 const rows=[...promotion.keptItems??[],...retired.map(path=>({path,bytes:0,reason:"resident-retired"})),...kept.map(path=>({path,bytes:0,reason:"retire-failed"}))];
 return{bytes:0,kept:[...promotion.kept??[],...retired.length===0?[]:[{reason:"resident-retired",count:retired.length,bytes:0}],...kept.length===0?[]:[{reason:"retire-failed",count:kept.length,bytes:0}]],keptItems:rows};
}

export const IMPLEMENTATION_REFRESH_POLICY_V1=P.implementationRefresh;
