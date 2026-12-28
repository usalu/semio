/** 🥵️ Host starved: a run of a speculative stage that ended because the machine's own work held the capacity is no failed attempt, and the loop ends one that the capacity gate takes back over and over. Pure functions over the declared policy.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
import {readyStageFirstErrorV1,readyStageLastLineV1} from "../🔬️stage-cause/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const READY_STARVED_POLICY_V1=schema.definitions.Policy.const;
const policy=READY_STARVED_POLICY_V1;
const expressions=(patterns:readonly string[]):readonly RegExp[]=>patterns.map(pattern=>new RegExp(pattern,"u"));
const PREEMPTED=expressions(policy.preemptionPatterns),WAITING=expressions(policy.waitingPatterns),UNFUNDABLE=expressions(policy.unfundablePatterns);
const plain=(line:string):string=>line.replace(/\u001b\[[0-9;?]*[A-Za-z]/gu,"");
const matches=(line:string,patterns:readonly RegExp[]):boolean=>patterns.some(expression=>expression.test(plain(line)));

/** 🧮️ How often the capacity gate took the grant of the run back in these lines. */
export const readyStarvedPreemptionsV1=(lines:readonly string[]):number=>lines.filter(line=>matches(line,PREEMPTED)).length;

/** ⏳️ Whether the output ends in a wait for host capacity. */
export function readyStarvedWaitingV1(lines:readonly string[]):boolean{
 const last=readyStageLastLineV1(lines);
 return last?.waiting===true&&matches(last.line,WAITING);
}

/** 🛑️ Why the loop ends a running speculative stage itself: `preemptions` or `total` (a preempted or waiting run older than the declared total, waits included), else `null`. */
export function readyStarvedBoundV1(input:Readonly<{preemptions:number;elapsedMs:number;waiting:boolean;totalMilliseconds?:number}>):"preemptions"|"total"|null{
 if(input.preemptions>=policy.preemptionMaximum)return"preemptions";
 return (input.preemptions>0||input.waiting)&&input.elapsedMs>(input.totalMilliseconds??policy.totalMaximumMilliseconds)?"total":null;
}

/** 🥵️ Whether a run that did not pass was starved: a speculative stage that the loop ended at its bound, or whose output holds no real error and either an unfundable plan, a preemption that ended it or a capacity wait it was stopped in. `stopped` says the run did not end by itself. */
export function readyStarvedV1(input:Readonly<{speculative:boolean;lines:readonly string[];exit:number|null;preemptions:number;bound:boolean;stopped:boolean}>):boolean{
 if(!input.speculative)return false;
 if(input.bound)return true;
 if(readyStageFirstErrorV1(input.lines.filter(line=>!matches(line,UNFUNDABLE)))!==null)return false;
 if(input.lines.some(line=>matches(line,UNFUNDABLE)))return true;
 const preempted=input.preemptions>0||readyStarvedPreemptionsV1(input.lines)>0;
 return preempted&&(input.stopped||input.exit===policy.exit)||input.stopped&&readyStarvedWaitingV1(input.lines);
}

/** ⏩️ The wait after the `count`-th starved run in a row: it doubles from the initial wait, grows by up to the jitter share (`unit` in [0,1)) and never exceeds the maximum. */
export function readyStarvedWaitV1(count:number,unit:number):number{
 const base=policy.retryInitialMilliseconds*2**Math.max(0,count-1);
 return Math.min(policy.retryMaximumMilliseconds,Math.round(base*(1+unit*policy.retryJitterBasisPoints/10000)));
}

/** 🧾️ The starved runs of a stage since one of its runs last ended, apart from the attempts. */
export type ReadyStarvationV1=Readonly<{stage:string;count:number;firstMs:number;lastMs:number}>;

/** ➕️ The count after one more starved run of `stage` at `atMs`; another stage starts a new one. */
export function readyStarvationV1(previous:ReadyStarvationV1|undefined,stage:string,atMs:number):ReadyStarvationV1{
 const same=previous?.stage===stage?previous:undefined;
 return Object.freeze({stage,count:(same?.count??0)+1,firstMs:same?.firstMs??atMs,lastMs:atMs});
}

/** 🗣️ The published count with its sentence in English and German. */
export function readyStarvationStatusV1(row:ReadyStarvationV1):ReadyStarvationV1&Readonly<{en:string;de:string}>{
 const fields:Readonly<Record<string,string>>={stage:row.stage,count:String(row.count),first:new Date(row.firstMs).toISOString(),last:new Date(row.lastMs).toISOString()};
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>fields[key]??"");
 return Object.freeze({...row,en:fill(policy.texts.waited.en),de:fill(policy.texts.waited.de)});
}

/** 🧷️ The failure a starved run leaves: a failure of the same stage and digest that already degrades the worker stays as it is and only waits longer, else the starved record; `count` is the starved runs in a row. */
export function readyStarvedFailureV1<Failure extends Readonly<{stage:string;digest:string;code:string;atMs:number;nextAttemptMs:number}>>(input:Readonly<{previous:Failure|null;next:Failure;count:number;degradingCodes:readonly string[];unit:number}>):Failure{
 const {previous,next}=input,nextAttemptMs=next.atMs+readyStarvedWaitV1(input.count,input.unit);
 const kept=previous!==null&&previous.stage===next.stage&&previous.digest===next.digest&&input.degradingCodes.includes(previous.code);
 return {...kept?previous:next,nextAttemptMs};
}
