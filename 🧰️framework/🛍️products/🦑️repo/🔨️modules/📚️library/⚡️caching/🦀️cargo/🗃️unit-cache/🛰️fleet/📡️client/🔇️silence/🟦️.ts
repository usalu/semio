import {appendFileSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tryClaimV1,type ClaimV1} from "../../../🔒️lock/🟦️.ts";
import {fleetEpisodeNextV1,fleetEpisodePhaseV1,parseFleetEpisodeV1,type FleetEpisodeV1,type FleetLadderV1} from "../🪜️ladder/🟦️.ts";

/** 🔇️ The numbers of a silent server, see `../../🧬️schema/🔣️.json` (`lookup`), and the names of its three files. */
export type FleetSilencePolicyV1=Readonly<{silentAfter:number;silentPauseMilliseconds:readonly number[];slowForgetMilliseconds:number;forgetMilliseconds:number}>;
export type FleetSilenceNamesV1=Readonly<{episode:string;run:string;probe:string}>;
/** 🔇️ What one lookup may do: ask as usual, ask as the one witness or probe (`probe`, released by the caller), or not ask at all. */
export type FleetSilenceAdmissionV1=Readonly<{skip:boolean;probe?:ClaimV1}>;

/** 🤐️ What the lookups of one machine know about a server that answers none of them. Unanswered lookups in a row are noted, and after the first one one lookup at a time is the witness that waits long, until the run holds one silent witness; a run with a silent witness and enough lookups unanswered starts a pause. During a pause nothing is asked; after it one probe at a time asks, and its silence starts the next, longer pause. Any answer forgets everything. The caller gives the time, so the rule runs on any clock. Never throws.
 * @see ../🐢️slow/🧪️tests/🔣️.json */
export function createFleetSilenceV1(directory:string,names:FleetSilenceNamesV1,policy:FleetSilencePolicyV1):Readonly<{admit(now:number):FleetSilenceAdmissionV1;unanswered(probe:boolean,now:number):void;answered():void}>{
 const episodePath=join(directory,names.episode),runPath=join(directory,names.run),ladder:FleetLadderV1={ladderMilliseconds:policy.silentPauseMilliseconds,episodeForgetMilliseconds:policy.forgetMilliseconds,probeTtlMilliseconds:0};
 const episode=():FleetEpisodeV1|undefined=>{try{return parseFleetEpisodeV1(readFileSync(episodePath,"utf8"));}catch{return undefined;}};
 const run=(now:number):Readonly<{count:number;witnessed:boolean}>=>{try{const lines=readFileSync(runPath,"utf8").split("\n").filter(Boolean);if(lines.length&&now-parseInt(lines[lines.length-1]!,10)<policy.slowForgetMilliseconds)return {count:lines.length,witnessed:lines.some(line=>line.endsWith(" w"))};}catch{}return {count:0,witnessed:false};};
 const probe=():ClaimV1|undefined=>tryClaimV1(directory,names.probe);
 return Object.freeze({
  admit(now){
   try{
    const held=episode(),phase=fleetEpisodePhaseV1(held,now,ladder);
    if(phase==="open")return {skip:true};
    if(phase==="half-open"){const claim=probe();return claim?{skip:false,probe:claim}:{skip:true};}
    const seen=run(now);
    if(seen.count&&!seen.witnessed){const claim=probe();if(claim)return {skip:false,probe:claim};}
   }catch{}
   return {skip:false};
  },
  unanswered(isProbe,now){
   try{
    mkdirSync(directory,{recursive:true});
    const held=episode(),closed=fleetEpisodePhaseV1(held,now,ladder)==="closed",seen=run(now);
    if(closed?(isProbe||seen.witnessed)&&seen.count+1>=policy.silentAfter:isProbe){const next=fleetEpisodeNextV1(closed?undefined:held,now,ladder);writeFileSync(episodePath,`${next.step} ${next.untilMs} ${next.atMs}\n`);rmSync(runPath,{force:true});}
    else if(closed){const line=now+(isProbe?" w":"")+"\n";if(seen.count)appendFileSync(runPath,line);else writeFileSync(runPath,line);}
   }catch{}
  },
  answered(){try{rmSync(episodePath,{force:true});rmSync(runPath,{force:true});}catch{}}
 });
}
