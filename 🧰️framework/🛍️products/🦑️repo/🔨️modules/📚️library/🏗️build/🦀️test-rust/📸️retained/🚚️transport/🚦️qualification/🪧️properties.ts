import type {RemoteExecutionPropertyV1} from "../../../../🌐️remote-execution/🟦️.ts";
import marker from "../🔣️.json" with {type:"json"};
import contract from "./🔣️.json" with {type:"json"};

export const RETAINED_RUST_QUALIFICATION_POLICY_V1=Object.freeze({...contract});

const {implementationProperty,compilerProperty,expiryProperty,maximumAgeMilliseconds}=contract;
const reserved=new Set([marker.property,implementationProperty,compilerProperty,expiryProperty]);
const digest=/^[a-f0-9]{64}(?![\s\S])/u;

function one(properties:readonly RemoteExecutionPropertyV1[],name:string):string|undefined{
 const rows=properties.filter(row=>row.name===name);
 return rows.length===1?rows[0]!.value:undefined;
}

/** 🪧️ Identifies properties issued by the scheduler's retained Rust qualification path. */
export function retainedRustOfferPropertyV1(property:RemoteExecutionPropertyV1):boolean{
 return reserved.has(property.name);
}

/** 🪪️ Reads the exact runtime and compiler generations on a retained Rust action. */
export function retainedRustActionGenerationsV1(properties:readonly RemoteExecutionPropertyV1[]):Readonly<{implementationDigest:string;compilerGeneration:string}>|undefined{
 const implementationDigest=one(properties,implementationProperty),compilerGeneration=one(properties,compilerProperty);
 if(one(properties,marker.property)!==marker.value||implementationDigest===undefined||compilerGeneration===undefined||!digest.test(implementationDigest)||!digest.test(compilerGeneration))return undefined;
 return {implementationDigest,compilerGeneration};
}

/** 🏷️ Produces the immutable platform rows for an already verified retained Rust qualification. */
export function retainedRustOfferPropertiesV1(implementationDigest:string,compilerGeneration:string,expiresAtMs:number):readonly RemoteExecutionPropertyV1[]{
 return Object.freeze([
  Object.freeze({name:marker.property,value:marker.value}),
  Object.freeze({name:implementationProperty,value:implementationDigest}),
  Object.freeze({name:compilerProperty,value:compilerGeneration}),
  Object.freeze({name:expiryProperty,value:String(expiresAtMs)}),
 ]);
}

/** ⏳️ Tests whether the scheduler's retained Rust property rows still convey a current offer. */
export function retainedRustOfferIsLiveV1(properties:readonly RemoteExecutionPropertyV1[],now:number):boolean{
 const expiry=one(properties,expiryProperty);
 const until=expiry!==undefined&&/^[1-9][0-9]{0,15}(?![\s\S])/u.test(expiry)?Number(expiry):NaN;
 return retainedRustActionGenerationsV1(properties)!==undefined&&Number.isSafeInteger(now)&&Number.isSafeInteger(until)&&until>now&&until-now<=maximumAgeMilliseconds;
}

/** 🕰️ Checks the exact unexpired generations offered to a scheduler. */
export function retainedRustQualifiedOfferMatchesV1(properties:readonly RemoteExecutionPropertyV1[],required:Readonly<{implementationDigest:string;compilerGeneration:string}>,now:number):boolean{
 return retainedRustOfferIsLiveV1(properties,now)&&one(properties,implementationProperty)===required.implementationDigest&&one(properties,compilerProperty)===required.compilerGeneration;
}
