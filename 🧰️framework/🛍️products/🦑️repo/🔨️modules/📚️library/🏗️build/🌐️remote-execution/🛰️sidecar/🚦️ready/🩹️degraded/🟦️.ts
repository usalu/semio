import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const READY_DEGRADED_POLICY_V1=Object.freeze(schema.definitions.DegradedPolicy.const);
const P=READY_DEGRADED_POLICY_V1,rows=P.stages as Readonly<Record<string,Readonly<{skips:readonly string[];withholds:readonly string[]}>>>,order=P.capabilities as readonly string[],immediate=P.immediateCodes as readonly string[];

/** 🩹️ The typed degraded readiness of a worker that stays ready on its installed `repo` while a stage keeps failing: the failed stage, its first fault line, the capabilities no request may be given, the stages that wait for the failed one and when the background retry is due, in English and German.
 * @see ../🧬️schema/🔣️.json */
export type ReadyDegradedV1=Readonly<{stage:string;fault:string|null;attempts:number;capabilitiesWithheld:readonly string[];skippedStages:readonly string[];nextAttemptMs:number|null;en:string;de:string}>;

/** 🧾️ What decides degraded readiness: the stages of the plan in order with whether each is current, the recorded failure, the failed attempts so far, whether the installed `repo` is verified (it completed before and is on disk) and the clock. */
export type ReadyDegradedInputV1=Readonly<{stages:readonly Readonly<{name:string;current:boolean}>[];failure:Readonly<{stage:string;code:string;nextAttemptMs:number;fault?:string|null;atMs?:number}>|null;attempts:number;repoVerified:boolean;now:number;held?:boolean;probes?:Readonly<Record<string,string|null>>}>;

/** 🧮️ The verdict of one turn: the record to publish, the stages blocked by the failure (the failed one and those that wait for it) and whether the background retry of the failed stage is due. */
export type ReadyDegradedVerdictV1=Readonly<{record:ReadyDegradedV1;blocked:readonly string[];retryDue:boolean}>;

/** 📣️ What a worker publishes: whether it is ready, its degraded record and the stage that runs next (`null` when nothing is left to run). */
export type ReadyPublicationV1=Readonly<{ready:boolean;degraded:ReadyDegradedV1|null;next:string|null}>;

const say=(language:"en"|"de",key:"degraded"|"held",fields:Readonly<Record<string,string>>):string=>(P.texts[language][key] as string).replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");

/** 🩹️ Whether a failing stage lets the worker stay ready: the failure is a real stage failure (`codes`), the stage has a row in `stages`, it failed `attemptsBeforeDegraded` times and the installed `repo` is verified. A pure function.
 * @see ./🐍️.py the independent reading
 * @see ./🧪️vectors.json the shared vectors */
export function readyDegradedV1(input:ReadyDegradedInputV1):ReadyDegradedVerdictV1|null{
 const failure=input.failure;
 if(failure===null||!input.repoVerified||!(P.codes as readonly string[]).includes(failure.code)||input.attempts<(immediate.includes(failure.code)?1:P.attemptsBeforeDegraded))return null;
 const row=rows[failure.stage];
 if(row===undefined||input.stages.every(stage=>stage.name!==failure.stage||stage.current))return null;
 const held=input.held===true,probes=held?input.probes:undefined,withheld=order.filter(name=>row.withholds.includes(name)&&(probes===undefined||probes[name]!==null)),skipped=input.stages.map(stage=>stage.name).filter(name=>row.skips.includes(name));
 const fields=(language:"en"|"de"):Record<string,string>=>({stage:failure.stage,attempts:String(input.attempts),fault:failure.fault??"?",date:failure.atMs===undefined?"?":new Date(failure.atMs).toISOString().slice(0,10),withheld:withheld.length===0?P.texts[language].none:withheld.map(name=>probes?.[name]==null?name:`${name}: ${probes[name]}`).join(", ")});
 const key=held?"held":"degraded",nextAttemptMs=held?null:failure.nextAttemptMs;
 return Object.freeze({record:Object.freeze({stage:failure.stage,fault:failure.fault??null,attempts:input.attempts,capabilitiesWithheld:withheld,skippedStages:skipped,nextAttemptMs,en:say("en",key,fields("en")),de:say("de",key,fields("de"))}),blocked:[failure.stage,...skipped],retryDue:!held&&failure.nextAttemptMs<=input.now});
}

/** 📣️ The readiness a worker publishes from its stage states: without degraded readiness it is ready when every stage is current and runs the first stale one next; with it the blocked stages do not count, the worker is ready when every other stage is current, runs the first other stale stage and runs the failed stage when its retry is due. A pure function.
 * @see ./🐍️.py the independent reading
 * @see ./🧪️vectors.json the shared vectors */
export function readyPublicationV1(input:ReadyDegradedInputV1):ReadyPublicationV1{
 const stale=input.stages.filter(stage=>!stage.current).map(stage=>stage.name),verdict=readyDegradedV1(input);
 if(verdict===null)return Object.freeze({ready:stale.length===0,degraded:null,next:stale[0]??null});
 const rest=stale.filter(name=>!verdict.blocked.includes(name));
 return Object.freeze({ready:rest.length===0,degraded:verdict.record,next:verdict.retryDue?input.stages.find(stage=>!stage.current)!.name:rest[0]??null});
}

/** 🧱️ The stages a failing stage blocks: the stage itself and the stages that wait for it. A pure function.
 * @see ../🧬️schema/🔣️.json */
export const readyDegradedBlockedV1=(stage:string):readonly string[]=>rows[stage]===undefined?[]:[stage,...rows[stage]!.skips];

/** 🚦️ Whether a request for `capability` may be given to a worker that published `withheld`. A pure function.
 * @see ./🧪️vectors.json the shared vectors */
export const readyCapabilityAdmittedV1=(withheld:readonly string[]|null|undefined,capability:string):boolean=>order.includes(capability)&&(withheld==null||!withheld.includes(capability));

/** 📖️ The capabilities a readiness record withholds (`degraded.capabilitiesWithheld`); none for a record without them or an unreadable one. */
export function readyWithheldOfV1(status:unknown):readonly string[]{
 const list=(status as {degraded?:{capabilitiesWithheld?:unknown}|null}|null|undefined)?.degraded?.capabilitiesWithheld;
 return Array.isArray(list)?list.filter((name):name is string=>typeof name==="string"&&order.includes(name)):[];
}
