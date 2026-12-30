import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const READY_DEGRADED_POLICY_V1=Object.freeze(schema.definitions.DegradedPolicy.const);
const P=READY_DEGRADED_POLICY_V1,rows=P.stages as Readonly<Record<string,Readonly<{skips:readonly string[];withholds:readonly string[]}>>>,order=P.capabilities as readonly string[],immediate=P.immediateCodes as readonly string[];

/** 🩹️ The typed degraded readiness of a worker that serves on its installed `repo` while a stage is held or keeps failing: that stage, its first fault line, the capabilities no request may be given, the stages that wait for it, when the background retry is due and the first thing that is missing, in English and German.
 * @see ../🧬️schema/🔣️.json */
export type ReadyDegradedV1=Readonly<{stage:string;fault:string|null;attempts:number;capabilitiesWithheld:readonly string[];skippedStages:readonly string[];nextAttemptMs:number|null;missing:string|null;en:string;de:string}>;

/** 🧾️ What decides degraded readiness: the stages of the plan in order with whether each is current, the recorded failure, the failed attempts so far, whether the installed `repo` is verified (it completed before and is on disk), the clock, the stale held stage with the reason of its hold, the probe fault of every need that answered (`null` for a passed probe) and the capabilities the worker offered when this readiness role started. */
export type ReadyDegradedInputV1=Readonly<{stages:readonly Readonly<{name:string;current:boolean}>[];failure:Readonly<{stage:string;code:string;nextAttemptMs:number;fault?:string|null;atMs?:number}>|null;attempts:number;repoVerified:boolean;now:number;hold?:Readonly<{stage:string;en:string;de:string}>;probes?:Readonly<Record<string,string|null>>;offered?:readonly string[]}>;

/** 🧮️ The verdict of one turn: the record to publish, the stages blocked by the failure or hold (that stage and those that wait for it), whether the background retry of the failed stage is due and, for a held stage, whether at least one capability is proven: exactly then the worker is ready (`null` for a failing stage). */
export type ReadyDegradedVerdictV1=Readonly<{record:ReadyDegradedV1;blocked:readonly string[];retryDue:boolean;serves:boolean|null}>;

/** 📣️ What a worker publishes: whether it is ready, its degraded record and the stage that runs next (`null` when nothing is left to run). */
export type ReadyPublicationV1=Readonly<{ready:boolean;degraded:ReadyDegradedV1|null;next:string|null}>;

const needs=P.needs as Readonly<Record<string,Readonly<{en:string;de:string}>>>,requires=P.requires as Readonly<Record<string,readonly string[]>>;
const say=(language:"en"|"de",key:"degraded"|"held"|"lastFault",fields:Readonly<Record<string,string>>):string=>(P.texts[language][key] as string).replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");
const date=(atMs:number|undefined):string=>atMs===undefined?"?":new Date(atMs).toISOString().slice(0,10);

/** ✋️ A held stage that is stale, whatever its failure record says: a capability is withheld when the probe of a need it requires failed, and while such a need has no answer yet unless the worker already offered the capability, so a restart never lowers what a worker offers and a new one offers only what is proven. */
function readyHeldV1(input:ReadyDegradedInputV1,hold:NonNullable<ReadyDegradedInputV1["hold"]>):ReadyDegradedVerdictV1|null{
 const row=rows[hold.stage];
 if(row===undefined||!input.repoVerified||input.stages.every(stage=>stage.name!==hold.stage||stage.current))return null;
 const probes=input.probes,failure=input.failure?.stage===hold.stage?input.failure:null,attempts=failure===null?0:input.attempts;
 const failed=(need:string):boolean=>typeof probes?.[need]==="string",unanswered=(need:string):boolean=>probes?.[need]===undefined,withheld=order.filter(name=>requires[name]!.some(failed)||requires[name]!.some(unanswered)&&input.offered?.includes(name)!==true),served=order.filter(name=>!withheld.includes(name));
 const missing=Object.keys(needs).find(need=>failed(need)&&withheld.some(name=>requires[name]!.includes(need)))??null,skipped=input.stages.map(stage=>stage.name).filter(name=>row.skips.includes(name)),probing=Object.keys(needs).some(unanswered);
 const text=(language:"en"|"de"):string=>{
  const none=P.texts[language].none,list=(names:readonly string[]):string=>names.length===0?none:names.join(", ");
  return say(language,"held",{stage:hold.stage,reason:hold[language],last:failure===null?"":say(language,"lastFault",{date:date(failure.atMs),fault:failure.fault??"?"}),served:list(served),withheld:list(withheld),
   missing:missing!==null?`${needs[missing]![language]} (${probes![missing]})`:probing?P.texts[language].probing:P.texts[language].nothing});
 };
 return Object.freeze({record:Object.freeze({stage:hold.stage,fault:failure?.fault??null,attempts,capabilitiesWithheld:withheld,skippedStages:skipped,nextAttemptMs:null,missing,en:text("en"),de:text("de")}),blocked:[hold.stage,...skipped],retryDue:false,serves:served.length>0});
}

/** 🩹️ Whether a worker is degraded. With a stale held stage (`hold`) and a verified installed `repo` it always is, see `readyHeldV1`. Else a failing stage lets the worker stay ready: the failure is a real stage failure (`codes`), the stage has a row in `stages`, it failed `attemptsBeforeDegraded` times and the installed `repo` is verified. A pure function.
 * @see ./🐍️.py the independent reading
 * @see ./🧪️vectors.json the shared vectors */
