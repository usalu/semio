import contract from "./hub-acceptance-contract.json";
import {isAbsolute} from "node:path";
import {readRetainedHubReadyReceiptV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/📋️data.ts";

/** ✅️ Requires every authored Hub step exactly once and refuses any failed or unexpected verdict. */
export function verifyVerdictsV1(value:unknown,language:string):boolean {
 if(!contract.languages.includes(language)||!Array.isArray(value)||value.length!==contract.steps.length)return false;
 const expected=new Set(contract.steps.map(step=>language+": "+step));
 for(const row of value){if(!row||typeof row!=="object"||typeof row.step!=="string"||row.pass!==true||!row.evidence||typeof row.evidence!=="object"||Array.isArray(row.evidence)||!expected.delete(row.step))return false;}
 return expected.size===0;
}

/** 🔗️ Matches only non-secret identity records already emitted by the live retained owner. */
export function matchOwnerV1(session:unknown,ready:unknown):boolean {
 try{
  const r=readRetainedHubReadyReceiptV1(ready);
  if(!session||typeof session!=="object"||Array.isArray(session))return false;
  const s=session as Record<string,unknown>;
  return Object.keys(s).sort().join(",")==="directory,origin,profileId,runId,sourceDigest,version"&&s.version===1&&typeof s.directory==="string"&&isAbsolute(s.directory)&&typeof s.profileId==="string"&&s.profileId.length>0&&s.directory===r.dataRoot&&s.runId===r.runId&&s.sourceDigest===r.sourceDigest&&s.origin===r.origin;
 }catch{return false;}
}
