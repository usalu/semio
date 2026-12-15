import {closeSync,mkdirSync,openSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 🪜️ One outage of the fleet cache as the clients of one machine see it: the rung of the ladder, the instant until which nobody asks and the instant of the last failure. */
export type FleetEpisodeV1=Readonly<{step:number;untilMs:number;atMs:number}>;
/** 🪜️ Where an episode stands: `closed` (no outage or forgotten), `open` (nobody asks) or `half-open` (the wait is over, one client may probe). */
export type FleetEpisodePhaseV1="closed"|"open"|"half-open";
/** 🪜️ The numbers of the ladder, see `../../🧬️schema/🔣️.json` (`breaker`). */
export type FleetLadderV1=Readonly<{ladderMilliseconds:readonly number[];episodeForgetMilliseconds:number;probeTtlMilliseconds:number}>;

/** 🪜️ The episode after one more failed probe at `now`: one rung up while the previous failure is not yet forgotten, the first rung otherwise; pure, so every implementation and an independent oracle answer the same table.
 * @see https://learn.microsoft.com/azure/architecture/patterns/circuit-breaker */
export function fleetEpisodeNextV1(previous:FleetEpisodeV1|undefined,now:number,policy:FleetLadderV1):FleetEpisodeV1{
 const last=policy.ladderMilliseconds.length-1,step=previous!==undefined&&now-previous.atMs<policy.episodeForgetMilliseconds?Math.min(previous.step+1,last):0;
 return Object.freeze({step,untilMs:now+policy.ladderMilliseconds[step]!,atMs:now});
}

/** 🪜️ The phase of an episode at `now`. */
export function fleetEpisodePhaseV1(episode:FleetEpisodeV1|undefined,now:number,policy:FleetLadderV1):FleetEpisodePhaseV1{
 if(episode===undefined||now-episode.atMs>=policy.episodeForgetMilliseconds)return "closed";
 return now<episode.untilMs?"open":"half-open";
}

/** 🪜️ Reads an episode file (`step untilMs atMs`); anything else is no episode. */
export function parseFleetEpisodeV1(text:string):FleetEpisodeV1|undefined{
 const parts=text.trim().split(/\s+/u).map(Number);
 return parts.length===3&&parts.every(Number.isSafeInteger)&&parts[0]!>=0?Object.freeze({step:parts[0]!,untilMs:parts[1]!,atMs:parts[2]!}):undefined;
}

/** 🚦️ The shared gate of the clients of one machine: the episode lives in `episode` and the probe claim in `probe` of the state directory; after the wait exactly one process claims the probe (an exclusive create, stale after `probeTtlMilliseconds`), all others keep treating the cache as down, so an outage costs one request per rung instead of one per process and per 15 seconds. Never throws. */
export function createFleetProbeGateV1(directory:string,episodeName:string,probeName:string,policy:FleetLadderV1):Readonly<{usable(now?:number):boolean;open(now?:number):boolean;fault(now?:number):void;success():void}>{
 const episodePath=join(directory,episodeName),probePath=join(directory,probeName);
 const read=():FleetEpisodeV1|undefined=>{try{return parseFleetEpisodeV1(readFileSync(episodePath,"utf8"));}catch{return undefined;}};
 const claim=(now:number):boolean=>{
  for(let attempt=0;attempt<2;attempt++){
   try{closeSync(openSync(probePath,"wx"));return true;}catch{
    try{if(now-statSync(probePath).mtimeMs<policy.probeTtlMilliseconds)return false;rmSync(probePath,{force:true});}catch{return false;}
   }
  }
  return false;
 };
 return Object.freeze({
  usable(now=Date.now()){const phase=fleetEpisodePhaseV1(read(),now,policy);return phase==="closed"||(phase==="half-open"&&claim(now));},
  open(now=Date.now()){return fleetEpisodePhaseV1(read(),now,policy)==="open";},
  fault(now=Date.now()){try{mkdirSync(directory,{recursive:true});const next=fleetEpisodeNextV1(read(),now,policy);writeFileSync(episodePath,`${next.step} ${next.untilMs} ${next.atMs}\n`);rmSync(probePath,{force:true});}catch{}},
  success(){try{rmSync(episodePath,{force:true});rmSync(probePath,{force:true});}catch{}}
 });
}
