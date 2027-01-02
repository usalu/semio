import {isArtifactCompilerTempfailV1} from "../../🎟️admission/🔁️tempfail/🟦️.ts";

const waits=new WeakMap<object,unknown>();
declare const brand:unique symbol;
/** 🧾️ A settled compiler admission wait, issued only from the actual typed failure. */
export type SettledAdmissionWaitV1=Readonly<{[brand]:true}>;
/** 🪙️ Carries an admission-only failure as data across an issued operation. */
export function settledAdmissionWaitV1(error:unknown):SettledAdmissionWaitV1{if(!isArtifactCompilerTempfailV1(error))throw error;const value=Object.freeze({}) as SettledAdmissionWaitV1;waits.set(value,error);return value;}
/** 🔎️ Reads only a wait issued by this operation owner, never a copied value. */
export function readSettledAdmissionWaitV1(value:unknown):unknown|undefined{return (typeof value==="object"&&value!==null||typeof value==="function")?waits.get(value as object):undefined;}
/** 🛂️ Recognizes only compiler-admission waits issued by this owner. */
export function isSettledAdmissionWaitV1(value:unknown):value is SettledAdmissionWaitV1{return readSettledAdmissionWaitV1(value)!==undefined;}
/** 🧵️ Preserves the issued wait through a completed, drained compiler continuation. */
export function settledAdmissionContinuationV1(error:unknown,finish:()=>Promise<void>=async()=>{}):()=>Promise<SettledAdmissionWaitV1>{const value=settledAdmissionWaitV1(error),complete=async()=>{await finish();return value;};waits.set(complete,error);return complete;}
