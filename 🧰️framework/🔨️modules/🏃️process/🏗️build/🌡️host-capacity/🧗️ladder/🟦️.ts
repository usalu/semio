import {requireHostCapacityV1,type HostClassPreemptPolicyV1,type HostGrantV1} from "../📏️decision/🟦️.ts";
import hostSchema from "../🧬️schema/🔣️.json" with {type:"json"};

const ladder=hostSchema.definitions.Protocol.const.ladder as Readonly<Record<HostLadderClassV1,string>>;
/** 🗂️ Names the grant ladder sidecar using the shared ledger protocol. */
export const HOST_GRANT_LADDER_SUFFIX_V1=hostSchema.definitions.Protocol.const.ladderSuffix;
/** 🧗️ The four classes of the machine from the most to the least served: `critical` (a top mark or the install class), `interactive`, `batch` and `speculative` (work nobody waits for). */
export type HostLadderClassV1="critical"|"interactive"|"batch"|"speculative";
/** 🧗️ The classes in service order. */
export const HOST_LADDER_V1:readonly HostLadderClassV1[]=Object.freeze(["critical","interactive","batch","speculative"]);
/** ⏸️ What a class takes from a grant of a lower class: stop its process tree (`pause`) or cancel it with a notice (`cancel`). */
export type HostLadderActionV1="pause"|"cancel";
/** 🧾️ One grant as the preemption sees it (`Grant` of the schema). */
export type HostLadderGrantV1=Readonly<{id:string;class:HostLadderClassV1;pausable:boolean;paused:boolean;admittedAtMs:number;chargedMegabytes:number;cpu:number}>;
/** 📋️ Everything the preemption reads (`Facts` of the schema). */
export type HostLadderFactsV1=Readonly<{spareMegabytes:number;needMegabytes:number;missingCores:number;class:HostLadderClassV1;waitedMilliseconds:number;grants:readonly HostLadderGrantV1[]}>;
/** 🎯️ One grant a higher class takes back and how. */
export type HostLadderVictimV1=Readonly<{id:string;action:HostLadderActionV1;releasedMegabytes:number;releasedCores:number}>;
/** ⚖️ The answer of the preemption (`Verdict` of the schema): nothing and why, or the victims. */
export type HostLadderVerdictV1=Readonly<{kind:"none";reason:"disabled"|"class"|"young"|"fits"|"short"}>|Readonly<{kind:"preempt";victims:readonly HostLadderVictimV1[];releasedMegabytes:number;releasedCores:number}>;
/** ▶️ The answer of the resume rule (`ResumeVerdict` of the schema). */
export type HostLadderResumeV1=Readonly<{resume:boolean;reason:"served"|"limit"|"holding"}>;

/** 🧗️ The class a stored priority belongs to (`Protocol.ladder` of the schema: `top` is critical); `undefined` for the `lent` class of another machine and for any unknown name. A pure function.
 * @see ../🧪️tests/🧗️ladder/🐍️.py */
export function hostLadderClassV1(priority:string|undefined):HostLadderClassV1|undefined{
 return HOST_LADDER_V1.find(name=>ladder[name]===priority);
}

/** 🔢️ The place of a class on the ladder, 0 for the most served. */
export const hostLadderRankV1=(name:HostLadderClassV1):number=>HOST_LADDER_V1.indexOf(name);

/** ⏸️ Which grants a waiting request of a higher class takes back: only a request of the class `critical` or `interactive` that waited `wait.classPreempt.afterMilliseconds` for memory or a core, only grants of the class `speculative` (never any other class, never a grant it does not lack anything for), youngest first (it lost the least) and at most `victimLimit`, as many as it takes for the request to fit. A shortage of memory is relieved by `cancel` only (a stop frees none: its pages stay resident); a shortage of cores only by `pause` when the grant declared itself pausable, else by `cancel`; a grant that is paused already frees no core and is cancelled only for memory. A cancellation that cannot admit the request alone is never started (`short`): it would lose work and change nothing. A pure function that every language ports as written.
 * @see ./🧬️schema/🔣️.json
 * @see ../🧪️tests/🧗️ladder/🐍️.py */
