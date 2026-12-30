import {createHash,createPublicKey} from "node:crypto";
import {resolve} from "node:path";
import schema from "./acceptance-witness.schema.json" with {type:"json"};
import {recoveryCheckpointTextV1,verifyRecoveryCheckpointV1,type RecoveryCheckpointV1,type RecoveryExpectationV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const {verifyFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
export const ACCEPTANCE_WITNESS_LABEL="scratch-accepted-state-witness-v1";
export type Witness=Readonly<{version:1;group:string;issuer:string;origin:string;ownerGeneration:string;revision:number;digest:string;challenge:string;issuedAtMs:number;expiresAtMs:number}>;
type Pin=Readonly<{group:string;issuer:string;origin:string;ownerGeneration:string;revision:number;digest:string;challenge:string;authorityKey:string;maximumAgeMs:number}>;
type State=ReturnType<typeof scratchAcceptedStore>;

/** 🧾 Canonical witness bytes for the scratch signature domain. */
export function acceptanceWitnessText(row:Witness){return JSON.stringify({version:row.version,group:row.group,issuer:row.issuer,origin:row.origin,ownerGeneration:row.ownerGeneration,revision:row.revision,digest:row.digest,challenge:row.challenge,issuedAtMs:row.issuedAtMs,expiresAtMs:row.expiresAtMs});}

/** 🧪 Resumes a signed scratch checkpoint only with independently pinned current witness and matching database. */
export async function witnessedResume(checkpointText:string,checkpointSignature:string,expect:RecoveryExpectationV1,state:State,witnessText:string,witnessSignature:string,pin:()=>Pin|undefined,clock:()=>number){
 try{
  if(Buffer.byteLength(witnessText)>8192||!/^[A-Za-z0-9_-]{86}$/.test(witnessSignature)||Buffer.from(witnessSignature,"base64url").toString("base64url")!==witnessSignature)return undefined;
  const parsed:unknown=JSON.parse(witnessText);if(validateJsonSchemaSubset(schema,parsed,schema).length)return undefined;
  const witness=parsed as Witness;if(acceptanceWitnessText(witness)!==witnessText||![witness.revision,witness.issuedAtMs,witness.expiresAtMs].every(Number.isSafeInteger))return undefined;
  const found=pin();if(!found||found.issuer!==found.group+"-server")return undefined;const trusted=Object.freeze({...found});
  let invalid=false;
  const current=()=>{try{
   if(invalid)return false;
   const now=clock(),p=pin(),row=state.inspect();
   if(!p||JSON.stringify(p)!==JSON.stringify(trusted)||!Number.isSafeInteger(now)||!Number.isSafeInteger(p.maximumAgeMs)||p.maximumAgeMs<1||witness.issuedAtMs>now||now>=witness.expiresAtMs||witness.expiresAtMs-witness.issuedAtMs>p.maximumAgeMs||
    witness.group!==p.group||witness.issuer!==p.issuer||witness.origin!==p.origin||witness.ownerGeneration!==p.ownerGeneration||witness.revision!==p.revision||witness.digest!==p.digest||witness.challenge!==p.challenge||
    !row||row.group!==witness.group||row.authority!==witness.issuer||row.origin!==witness.origin||row.ownerGeneration!==witness.ownerGeneration||row.revision!==witness.revision||row.digest!==witness.digest){invalid=true;return false;}
   return true;
  }catch{invalid=true;return false;}};
  if(!current())return undefined;
  const encoded=Buffer.from(trusted.authorityKey,"base64url");if(encoded.toString("base64url")!==trusted.authorityKey)return undefined;
  const key=createPublicKey({key:encoded,format:"der",type:"spki"});if(key.asymmetricKeyType!=="ed25519")return undefined;
  const registry={refresh:async()=>{},learn:async()=>{throw Error("Pinned witness key required");},key:(origin:string,role:string)=>origin===trusted.issuer&&role==="admin"?key:undefined,groupOf:(origin:string)=>origin===trusted.issuer?trusted.group:undefined,status:(origin:string)=>({status:origin===trusted.issuer?"ok" as const:"invalid" as const}),origins:()=>({[trusted.issuer]:{status:"ok" as const}})};
  if(!await verifyFleetDocumentV1(registry,witness.issuer,"admin",ACCEPTANCE_WITNESS_LABEL,witnessText,witnessSignature)||!current())return undefined;
  const raw=JSON.parse(checkpointText) as RecoveryCheckpointV1,digest=createHash("sha256").update(recoveryCheckpointTextV1(raw)).digest("hex");
  if(digest!==witness.digest)return undefined;
  const verified=await verifyRecoveryCheckpointV1(checkpointText,checkpointSignature,expect,state.claim(digest,"resume"),clock);if(!verified.ok||!current())return undefined;
  const anchor=state.inspect();if(!anchor||!current())return undefined;
  const accepted=state.port(anchor,clock);
  return {checkpoint:verified.checkpoint,port:()=>current()?accepted():undefined};
 }catch{return undefined;}
}
