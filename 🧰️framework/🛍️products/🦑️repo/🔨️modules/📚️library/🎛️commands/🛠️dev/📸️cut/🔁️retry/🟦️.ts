import {concurrentEditV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {CargoPreparationManifestChangedV1} from "../../../../🗂️workspaces/🦀️cargo/🛠️preparation/🔁️replan/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";

const pending=new WeakMap<object,Error>();
export type PreparationCutRetryV1=Readonly<{version:1}>;
/** 🔁️ Carries a typed invalidation as data until every enclosing cut owner has retired. */
export async function withPreparationCutRetryMappingV1<T>(workspace:string,signal:AbortSignal,body:()=>Promise<T>):Promise<T|PreparationCutRetryV1>{
 try{return await body();}catch(error){
  signal.throwIfAborted();if(!(error instanceof CargoPreparationManifestChangedV1)&&!(isRepoErrorV1(error)&&error.code==="failed"&&error.key==="workspaces.cargo.prepared-lock-changed-during-held-callback"))throw error;
  const result=Object.freeze({version:1 as const});pending.set(result,Object.assign(concurrentEditV1("generation",workspace,error.message,"build"),{cause:error}));return result;
 }
}
/** 🧾️ Recognizes only a preparation invalidation issued by the mapping owner. */
export function preparationCutRetryErrorV1(value:unknown):Error|undefined{return value&&typeof value==="object"?pending.get(value):undefined;}
/** 🛂️ Refuses unissued lookalikes of a retry result. */
export function isPreparationCutRetryV1(value:unknown):value is PreparationCutRetryV1{return preparationCutRetryErrorV1(value)!==undefined;}
