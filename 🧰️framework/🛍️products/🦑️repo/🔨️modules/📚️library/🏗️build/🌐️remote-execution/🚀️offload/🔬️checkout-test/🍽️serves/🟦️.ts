/** 🍽️ Whether a fleet worker serves a job at its current tree right now: one pure verdict for the checkout `begin`, the load report, the readiness record and `repo fleet why-not-ready`.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py
 * @see ../../../../🏛️sealed/🌳️state/🟦️.ts */
import {promotionCauseTextV1,type PromotionCauseV1} from "../🩺️cause/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import remoteSchema from "../../🛰️remote-operation/🧬️schema/🔣️.json" with {type:"json"};

export const CHECKOUT_SERVES_POLICY_V1=schema.definitions.Policy.const;
const policy=CHECKOUT_SERVES_POLICY_V1,texts=schema.definitions.Texts.const;

export type CheckoutServesReasonV1="sealed"|"previous"|"not-ready"|"promoting"|"promotion-failed"|"recovery";
/** 🔏️ The sealed implementation of a worker for its current cut (`Implementation` of the schema). */
export type CheckoutServesImplementationV1=Readonly<{state:"sealed"}>|Readonly<{state:"promoting";sinceMs:number}>|Readonly<{state:"failed";atMs:number;detail:string;cause?:PromotionCauseV1}>;
/** 🌳️ The last complete state of the sealed implementation and whether it serves the new cut (`Previous` of the schema). */
export type CheckoutServesPreviousV1=Readonly<{state:string;serves:boolean}>|null;
/** 🚦️ The readiness facts the verdict is judged with, `null` when the caller judges readiness itself (`Readiness` of the schema). */
export type CheckoutServesReadinessV1=Readonly<{ready:boolean;detail:string}>|null;
/** 🧰️ The job asked for: the catalogue operation and its remote capability (`null` for a checkout test file), `null` for the worker as a whole (`Job` of the schema). */
export type CheckoutServesJobV1=Readonly<{operation:string;capability:string|null}>|null;
export type CheckoutServesInputV1=Readonly<{implementation:CheckoutServesImplementationV1;previous:CheckoutServesPreviousV1;readiness:CheckoutServesReadinessV1;job:CheckoutServesJobV1;nowMs:number}>;
export type CheckoutServesVerdictV1=Readonly<{serves:boolean;reason:CheckoutServesReasonV1;detail:string;en:string;de:string}>;

const recovery:ReadonlySet<string>=new Set(remoteSchema.policy.recovery.capabilities);

/** 🛟️ Whether an operation of this remote capability brings a worker back to serving (`recovery.capabilities` of the remote-operation policy), so a worker that serves nothing else still serves it.
 * @see ../../🛰️remote-operation/🧬️schema/🔣️.json */
export const checkoutServesRecoveryV1=(capability:string|null):boolean=>capability!==null&&recovery.has(capability);

const bounded=(text:string):string=>text.replace(/\s+/gu," ").trim().slice(-policy.maximumDetailCharacters);

const sentence=(language:"en"|"de",reason:CheckoutServesReasonV1,values:Readonly<Record<string,string>>):string=>texts[language][reason].replace(/ \(\{(\w+)\}\)/gu,(whole,name:string)=>(values[name]??"")===""?"":whole).replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"");

const verdict=(serves:boolean,reason:CheckoutServesReasonV1,detail:string,values:Readonly<Record<string,string>>={},german:Readonly<Record<string,string>>={}):CheckoutServesVerdictV1=>{const all={detail,...values};return Object.freeze({serves,reason,detail,en:sentence("en",reason,all),de:sentence("de",reason,{...all,...german})});};

/** ⚖️ The verdict: a setup that is not ready serves nothing; a sealed implementation serves; else the last complete state serves when its own sources are unaffected (and says so, with the failure it serves despite); else the worker serves nothing until promoted, while promoting (with the seconds since it began) or after a failed promotion (with the bounded cause). A worker that does not serve still serves a recovery job (`recovery`, with the reason it otherwise does not serve). Pure. */
export function checkoutServesV1(input:CheckoutServesInputV1):CheckoutServesVerdictV1{
 const base=judgeV1(input);
 return !base.serves&&input.job!==null&&checkoutServesRecoveryV1(input.job.capability)?verdict(true,"recovery",base.reason,{operation:input.job.operation}):base;
}

/** 🧮️ The verdict for the worker as a whole, before the job is asked. */
function judgeV1(input:CheckoutServesInputV1):CheckoutServesVerdictV1{
 const {implementation,previous,readiness}=input;
 if(readiness!==null&&!readiness.ready)return verdict(false,"not-ready",bounded(readiness.detail));
 if(implementation.state==="sealed")return verdict(true,"sealed","");
 const said=(language:"en"|"de"):string=>implementation.state!=="failed"?"":implementation.cause===undefined?bounded(implementation.detail):[...promotionCauseTextV1(language,implementation.cause)].slice(0,policy.maximumDetailCharacters).join("");
 if(previous!==null&&previous.serves)return verdict(true,"previous",previous.state,{state:previous.state.slice(0,12),cause:said("en")},{cause:said("de")});
 if(implementation.state==="promoting"){const seconds=String(Math.max(0,Math.floor((input.nowMs-implementation.sinceMs)/1000)));return verdict(false,"promoting",seconds,{seconds});}
 return verdict(false,"promotion-failed",said("en"),{},{detail:said("de")});
}

/** 🗣️ The verdict as one bilingual line, `<en> / <de>`, the form a refusal message carries. */
export const checkoutServesBothV1=(verdict:CheckoutServesVerdictV1):string=>`${verdict.en} / ${verdict.de}`;

/** 🔁️ Whether a worker whose promotion failed at `atMs` promotes the same cut again on its own by `nowMs`. Pure. */
export const checkoutServesRetryDueV1=(atMs:number,nowMs:number):boolean=>nowMs-atMs>=policy.promotionRetryMilliseconds;
