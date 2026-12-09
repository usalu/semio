import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🛂️ The declared numbers of the classes: the least a remote client is charged and the most grants a land gate suspends at once.
 * @see ./🧬️schema/🔣️.json */
export const HOST_CLASSES_POLICY_V1=schema.definitions.Policy.const;
const P=HOST_CLASSES_POLICY_V1;
/** 🥇️ The priority class of a request: `land` (marked by `repo land` from its own context), `agent`, `background`. */
export type HostPriorityClassV1="land"|"agent"|"background";
/** 📍️ Where a job runs: on this machine or on a fleet worker. */
export type HostPlacementV1="local"|"remote";
export type HostClassesLanguageV1="en"|"de";

/** 🧾️ What a grant holds: its declared reservation, where it runs, the measured footprint of its client or tree (`null`: unmeasured), when it was admitted and its class. */
export type PlacedGrantV1=Readonly<{id:string;priorityClass:HostPriorityClassV1;placement:HostPlacementV1;reservedMegabytes:number;measuredMegabytes:number|null;admittedAtMs:number}>;

/** 💳️ The megabytes a grant counts against this machine: a local grant its reservation; a remote one only its measured client footprint, never below `clientFootprintFloorMegabytes` (nothing measured yet counts the floor) and never above its reservation. Integers only. Pure.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function placedChargeMegabytesV1(grant:Pick<PlacedGrantV1,"placement"|"reservedMegabytes"|"measuredMegabytes">,policy:Readonly<{clientFootprintFloorMegabytes:number}>=P):number{
 if(grant.placement==="local")return grant.reservedMegabytes;
 return Math.min(grant.reservedMegabytes,Math.max(policy.clientFootprintFloorMegabytes,grant.measuredMegabytes??0));
}

const RANK:Readonly<Record<HostPriorityClassV1,number>>={land:3,agent:2,background:1};

/** 🔢️ The service order of waiters: land before agent before background, first come first served within a class (ties by id). Pure.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function orderByClassV1<T extends Readonly<{id:string;priorityClass:HostPriorityClassV1;arrivedAtMs:number}>>(waiters:readonly T[]):readonly T[]{
 return [...waiters].sort((a,b)=>RANK[b.priorityClass]-RANK[a.priorityClass]||a.arrivedAtMs-b.arrivedAtMs||(a.id<b.id?-1:a.id>b.id?1:0));
}

/** ⏸️ The grants a land gate suspends to get `needMegabytes` when `spareMegabytes` are free: none when it fits; otherwise the youngest non-land grants (newest first, ties by id) whose charge frees memory, up to `landSuspendLimit`, taken only while together they cover the shortage: when they cannot, none (a suspension that does not admit the gate only stalls work). Pure.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function landSuspensionV1(needMegabytes:number,spareMegabytes:number,grants:readonly PlacedGrantV1[],policy:Readonly<{clientFootprintFloorMegabytes:number;landSuspendLimit:number}>=P):Readonly<{ids:readonly string[];freedMegabytes:number}>{
 if(spareMegabytes>=needMegabytes)return{ids:[],freedMegabytes:0};
 const candidates=grants.filter(grant=>grant.priorityClass!=="land"&&placedChargeMegabytesV1(grant,policy)>0).sort((a,b)=>b.admittedAtMs-a.admittedAtMs||(a.id<b.id?-1:a.id>b.id?1:0)).slice(0,policy.landSuspendLimit);
 const ids:string[]=[];let freed=0;
 for(const grant of candidates){if(spareMegabytes+freed>=needMegabytes)break;ids.push(grant.id);freed+=placedChargeMegabytesV1(grant,policy);}
 return spareMegabytes+freed>=needMegabytes?{ids,freedMegabytes:freed}:{ids:[],freedMegabytes:0};
}

const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));
const texts=(language:HostClassesLanguageV1):Readonly<Record<string,string>>=>schema.definitions.Messages.const[language];

/** 🗣️ The line of a land gate that suspends grants (or finds nothing it may suspend), and the line of a remote-placed grant, in `language`. */
export function describeLandSuspensionV1(language:HostClassesLanguageV1,gate:string,needMegabytes:number,spareMegabytes:number,result:Readonly<{ids:readonly string[];freedMegabytes:number}>,availableMegabytes:number):string{
 return result.ids.length>0?fill(texts(language).suspend!,{gate,need:needMegabytes,spare:spareMegabytes,count:result.ids.length,ids:result.ids.join(", "),freed:result.freedMegabytes}):fill(texts(language).short!,{gate,need:needMegabytes,spare:spareMegabytes,available:availableMegabytes});
}
export const describeRemoteChargeV1=(language:HostClassesLanguageV1,id:string,chargedMegabytes:number,declaredMegabytes:number):string=>fill(texts(language).remote!,{id,charged:chargedMegabytes,declared:declaredMegabytes});
