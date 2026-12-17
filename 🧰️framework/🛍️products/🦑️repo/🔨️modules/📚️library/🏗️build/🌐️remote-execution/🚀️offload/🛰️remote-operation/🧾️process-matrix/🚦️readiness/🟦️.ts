import schema from "./🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

export const PROCESS_MATRIX_READINESS_LABEL_V1="process-matrix-ready-v1";
export const PROCESS_MATRIX_READINESS_MAX_AGE_MS_V1=schema.policy.maximumAgeMilliseconds;
export type ProcessMatrixReadinessFactsV1=Readonly<{version:1;worker:string;platform:"linux"|"darwin"|"win32";observedMs:number;browserPin:string;browserLocation:string;rustPin:string;compilerPreflight:true;source:import("./📸️source.ts").ProcessReadinessSourceV1;volumes:readonly Readonly<{role:"workspace"|"dependencies"|"products"|"rust"|"tools";freeBytes:number;totalBytes:number;freeInodes:number|null;totalInodes:number|null}>[]}>;
export type ProcessMatrixReadinessReceiptV1=Readonly<{version:1;facts:ProcessMatrixReadinessFactsV1;signature:string}>;

/** 🔏️ Binds one exact worker observation to its fleet signature domain. */
export function processMatrixReadinessTextV1(facts:ProcessMatrixReadinessFactsV1):string{if(validateJsonSchemaSubset(schema.definitions.Facts,facts).length||new Set(facts.volumes.map(row=>row.role)).size!==5)throw Error("Closed Process matrix readiness facts required");return JSON.stringify(facts);}

/** 🪪️ Admits only a fresh signed observation for this exact worker and platform. */
export async function verifyProcessMatrixReadinessV1(value:unknown,worker:string,platform:string,now:number,verify:(worker:string,text:string,signature:string)=>Promise<boolean>):Promise<ProcessMatrixReadinessFactsV1>{
 if(validateJsonSchemaSubset({$ref:"#/definitions/Receipt"},value,schema as never).length)throw Error("Closed Process matrix readiness receipt required");
 const receipt=value as ProcessMatrixReadinessReceiptV1,facts=receipt.facts,text=processMatrixReadinessTextV1(facts);
 if(facts.worker!==worker||facts.platform!==platform||!Number.isSafeInteger(now)||facts.observedMs>now||now-facts.observedMs>PROCESS_MATRIX_READINESS_MAX_AGE_MS_V1||typeof verify!=="function"||!await verify(worker,text,receipt.signature))throw Error("Fresh authenticated Process matrix readiness required");return facts;
}
