import {join} from "node:path";
import {claimHolderV1} from "../../🔒️lock/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";

const layout=UNIT_CACHE_POLICY_V1.layout,pattern=/^([a-z0-9]{1,12}):([1-9][0-9]*):([0-9]+)$/u;
/** 🔐️ The environment variable that carries the stamp of the lane claim a build runs under to every process of the build (the compiler wrappers included). */
export const LANE_OWNER_VARIABLE_V1="SEMIO_UNIT_CACHE_LANE_OWNER";
/** 🪪️ Who took the claim of a lane: the lane and the process (pid and creation time) that holds it for its build. */
export type LaneOwnerStampV1=Readonly<{lane:string;pid:number;startMs:number}>;
/** ⚖️ Whether a writer may write into the lane: `owned` the claim is held by the stamped process, `foreign` another process holds it, `unclaimed` nobody holds it any more (its owner is gone or lost it while children write on), `unstamped` the writer carries no stamp (a lane that is not pooled) and nothing is fenced. */
export type LaneOwnershipV1="owned"|"foreign"|"unclaimed"|"unstamped";

/** 🧾️ The text of a stamp, `<lane>:<pid>:<creation time>`. */
export const laneOwnerTextV1=(stamp:LaneOwnerStampV1):string=>stamp.lane+":"+stamp.pid+":"+stamp.startMs;

/** 🔎️ Reads a stamp from its text; `undefined` for text that names no lane, pid and creation time. */
export function parseLaneOwnerV1(text:string|undefined):LaneOwnerStampV1|undefined{
 const found=text===undefined?null:pattern.exec(text);
 return found===null?undefined:Object.freeze({lane:found[1]!,pid:Number(found[2]),startMs:Number(found[3])});
}

/** ⚖️ The verdict on a stamp against the holder of the lane claim. Pure. */
export function laneOwnershipV1(stamp:LaneOwnerStampV1|undefined,holder:Readonly<{pid:number;startMs:number}>|undefined):LaneOwnershipV1{
 if(stamp===undefined)return"unstamped";
 if(holder===undefined)return"unclaimed";
 return holder.pid===stamp.pid&&holder.startMs===stamp.startMs?"owned":"foreign";
}

/** 👁️ The verdict for a lane of a cache root as the claim file says it right now; reads only. */
export function laneOwnershipOfV1(root:string,stamp:LaneOwnerStampV1):LaneOwnershipV1{return laneOwnershipV1(stamp,claimHolderV1(join(root,layout.locks),"lane-"+stamp.lane));}

/** 🛑️ A writer found the lane claim lost: nothing may be written into the lane. */
export class LaneLostErrorV1 extends Error{
 readonly verdict:"foreign"|"unclaimed";
 constructor(lane:string,verdict:"foreign"|"unclaimed"){
  super(verdict==="foreign"
   ?`The claim of lane ${lane} was taken by another process; this build stops writing into it so that it never edits files that another build uses / Der Claim der Spur ${lane} liegt bei einem anderen Prozess; dieser Build schreibt nicht mehr hinein, damit er keine Dateien ändert, die ein anderer Build nutzt`
   :`The claim of lane ${lane} is no longer held by the process that took it for this build; this build stops writing into it / Der Claim der Spur ${lane} wird nicht mehr von dem Prozess gehalten, der ihn für diesen Build genommen hat; dieser Build schreibt nicht mehr hinein`);
  this.name="LaneLostErrorV1";this.verdict=verdict;
 }
}

/** 🔐️ The fence of every writer into a pooled lane: throws `LaneLostErrorV1` unless the claim of the lane the environment stamps is held by the stamped process. An environment without a stamp is not fenced.
 * @see ../🏊️pool/🟦️.ts */
export function assertLaneOwnedV1(root:string,environment:Readonly<Record<string,string|undefined>>):void{
 const stamp=parseLaneOwnerV1(environment[LANE_OWNER_VARIABLE_V1]);
 if(stamp===undefined)return;
 const verdict=laneOwnershipOfV1(root,stamp);
 if(verdict==="foreign"||verdict==="unclaimed")throw new LaneLostErrorV1(stamp.lane,verdict);
}
