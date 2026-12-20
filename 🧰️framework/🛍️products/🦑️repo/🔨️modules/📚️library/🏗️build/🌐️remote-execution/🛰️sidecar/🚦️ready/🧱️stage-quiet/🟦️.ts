import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readySettleV1} from "../🌬️source-in-flux/🟦️.ts";

/** 👁️ Records when a stage digest changed and when the stage first became stale. */
export type ReadyStageWatchV1=Readonly<{digest:string;changedMs?:number|undefined;staleSinceMs?:number|undefined}>;

/** 🔭 Updates the digest observation without restarting the staleness bound on each edit. */
export function readyStageWatchV1(previous:ReadyStageWatchV1|undefined,input:Readonly<{digest:string;doneDigest?:string|undefined;now:number}>):ReadyStageWatchV1{
 const{digest,doneDigest,now}=input;
 if(doneDigest===digest)return{digest,changedMs:undefined,staleSinceMs:undefined};
 const changedMs=previous&&previous.digest!==digest?now:previous?.changedMs;
 const previousStaleness=previous?.digest===doneDigest?undefined:previous?.staleSinceMs;
 const staleSinceMs=doneDigest===undefined&&changedMs===undefined?undefined:previousStaleness??now;
 return{digest,changedMs,staleSinceMs};
}

/** ⏳️ Returns the next poll delay while both the quiet and staleness windows remain open. */
export function readyStageQuietV1(input:Readonly<{watch:ReadyStageWatchV1|undefined;now:number}>):number{
 const{watch,now}=input;
 if(watch?.changedMs===undefined||watch.staleSinceMs===undefined)return 0;
 return readySettleV1({changedMs:watch.changedMs,waitingSinceMs:watch.staleSinceMs,now});
}

/** 🗣️ Reports the wait against the schema policy in both supported languages. */
export function readyStageQuietLineV1(stage:string,watch:ReadyStageWatchV1,now:number):string{
 const seconds=Math.floor(Math.max(0,now-(watch.changedMs??now))/1000);
 return Object.values(schema.definitions.WaitingText.const).map(line=>line
  .replace("{stage}",()=>stage)
  .replace("{seconds}",String(seconds))).join(" / ");
}
