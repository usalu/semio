import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {sleepUnlessAborted} from "../../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {tryClaimV1,type ClaimV1} from "../../../🔒️lock/🟦️.ts";
import {fleetEpisodeNextV1,parseFleetEpisodeV1,type FleetEpisodeV1,type FleetLadderV1} from "../🪜️ladder/🟦️.ts";

/** 🐢️ The numbers of a slow server, see `../../🧬️schema/🔣️.json` (`lookup`). */
export type FleetLookupPolicyV1=Readonly<{unknownMilliseconds:number;costShare:number;ceilingMilliseconds:number;concurrent:number;slowConcurrent:number;turnPauseMilliseconds:number;turnPauseMaximumMilliseconds:number;pauseMilliseconds:readonly number[];slowForgetMilliseconds:number}>;

/** ⏱️ How long a unit lookup waits: the share of the compile it may save, between the floor and the ceiling; a fixed wait while no compile of the slot was measured.
 * @see ./🧪️tests/🐍️.py */
export function fleetLookupBudgetV1(costMs:number|undefined,floor:number,policy:FleetLookupPolicyV1):number{
 return costMs===undefined?policy.unknownMilliseconds:Math.min(policy.ceilingMilliseconds,Math.max(floor,Math.round(costMs*policy.costShare)));
}

/** 🎲️ A pause spread between half and one and a half of itself, so processes and machines do not ask in step. */
export const fleetSpreadV1=(milliseconds:number,random:number):number=>Math.round(milliseconds*(0.5+random));

/** 🎟️ How many lookups of one machine may wait at once. */
export const fleetTurnsV1=(slow:boolean,policy:FleetLookupPolicyV1):number=>slow?policy.slowConcurrent:policy.concurrent;

/** 🚥️ What the lookups of one machine know about a slow server, and whose turn it is to ask. `note` records an answer that did not come in time (one step of the pause ladder per wave: a request sent before the last step adds none), `quick` forgets the episode, `take` gives a free turn at once when no pause runs, `turn` waits out the pause and takes one of the machine's turns before `deadline`, or gives nothing: then no request is sent. Never throws. */
export function createFleetSlowGateV1(directory:string,episodeName:string,turnsName:string,policy:FleetLookupPolicyV1,random:()=>number=Math.random):Readonly<{note(askedAtMs:number):void;quick():void;take():ClaimV1|undefined;turn(deadline:number,signal?:AbortSignal):Promise<ClaimV1|undefined>}>{
 const path=join(directory,episodeName),ladder:FleetLadderV1={ladderMilliseconds:policy.pauseMilliseconds,episodeForgetMilliseconds:policy.slowForgetMilliseconds,probeTtlMilliseconds:0};
 const read=():FleetEpisodeV1|undefined=>{try{const episode=parseFleetEpisodeV1(readFileSync(path,"utf8"));return episode!==undefined&&Date.now()-episode.atMs<policy.slowForgetMilliseconds?episode:undefined;}catch{return undefined;}};
 const left=():number=>Math.max(0,(read()?.untilMs??0)-Date.now());
 const free=():ClaimV1|undefined=>{const count=fleetTurnsV1(read()!==undefined,policy);for(let index=0;index<count;index++){const claim=tryClaimV1(join(directory,turnsName),"turn-"+index);if(claim)return claim;}return undefined;};
 return Object.freeze({
  note(askedAtMs){try{const previous=read();if(previous!==undefined&&askedAtMs<=previous.atMs)return;const next=fleetEpisodeNextV1(previous,Date.now(),ladder);mkdirSync(directory,{recursive:true});writeFileSync(path,`${next.step} ${next.untilMs} ${next.atMs}\n`);}catch{}},
  quick(){try{rmSync(path,{force:true});}catch{}},
  take(){try{return left()>0?undefined:free();}catch{return undefined;}},
  async turn(deadline,signal){
   try{
    const rest=left();
    if(rest>0){const pause=fleetSpreadV1(rest,random());if(Date.now()+pause>deadline)return undefined;await sleepUnlessAborted(pause,signal);}
    for(let attempt=0;!signal?.aborted;attempt++){
     const claim=free();if(claim)return claim;
     const wait=fleetSpreadV1(Math.min(policy.turnPauseMaximumMilliseconds,policy.turnPauseMilliseconds*2**attempt),random());
     if(Date.now()+wait>deadline)return undefined;
     await sleepUnlessAborted(wait,signal);
    }
   }catch{}
   return undefined;
  }
 });
}
