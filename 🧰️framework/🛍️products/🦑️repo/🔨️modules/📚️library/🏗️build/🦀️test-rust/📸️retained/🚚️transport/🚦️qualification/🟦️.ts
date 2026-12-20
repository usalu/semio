import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {verifyFleetDocumentV1,type FleetRegistryV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import type {RemoteExecutionPropertyV1} from "../../../../🌐️remote-execution/🟦️.ts";
import {retainedRustReceiptTextV1,verifyRetainedRustWorkerReceiptV1,type RetainedRustExecutionAuthorityV1,type RetainedRustExecutionInvocationV1} from "../../🧾️receipt/🟦️.ts";
import type {RetainedRustWorkerReceiptV1} from "../../👷️worker/📤️complete.ts";
import {RETAINED_RUST_TRANSPORT_POLICY_V1} from "../🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};

export const RETAINED_RUST_QUALIFICATION_POLICY_V1=Object.freeze({...policy});

type Qualification=Readonly<{
 version:1;observedAtMs:number;expiresAtMs:number;nativeGeneration:string;installReceiptDigest:string;
 terminal:RetainedRustWorkerReceiptV1;signature:string;
}>;
type Installed=Readonly<Pick<Qualification,"nativeGeneration"|"installReceiptDigest">&{
 worker:string;implementationDigest:string;authority:Omit<RetainedRustExecutionAuthorityV1,"capacity">;
}>;

/** 📝️ Binds the installed release witness to the exact signed successful canary. */
export function retainedRustQualificationTextV1(value:Omit<Qualification,"signature">):string{
 const {version,observedAtMs,expiresAtMs,nativeGeneration,installReceiptDigest,terminal}=value;
 return JSON.stringify([version,observedAtMs,expiresAtMs,nativeGeneration,installReceiptDigest,
  retainedRustReceiptTextV1(terminal.invocation,terminal.harness),terminal.signature]);
}

function authorityMaterial(authority:Installed["authority"]):string{
 const {platform,arch,triple,compiler,store}=authority;
 return JSON.stringify([platform,arch,triple,compiler.generation,compiler.program,compiler.sysroot,compiler.linker,store.allocation,store.backing]);
}

/** 🚦️ Projects an offer only from a fresh worker attestation, a trusted installed observation and its issued canary. */
export async function retainedRustQualifiedOfferV1(value:unknown,installed:Installed,canary:Readonly<{invocation:RetainedRustExecutionInvocationV1;completedAtMs:number}>,registry:FleetRegistryV1,now:()=>number=Date.now):Promise<readonly RemoteExecutionPropertyV1[]>{
 if(validateJsonSchemaSubset(schema.definitions.RetainedWorkerQualification,value,schema).length)throw Error("Closed retained Rust worker qualification required");
 const qualification=value as Qualification,{observedAtMs,expiresAtMs,terminal}=qualification;
 const issued=canary.invocation;
 const current=()=>{
  const wall=now();
  return Number.isSafeInteger(wall)&&observedAtMs<=wall&&expiresAtMs>wall&&expiresAtMs-observedAtMs<=policy.maximumAgeMilliseconds;
 };
 if(!current()||observedAtMs!==canary.completedAtMs||qualification.nativeGeneration!==installed.nativeGeneration||qualification.installReceiptDigest!==installed.installReceiptDigest||
  issued.worker!==installed.worker||issued.implementationDigest!==installed.implementationDigest||authorityMaterial(issued.authority)!==authorityMaterial(installed.authority))throw Error("Current installed retained Rust authority required");
 const text=retainedRustQualificationTextV1(qualification);
 if(!await verifyFleetDocumentV1(registry,installed.worker,"worker",policy.signatureLabel,text,qualification.signature))throw Error("Authenticated retained Rust worker qualification required");
 const outcome=await verifyRetainedRustWorkerReceiptV1(terminal,issued,registry);
 if(outcome.verdict!=="passed"||!current())throw Error("Current successful retained Rust canary required");
 return Object.freeze([
  Object.freeze({name:RETAINED_RUST_TRANSPORT_POLICY_V1.property,value:RETAINED_RUST_TRANSPORT_POLICY_V1.value}),
  Object.freeze({name:policy.implementationProperty,value:installed.implementationDigest}),
  Object.freeze({name:policy.compilerProperty,value:installed.authority.compiler.generation}),
  Object.freeze({name:policy.expiryProperty,value:String(expiresAtMs)}),
 ]);
}

/** 🕰️ Checks the exact unexpired generations offered to a scheduler. */
export function retainedRustQualifiedOfferMatchesV1(properties:readonly RemoteExecutionPropertyV1[],required:Readonly<{implementationDigest:string;compilerGeneration:string}>,now:number):boolean{
 const one=(name:string)=>{
  const rows=properties.filter(row=>row.name===name);
  return rows.length===1?rows[0]!.value:undefined;
 };
 const marker=RETAINED_RUST_TRANSPORT_POLICY_V1,expiry=one(policy.expiryProperty);
 const until=expiry!==undefined&&/^[1-9][0-9]{0,15}(?![\s\S])/u.test(expiry)?Number(expiry):NaN;
 return one(marker.property)===marker.value&&one(policy.implementationProperty)===required.implementationDigest&&one(policy.compilerProperty)===required.compilerGeneration&&
  Number.isSafeInteger(now)&&Number.isSafeInteger(until)&&until>now&&until-now<=policy.maximumAgeMilliseconds;
}