export function planHostClassPreemptionV1(rule:HostClassPreemptPolicyV1|undefined,facts:HostLadderFactsV1):HostLadderVerdictV1{
 if(rule===undefined)return{kind:"none",reason:"disabled"};
 if(facts.class!=="critical"&&facts.class!=="interactive")return{kind:"none",reason:"class"};
 if(facts.waitedMilliseconds<rule.afterMilliseconds)return{kind:"none",reason:"young"};
 let memory=Math.max(0,facts.needMegabytes-facts.spareMegabytes),cores=Math.max(0,facts.missingCores);
 if(memory===0&&cores===0)return{kind:"none",reason:"fits"};
 const victims:HostLadderVictimV1[]=[];
 const candidates=facts.grants.filter(grant=>grant.class==="speculative").sort((left,right)=>right.admittedAtMs-left.admittedAtMs||(left.id<right.id?-1:left.id>right.id?1:0));
 for(const grant of candidates){
  if(memory===0&&cores===0)break;
  if(victims.length>=rule.victimLimit)break;
  if(memory===0&&(grant.paused||grant.cpu===0))continue;
  const action:HostLadderActionV1=memory>0||!grant.pausable?"cancel":"pause",megabytes=action==="cancel"?grant.chargedMegabytes:0,freed=grant.paused?0:grant.cpu;
  victims.push(Object.freeze({id:grant.id,action,releasedMegabytes:megabytes,releasedCores:freed}));
  memory=Math.max(0,memory-megabytes);cores=Math.max(0,cores-freed);
 }
 if(memory>0||cores>0)return{kind:"none",reason:"short"};
 return Object.freeze({kind:"preempt",victims:Object.freeze(victims),releasedMegabytes:victims.reduce((sum,row)=>sum+row.releasedMegabytes,0),releasedCores:victims.reduce((sum,row)=>sum+row.releasedCores,0)});
}

/** ▶️ Whether a grant paused for a higher class continues: when the request that paused it was admitted or is gone (`served`), and after `wait.classPreempt.pauseMaximumMilliseconds` at the latest (`limit`), so a stop never outlives its cause or a dead waiter. A pure function.
 * @see ../🧪️tests/🧗️ladder/🐍️.py */
export function resumeHostClassPauseV1(rule:HostClassPreemptPolicyV1,facts:Readonly<{pausedMilliseconds:number;served:boolean}>):HostLadderResumeV1{
 if(facts.served)return{resume:true,reason:"served"};
 return facts.pausedMilliseconds>=rule.pauseMaximumMilliseconds?{resume:true,reason:"limit"}:{resume:false,reason:"holding"};
}

/** 📎️ What the ladder keeps beside a grant row (`GrantLadder` of the schema, the sidecar `<id>.ladder`). */
export type HostGrantLadderV1=Readonly<{priority?:"speculative";pausable?:true;heavy?:true;servingSinceMs?:number}>;

/** ✂️ Splits a grant into the row an older process reads and the ladder sidecar: a speculative grant keeps `batch` in its row. */
export function splitHostGrantLadderV1(grant:HostGrantV1):Readonly<{row:HostGrantV1;ladder:HostGrantLadderV1|undefined}>{
 const {pausable,heavy,servingSinceMs,...rest}=grant,speculative=grant.priority==="speculative",ladder:HostGrantLadderV1={...speculative?{priority:"speculative" as const}:{},...pausable===true?{pausable:true as const}:{},...heavy===true?{heavy:true as const}:{},...servingSinceMs===undefined?{}:{servingSinceMs}};
 return{row:speculative?{...rest,priority:"batch"}:rest,ladder:Object.keys(ladder).length===0?undefined:ladder};
}

/** 🧷️ Merges the ladder sidecar into the row the decision reads; the inverse of {@link splitHostGrantLadderV1}. */
export function mergeHostGrantLadderV1(row:HostGrantV1,ladder:HostGrantLadderV1|undefined):HostGrantV1{
 return ladder===undefined?row:{...row,...ladder.priority===undefined?{}:{priority:ladder.priority},...ladder.pausable===undefined?{}:{pausable:ladder.pausable},...ladder.heavy===undefined?{}:{heavy:ladder.heavy},...ladder.servingSinceMs===undefined?{}:{servingSinceMs:ladder.servingSinceMs}};
}

/** 🔒️ Requires a grant to be a closed `Grant` once its ladder declarations are set aside (they live in the `GrantLadder` sidecar). */
export function requireHostGrantV1(value:Readonly<Record<string,unknown>>):HostGrantV1{
 const {row,ladder}=splitHostGrantLadderV1(value as unknown as HostGrantV1);
 return mergeHostGrantLadderV1(requireHostCapacityV1<HostGrantV1>("Grant",row),ladder);
}

/** 🍽️ Whether a grant may be marked serving now: a resident service (operation `interactive-service`) that is not lent and not serving yet; the verdict of the `<id>.serve` marker for every holder, in both languages.
 * @see ../🧪️tests/🍽️serve-marker/🔣️.json */
export function hostGrantMayServeV1(grant:Readonly<Pick<HostGrantV1,"operation"|"lentSinceMs"|"servingSinceMs">>):boolean{
 return grant.operation==="interactive-service"&&grant.lentSinceMs===undefined&&grant.servingSinceMs===undefined;
}
