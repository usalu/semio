import {processHolderAliveV1,type ProcessIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import type {CasGuardV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import type {CasCollectionV1} from "../../../../🗄️cas/🧹️collector/🟦️.ts";
import {casTextV1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {sleep} from "../../🧰️shared/🟦️.ts";

/** 🔁️ What the successor of a hand-over does once it serves: waits, at most `waitMilliseconds`, until the process it replaces is gone (only then is that one's last row written and its collection lock free), then asks the guard once to take up a collection that was cut short or a mark that is passed, and waits for what that starts. The signal ends the wait and the collection. Answers the collection it started, else `undefined`.
 * @see ./🧪️tests/🔣️.json */
export async function takeUpCacheCollectionV1(options:Readonly<{guard:Pick<CasGuardV1,"takeUp">;predecessor:ProcessIdentityV1|undefined;signal:AbortSignal;pollMilliseconds:number;waitMilliseconds:number;say(line:string):void;alive?(holder:ProcessIdentityV1):boolean;now?():number}>):Promise<CasCollectionV1|undefined>{
 const{guard,predecessor,signal,say}=options,now=options.now??Date.now,alive=options.alive??(holder=>processHolderAliveV1(holder)),began=now();
 const both=(key:"takeUpCut"|"takeUpMark"|"takeUpPredecessorStays",values:Readonly<Record<string,number>>):string=>casTextV1(key,"en",values)+" / "+casTextV1(key,"de",values);
 while(!signal.aborted&&predecessor!==undefined&&alive(predecessor)){
  if(now()-began>=options.waitMilliseconds){say(both("takeUpPredecessorStays",{seconds:Math.round(options.waitMilliseconds/1000)}));return undefined;}
  await sleep(options.pollMilliseconds,signal);
 }
 if(signal.aborted)return undefined;
 const taken=await guard.takeUp(signal);
 if(taken===undefined)return undefined;
 const gib=(bytes:number):number=>Math.round(bytes/1073741824*100)/100;
 say(both(taken.reason==="cut-short"?"takeUpCut":"takeUpMark",{usedGib:gib(taken.usedBytes??0),arrivingGib:gib(taken.incomingBytes)}));
 return taken.collection;
}
