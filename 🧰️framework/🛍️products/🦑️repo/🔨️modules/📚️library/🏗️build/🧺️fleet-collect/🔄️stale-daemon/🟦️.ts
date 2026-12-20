import{fleetCollectBothV1,FLEET_COLLECT_POLICY_V1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";

const S=FLEET_COLLECT_POLICY_V1.staleDaemon;

/** 🔄️ The declared rule of the stale-daemon class: the uptime a daemon must have, how exactly its creation time must match its beat, the grace of its termination and the words of an attestation that only waits. */
export const STALE_DAEMON_POLICY_V1=S;
export type StaleDaemonReasonV1="daemon-absent"|"daemon-self"|"daemon-identity-unknown"|"daemon-young"|"daemon-attest-unknown"|"daemon-no-candidate"|"daemon-candidate-fails"|"daemon-candidate-waiting"|"daemon-candidate-ready"|"terminate-failed";
/** 🔄️ What is known about the replica daemon of this machine: its beat (pid and creation time, `undefined` when none is written), whether a process of that pid lives, the creation time of that process, whether this collection runs below it, and the pending code candidate of the attestation of this worker (`known` is false when the attestation cannot be read; no `pending` means that the daemon knows no newer code than it runs). */
export type StaleDaemonFactsV1=Readonly<{beat:Readonly<{pid:number;startMs:number}>|undefined;alive:boolean;startOf:number|undefined;self:boolean;nowMs:number;attest:Readonly<{known:boolean;pending?:Readonly<{ok:boolean;reason:string}>}>}>;
export type StaleDaemonVerdictV1=Readonly<{action:"remove"|"keep";reason:StaleDaemonReasonV1}>;

/** 🔄️ The decision table, first matching row wins: no beat or no living process keeps (the supervisor starts one), a collection below the daemon never ends it, a process whose creation time does not match the beat is never signalled, a daemon younger than the minimum uptime stays, an unreadable attestation keeps, no pending candidate keeps (a restart changes nothing), a candidate that failed its own check for a reason other than waiting keeps (a restart runs the old code again), else the daemon restarts: its supervisor starts the worktree code. Pure; the independent Python oracle reads the same table.
 * @see ./🧪️tests/🟦️.ts */
export function decideStaleDaemonV1(facts:StaleDaemonFactsV1,policy:typeof S=S):StaleDaemonVerdictV1{
 const keep=(reason:StaleDaemonReasonV1):StaleDaemonVerdictV1=>({action:"keep",reason});
 if(facts.beat==null||!facts.alive)return keep("daemon-absent");
 if(facts.self)return keep("daemon-self");
 if(facts.startOf==null||Math.abs(facts.startOf-facts.beat.startMs)>policy.identityToleranceMilliseconds)return keep("daemon-identity-unknown");
 if(facts.nowMs-facts.beat.startMs<policy.minimumUptimeMilliseconds)return keep("daemon-young");
 if(!facts.attest.known)return keep("daemon-attest-unknown");
 const pending=facts.attest.pending;
 if(pending===undefined)return keep("daemon-no-candidate");
 if(pending.ok)return{action:"remove",reason:"daemon-candidate-ready"};
 if(!pending.reason.startsWith(policy.waitingPrefix))return keep("daemon-candidate-fails");
 return{action:"remove",reason:"daemon-candidate-waiting"};
}

/** 🔌️ What the class asks of the machine; tests replace each. `spare` names the launchers of the roles that outlive the daemon (the next daemon adopts them); `terminate` ends the daemon tree pinned by pid and creation time, around the spared processes, and answers whether the root is gone afterwards. */
export type StaleDaemonPortsV1=Readonly<{now():number;beat():Readonly<{pid:number;startMs:number}>|undefined;alive(pid:number):boolean;startOf(pid:number):number|undefined;self(pid:number):boolean;attest():Readonly<{known:boolean;pending?:Readonly<{ok:boolean;reason:string}>}>;spare():readonly Readonly<{pid:number;startMs:number}>[];terminate(target:Readonly<{pid:number;startMs:number;spare:readonly Readonly<{pid:number;startMs:number}>[]}>,signal?:AbortSignal):Promise<boolean>}>;

/** 🔄️ The collector of the class `stale-daemon`, explicit like `implementation`: a replica daemon that waits for newer code of its worktree (an old build cannot clear the store refusal that blocks its own adoption, and no installed code can be told to restart) is ended with the grace of the policy, so its supervisor starts the worktree code; a dry run only says what would end. Every decision keeps its reason; it ends nothing else, at most one process per request, never a process whose creation time differs from its beat.
 * @see ./🧪️tests/🟦️.ts, ../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts */
export async function collectStaleDaemonV1(ports:StaleDaemonPortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal;report?(line:string):void}>):Promise<FleetCollectClassOutcomeV1>{
 options.signal?.throwIfAborted();
 const beat=ports.beat(),pid=beat?.pid,verdict=decideStaleDaemonV1({beat,alive:beat!==undefined&&ports.alive(beat.pid),startOf:beat===undefined?undefined:ports.startOf(beat.pid),self:beat!==undefined&&ports.self(beat.pid),nowMs:ports.now(),attest:ports.attest()}),path=pid===undefined?"replica daemon":`replica daemon ${pid}`;
 const items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[],kept:FleetCollectKeptV1[]=[],hold=(reason:string):FleetCollectClassOutcomeV1=>{kept.push({reason,count:1,bytes:0});keptItems.push({path,bytes:0,reason});return{bytes:0,kept,keptItems,items};};
 if(verdict.action==="keep"){options.report?.(fleetCollectBothV1("item.kept",{path,bytes:"0 B",reason:fleetCollectBothV1(`reason.${verdict.reason}`)}));return hold(verdict.reason);}
 const values={path,bytes:"0 B",reason:fleetCollectBothV1(`reason.${verdict.reason}`)};
 if(options.dryRun){items.push({path,bytes:0,reason:verdict.reason});options.report?.(fleetCollectBothV1("item.would-remove",values));return{bytes:0,kept,keptItems,items};}
 try{
  if(!await ports.terminate({pid:beat!.pid,startMs:beat!.startMs,spare:ports.spare()},options.signal)){options.report?.(fleetCollectBothV1("item.failed",{path,message:fleetCollectBothV1("reason.terminate-failed")}));return hold("terminate-failed");}
 }catch(error){
  if(options.signal?.aborted===true)throw error;
  options.report?.(fleetCollectBothV1("item.failed",{path,message:String((error as Error)?.message??error).slice(0,200)}));return hold("terminate-failed");
 }
 items.push({path,bytes:0,reason:verdict.reason});options.report?.(fleetCollectBothV1("item.remove",values));
 return{bytes:0,kept,keptItems,items};
}