export function readyDegradedV1(input:ReadyDegradedInputV1):ReadyDegradedVerdictV1|null{
 if(input.hold!==undefined)return readyHeldV1(input,input.hold);
 const failure=input.failure;
 if(failure===null||!input.repoVerified||!(P.codes as readonly string[]).includes(failure.code)||input.attempts<(immediate.includes(failure.code)?1:P.attemptsBeforeDegraded))return null;
 const row=rows[failure.stage];
 if(row===undefined||input.stages.every(stage=>stage.name!==failure.stage||stage.current))return null;
 const withheld=order.filter(name=>row.withholds.includes(name)),skipped=input.stages.map(stage=>stage.name).filter(name=>row.skips.includes(name));
 const fields=(language:"en"|"de"):Record<string,string>=>({stage:failure.stage,attempts:String(input.attempts),fault:failure.fault??"?",withheld:withheld.length===0?P.texts[language].none:withheld.join(", ")});
 return Object.freeze({record:Object.freeze({stage:failure.stage,fault:failure.fault??null,attempts:input.attempts,capabilitiesWithheld:withheld,skippedStages:skipped,nextAttemptMs:failure.nextAttemptMs,missing:null,en:say("en","degraded",fields("en")),de:say("de","degraded",fields("de"))}),blocked:[failure.stage,...skipped],retryDue:failure.nextAttemptMs<=input.now,serves:null});
}

/** 📣️ The readiness a worker publishes from its stage states: without degraded readiness it is ready when every stage is current and runs the first stale one next; with it the blocked stages do not count, the worker is ready when every other stage is current (under a held stage: exactly when a capability is proven), runs the first other stale stage and runs the failed stage when its retry is due. A pure function.
 * @see ./🐍️.py the independent reading
 * @see ./🧪️vectors.json the shared vectors */
export function readyPublicationV1(input:ReadyDegradedInputV1):ReadyPublicationV1{
 const stale=input.stages.filter(stage=>!stage.current).map(stage=>stage.name),verdict=readyDegradedV1(input);
 if(verdict===null)return Object.freeze({ready:stale.length===0,degraded:null,next:stale[0]??null});
 const rest=stale.filter(name=>!verdict.blocked.includes(name));
 return Object.freeze({ready:verdict.serves??rest.length===0,degraded:verdict.record,next:verdict.retryDue?input.stages.find(stage=>!stage.current)!.name:rest[0]??null});
}

/** 🧱️ The stages a failing stage blocks: the stage itself and the stages that wait for it. A pure function.
 * @see ../🧬️schema/🔣️.json */
export const readyDegradedBlockedV1=(stage:string):readonly string[]=>rows[stage]===undefined?[]:[stage,...rows[stage]!.skips];

/** 🚦️ Whether a request for `capability` may be given to a worker that published `withheld`. A pure function.
 * @see ./🧪️vectors.json the shared vectors */
export const readyCapabilityAdmittedV1=(withheld:readonly string[]|null|undefined,capability:string):boolean=>order.includes(capability)&&(withheld==null||!withheld.includes(capability));

/** ⌛️ Whether the readiness loop may still yield its background refresh to a release build or other work at `now`. Only a record that withholds a capability and names a due time bounds the yield: from then on it holds for less than `Policy.degradedYieldMaximumMilliseconds`, doubled for every failure beyond `attemptsBeforeDegraded` up to `Policy.degradedYieldCeilingMilliseconds`; with `changed` inputs of the failed stage (a new cause) it stays at the plain maximum. A pure function.
 * @see ../🧬️schema/🔣️.json
 * @see ../🧪️tests/⌛️yield-limit/🔣️.json the shared vectors */
export const readyYieldBoundedV1=(record:Readonly<{capabilitiesWithheld:readonly string[];attempts:number;nextAttemptMs:number|null}>|null|undefined,now:number,changed:boolean=false):boolean=>record==null||record.capabilitiesWithheld.length===0||record.nextAttemptMs===null||now-record.nextAttemptMs<Math.min(schema.definitions.Policy.const.degradedYieldCeilingMilliseconds,schema.definitions.Policy.const.degradedYieldMaximumMilliseconds*2**(changed?0:Math.max(0,record.attempts-P.attemptsBeforeDegraded)));

/** 📖️ The capabilities a readiness record withholds (`degraded.capabilitiesWithheld`); none for a record without them or an unreadable one. */
export function readyWithheldOfV1(status:unknown):readonly string[]{
 const list=(status as {degraded?:{capabilitiesWithheld?:unknown}|null}|null|undefined)?.degraded?.capabilitiesWithheld;
 return Array.isArray(list)?list.filter((name):name is string=>typeof name==="string"&&order.includes(name)):[];
}

/** 📖️ The capabilities a readiness record offers: every one it does not withhold while it says ready, none otherwise. */
export function readyOfferedOfV1(status:unknown):readonly string[]{
 if((status as {ready?:unknown}|null|undefined)?.ready!==true)return[];
 const withheld=readyWithheldOfV1(status);
 return order.filter(name=>!withheld.includes(name));
}
