import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⚖️ The authored wait policy: how long a lane waits for a unit that a peer already compiles, in proportion to the unit's own measured compile time.
 * @see ./🧬️schema/🔣️.json */
export const UNIT_WAIT_POLICY_V1=schema.definitions.Policy.const;
const policy=UNIT_WAIT_POLICY_V1,messages=schema.definitions.Messages.const as Record<string,Record<"en"|"de",string>>;

/** 📏️ The bounds of one kind of wait: the wait lasts `factor` times the expected compile time, never less than `minimumMilliseconds` and never more than `maximumMilliseconds`; `defaultExpectedMilliseconds` stands in when nothing was measured. */
export type WaitLimitsV1=Readonly<{minimumMilliseconds:number;maximumMilliseconds:number;factor:number;defaultExpectedMilliseconds:number}>;
/** 🧮️ What the wait-or-compile decision sees: the time already waited, the compile time this machine measured for the unit (`ownCostMs`), the time the holder announced (`holderExpectedMs`) and the one of the two that sizes the bound (`expectedMs`). */
export type WaitInputV1=Readonly<{waitedMs:number;expectedMs?:number|undefined;ownCostMs?:number|undefined;holderExpectedMs?:number|undefined;limits:WaitLimitsV1}>;
/** ⚖️ The answer: keep waiting, or compile here for the named reason (`bound` the wait ran out, `holder-slower-than-own` the holder expects to need longer than a compile here plus the fetch). */
export type WaitDecisionV1=Readonly<{action:"wait"|"compile";reason:"waiting"|"bound"|"holder-slower-than-own";boundMs:number}>;

/** 🏠️ The limits of a wait for a peer lane of this machine. */
export const machineWaitLimitsV1:WaitLimitsV1=Object.freeze({minimumMilliseconds:policy.machine.minimumMilliseconds,maximumMilliseconds:policy.machine.maximumMilliseconds,factor:policy.machine.costFactor,defaultExpectedMilliseconds:policy.machine.defaultExpectedMilliseconds});

/** ⌛️ The longest wait for a unit of the expected compile time. */
export function unitWaitBoundV1(limits:WaitLimitsV1,expectedMs:number|undefined):number{
 return Math.min(limits.maximumMilliseconds,Math.max(limits.minimumMilliseconds,Math.ceil(limits.factor*(expectedMs??limits.defaultExpectedMilliseconds))));
}

/** ⚖️ Waits while the holder can finish sooner than this lane could compile the unit and the bound is not spent; otherwise compiles here, so no chain of waits can last longer than one bound.
 * @see ./🧬️schema/🔣️.json */
export function unitWaitDecisionV1(input:WaitInputV1):WaitDecisionV1{
 const boundMs=unitWaitBoundV1(input.limits,input.expectedMs);
 if(input.ownCostMs!==undefined&&input.holderExpectedMs!==undefined&&input.holderExpectedMs>input.ownCostMs+policy.fleet.overheadMilliseconds)return{action:"compile",reason:"holder-slower-than-own",boundMs};
 return input.waitedMs>=boundMs?{action:"compile",reason:"bound",boundMs}:{action:"wait",reason:"waiting",boundMs};
}

/** 🗣️ One bilingual line (English / German) of the wait catalogue. */
export function unitWaitTextV1(kind:"waiting"|"gaveUp",values:Readonly<Record<string,string|number>>):string{
 return (["en","de"] as const).map(language=>messages[kind]![language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""))).join(" / ");
}

/** 🪪️ Names a claim holder for people: the process, its note (lane and crate) and how long it has held the claim. */
export function unitWaitHolderV1(holder:Readonly<{pid:number;atMs:number;note?:string}>|undefined,nowMs:number):string{
 return holder===undefined?"a peer lane":`pid ${holder.pid}${holder.note?` (${holder.note})`:""} since ${Math.max(0,Math.round((nowMs-holder.atMs)/1000))} s`;
}
