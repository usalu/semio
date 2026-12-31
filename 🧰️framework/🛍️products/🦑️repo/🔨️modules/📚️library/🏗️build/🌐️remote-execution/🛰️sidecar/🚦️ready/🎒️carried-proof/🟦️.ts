import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {ReadyDegradedV1} from "../🩹️degraded/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const READY_PROOF_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
const P=READY_PROOF_POLICY_V1;

export type ReadyProbeAnswersV1=Readonly<Record<string,string|null>>;
/** 🔬️ One finished probe round: when it ended, the installed generation it was made for and the fault of every need (`null` for a passed one). */
export type ReadyProbeRoundV1=Readonly<{atMs:number;generation:string;probes:ReadyProbeAnswersV1}>;
/** 🎒️ A ready publication that rests on the publishing role's own evidence. */
export type ReadyPublishedV1=Readonly<{atMs:number;generation:string;digest:string;readyMs:number|null;degraded:ReadyDegradedV1|null}>;
/** 🎒️ What a readiness role leaves to the role that follows it.
 * @see ./🧬️schema/🔣️.json */
export type ReadyProofV1=Readonly<{version:1;published:ReadyPublishedV1|null;round:ReadyProbeRoundV1|null}>;

const EMPTY:ReadyProofV1=Object.freeze({version:1,published:null,round:null});

/** 📖️ The record of a state file, `null` for anything the schema does not describe. */
export const readyProofReadV1=(value:unknown):ReadyProofV1|null=>validateJsonSchemaSubset(schema.definitions.Proof,value,schema).length?null:value as ReadyProofV1;

/** ⏳️ Whether evidence still counts: made for the installed generation and no older than `Policy.maximumAgeMilliseconds`. */
const holds=(row:Readonly<{atMs:number;generation:string}>|null|undefined,now:number,generation:string|undefined):boolean=>row!=null&&row.generation===generation&&row.atMs<=now&&now-row.atMs<=P.maximumAgeMilliseconds;

/** 🚦️ The status a new role starts with: ready as its predecessor last published it, `null` when that no longer counts.
 * @see ./🧪️vectors.json the shared vectors
 * @see ./🐍️.py the independent reading */
export function readyCarriedStatusV1(input:Readonly<{proof:ReadyProofV1|null;now:number;generation?:string|null}>):Readonly<{state:"ready";ready:true;digest:string;readyMs:number|null;degraded:ReadyDegradedV1|null}>|null{
 const row=input.proof?.published;
 return holds(row,input.now,input.generation??undefined)?{state:"ready",ready:true,digest:row!.digest,readyMs:row!.readyMs,degraded:row!.degraded}:null;
}

/** 🔬️ The probe answers a role decides with: the carried round while it counts, every need the role answered itself replaced by its own answer.
 * @see ./🧪️vectors.json the shared vectors */
export function readyCarriedProbesV1(input:Readonly<{proof:ReadyProofV1|null;now:number;generation?:string|null;own?:ReadyProbeAnswersV1|null}>):ReadyProbeAnswersV1|undefined{
 const round=input.proof?.round,own=input.own??undefined;
 return holds(round,input.now,input.generation??undefined)?{...round!.probes,...own}:own;
}

/** 📝️ The record after a publication, `null` when nothing is to be written: a publication that is not ready revokes, one that rests on evidence of `evidenceMs` is kept, an unchanged one at most once in `Policy.refreshMilliseconds`.
 * @see ./🧪️vectors.json the shared vectors */
export function readyProofPublishedV1(input:Readonly<{proof:ReadyProofV1|null;status:Readonly<{ready?:boolean;digest?:string;readyMs?:number|null;degraded?:ReadyDegradedV1|null}>;generation?:string|null;evidenceMs:number|null}>):ReadyProofV1|null{
 const proof=input.proof??EMPTY,old=proof.published,{status,evidenceMs:atMs,generation}=input;
 if(status.ready===false)return old===null?null:{...proof,published:null};
 if(status.ready!==true||atMs===null||generation==null||status.digest===undefined)return null;
 const published:ReadyPublishedV1={atMs,generation,digest:status.digest,readyMs:status.readyMs??null,degraded:status.degraded??null};
 const same=old!==null&&old.generation===generation&&old.digest===published.digest&&old.readyMs===published.readyMs&&JSON.stringify(old.degraded)===JSON.stringify(published.degraded);
 return same&&atMs>=old!.atMs&&atMs-old!.atMs<P.refreshMilliseconds?null:{...proof,published};
}

/** 📝️ The record after a probe round finished, `null` when that round is already kept or there is none.
 * @see ./🧪️vectors.json the shared vectors */
export function readyProofRoundV1(proof:ReadyProofV1|null,round:ReadyProbeRoundV1|undefined):ReadyProofV1|null{
 const base=proof??EMPTY;
 return round==null||base.round?.atMs===round.atMs?null:{...base,round};
}
