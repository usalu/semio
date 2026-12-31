/** 🚑️ Early repair: a stage whose missing need withholds a capability does not wait without end for the files the replica has still to apply. Pure functions over the declared policy.
 * @see ./🧬️schema/🔣️.json
 * @see ../🧬️schema/🔣️.json `Policy` `DegradedPolicy`
 * @see ./🐍️.py */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import shared from "../🧬️schema/🔣️.json" with {type:"json"};

const P={...shared.definitions.Policy.const,...schema.definitions.Policy.const},needs=shared.definitions.DegradedPolicy.const.needs;

/** 🧾️ A wait for files as the role keeps it in its local state, so a restart does not begin it anew: the stage, since when it waits and when a turn last saw it waiting. */
export type ReadyRepairWaitV1=Readonly<{stage:string;sinceMs:number;seenMs:number}>;

/** 🧾️ The wait to keep (`undefined` when nothing waits for a repair) and whether the stage now runs although files still wait. */
export type ReadyEarlyRepairV1=Readonly<{waiting:ReadyRepairWaitV1|undefined;due:boolean;untilMs?:number}>;

/** ⏳️ The wait of a repair: it counts while the need named like the stage is missing and fewer than `replicaBacklogEvents` files wait, without a break. The stage is due after `repairBacklogWaitMaximumMilliseconds`; after `failures` early runs that failed that wait doubles from the second one on, up to `backoffMaximumMilliseconds`. A kept wait counts on only for its own stage, seen at most `repairWaitGapMaximumMilliseconds` ago, with times a clock can have given (not after `now`, not after each other). While the need has no probe answer yet the kept wait stays as it is. A larger backlog (a machine that just joined) has no limit. A pure function.
 * @see ./🧪️vectors.json the shared vectors */
export function readyEarlyRepairV1(input:Readonly<{stage:string;probes:Readonly<Record<string,string|null>>|undefined;backlog:number|null;waiting:ReadyRepairWaitV1|undefined;failures:number;now:number}>):ReadyEarlyRepairV1{
 const fault=input.probes?.[input.stage],none=Object.freeze({waiting:undefined,due:false});
 if(input.backlog===null||input.backlog>=P.replicaBacklogEvents||fault===null)return none;
 if(fault===undefined)return Object.freeze({waiting:input.waiting,due:false});
 const kept=input.waiting,counts=kept!==undefined&&kept.stage===input.stage&&kept.sinceMs<=kept.seenMs&&kept.seenMs<=input.now&&input.now-kept.seenMs<=P.repairWaitGapMaximumMilliseconds,sinceMs=counts?kept.sinceMs:input.now;
 const limit=Math.min(P.backoffMaximumMilliseconds,P.repairBacklogWaitMaximumMilliseconds*2**Math.max(0,input.failures-1));
 return Object.freeze({waiting:Object.freeze({stage:input.stage,sinceMs,seenMs:input.now}),due:input.now-sinceMs>=limit,untilMs:sinceMs+limit});
}

/** 🧷️ The probe answers while the result of an early run is unconfirmed: once the inputs of that stage changed again, its need counts as missing whatever its probe says, since a probe cannot tell the packages of an older lock file from the right ones. A pure function.
 * @see ./🧪️vectors.json the shared vectors */
export function readyUnconfirmedProbesV1(input:Readonly<{probes:Readonly<Record<string,string|null>>|undefined;early:string|undefined;stale:boolean}>):Readonly<Record<string,string|null>>|undefined{
 if(input.early===undefined||!input.stale||!Object.hasOwn(needs,input.early))return input.probes;
 return{...input.probes,[input.early]:input.probes?.[input.early]??`${P.repairUnconfirmed.en} / ${P.repairUnconfirmed.de}`};
}

type ReadyWordsV1=Readonly<{code:string;en:string;de:string}>;
/** 🕰️ What the loop knows about the wait of this turn: the reason to stand in when the record would have none, the files that wait and, while a limit runs, its end. */
export type ReadyWaitV1=Readonly<{fallback:ReadyWordsV1;files:number|null;untilMs:number|undefined}>;

/** 🪧️ What a worker that stays ready says it waits for. The ready record drops the refusal of a wait, so the wait is added to the texts of its `reason`; the code stays the one the record would have had, so every reader of an older schema still accepts it. Only the waits of `shownWaitCodes`; each text is bounded to `tailCharacters` and keeps the wait whole. A pure function.
 * @see ./🧪️vectors.json the shared vectors */
export function readyShownWaitV1<Patch extends Readonly<{state?:string;ready?:boolean;refusal?:ReadyWordsV1|null;reason?:unknown;degraded?:unknown}>>(wanted:Patch,shown:Patch,wait:ReadyWaitV1):Patch{
 const refusal=wanted.refusal;
 if(refusal==null||wanted.state!=="waiting"&&wanted.state!=="observing"||shown.ready!==true||shown.degraded==null||!(P.shownWaitCodes as readonly string[]).includes(refusal.code))return shown;
 const had=(shown.reason as ReadyWordsV1|null|undefined)??wait.fallback,say=(language:"en"|"de"):string=>{
  const texts=P.waitTexts[language],cause=refusal.code==="replica-catching-up"&&wait.files!==null?texts.files.replace("{files}",String(wait.files))+(wait.untilMs===undefined?"":texts.until.replace("{time}",new Date(wait.untilMs).toISOString().slice(11,16))):texts.other.replace("{cause}",refusal[language]);
  const tail=[...`; ${cause}`].slice(0,P.tailCharacters);
  return[...had[language]].slice(0,P.tailCharacters-tail.length).join("")+tail.join("");
 };
 return{...shown,reason:{code:had.code,en:say("en"),de:say("de")}};
}