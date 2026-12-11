import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
/** 📐️ The authored policy of the home image lane budget.
 * @see ./🧬️schema/🔣️.json */
export const HOME_LANES_POLICY_V1=policy;
/** 🏠️ One lane that lives in the home image: its bytes now, the peak its builds reach (or its declared need when none was recorded), whether nothing holds it and when it was last used. */
export type HomeLaneV1=Readonly<{id:string;bytes:number;peakBytes:number;idle:boolean;lastUsedMs:number}>;
/** 📥️ The measured home image: its free bytes, the working set one lane needs and its lanes. */
export type HomeLanesInputV1=Readonly<{homeFreeBytes:number;needBytes:number;lanes:readonly HomeLaneV1[]}>;
/** 🎯️ What the home image does with the next lane: `home` while it can still take the expected growth of every running build plus a lane and the reserve, otherwise `shard` (a new lane is born as an image of its own); `evict` names the idle home lanes to remove, oldest first, until the home image can. */
export type HomeLanesPlanV1=Readonly<{kind:"home"|"shard";growthBytes:number;evict:readonly string[]}>;

/** 🧮️ Counts the growth the running builds of the home image are still going to write (peak minus size, per lane that something holds) against its free bytes, not only the start of the next build, and plans the eviction of idle lanes, least recently used first, until the free bytes less that growth hold one more lane and the reserve. Pure and deterministic.
 * @see ./🧬️schema/🔣️.json */
export function planHomeLanesV1(input:HomeLanesInputV1):HomeLanesPlanV1{
 const growth=input.lanes.filter(lane=>!lane.idle).reduce((sum,lane)=>sum+Math.max(0,lane.peakBytes-lane.bytes),0),want=input.needBytes+policy.reserveBytes;
 let room=input.homeFreeBytes-growth;const evict:string[]=[];
 const idle=input.lanes.filter(lane=>lane.idle&&lane.bytes>=policy.minimumLaneBytes).sort((a,b)=>a.lastUsedMs-b.lastUsedMs||(a.id<b.id?-1:a.id>b.id?1:0));
 for(const lane of idle){if(room>=want)break;evict.push(lane.id);room+=lane.bytes;}
 return Object.freeze({kind:room>=want?"home":"shard",growthBytes:growth,evict:Object.freeze(evict)});
}
