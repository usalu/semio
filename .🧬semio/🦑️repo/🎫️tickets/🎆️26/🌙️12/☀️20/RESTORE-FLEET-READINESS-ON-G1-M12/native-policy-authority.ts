import {createPublicKey} from "node:crypto";
import {resolve} from "node:path";
import authoritySchema from "./native-policy-authority.schema.json" with {type:"json"};
import attestationSchema from "./native-policy-attestation.schema.json" with {type:"json"};

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const {verifyFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const contract={...authoritySchema,properties:{...authoritySchema.properties,expected:attestationSchema.definitions.Expected},definitions:attestationSchema.definitions};
const sig=/^[A-Za-z0-9_-]{86}$/u;
export const NATIVE_POLICY_AUTHORITY_LABEL="native-policy-expected-v1";
const owners=["roster","workerObservation","workerFleet","workerSummary"] as const;
type PoliciesV1=Readonly<Record<(typeof owners)[number],string>>;
export type NativeExpectedV1=Readonly<{version:1;binarySha256:string;sourceCutSha256:string;nativeSourceDigest:string;policies:PoliciesV1}>;
export type NativePolicyAuthorityDocumentV1=Readonly<{version:1;group:string;issuer:string;issuedAtMs:number;expiresAtMs:number;expected:NativeExpectedV1}>;
type TrustedAuthorityV1=Readonly<{
 group:string;issuer:string;authorityKey:string;acceptedSourceCutSha256:string;maximumAgeMs:number;isCurrent:()=>boolean;
}>;
declare const authorityBrand:unique symbol;
export type VerifiedNativeExpectedV1=Readonly<{[authorityBrand]:true}>;
const verified=new WeakMap<VerifiedNativeExpectedV1,{expected:NativeExpectedV1;current:()=>boolean}>();

/** 🖋️ Canonical bytes of a native-policy authorization from the verified issuer. */
export function nativePolicyAuthorityTextV1(row:NativePolicyAuthorityDocumentV1):string{
 const e=row.expected;
 return JSON.stringify({version:row.version,group:row.group,issuer:row.issuer,issuedAtMs:row.issuedAtMs,expiresAtMs:row.expiresAtMs,expected:{
  version:e.version,binarySha256:e.binarySha256,sourceCutSha256:e.sourceCutSha256,nativeSourceDigest:e.nativeSourceDigest,
  policies:Object.fromEntries(owners.map(owner=>[owner,e.policies[owner]])),
 }});
}

/** 🔏 Verify one exact signed expected record against an independently current cut and pinned admin. */
export async function verifyNativeExpectedV1(document:string,signature:string,authority:TrustedAuthorityV1,clock:()=>number=Date.now):Promise<VerifiedNativeExpectedV1|undefined>{
 if(Buffer.byteLength(document)>8192||!sig.test(signature)||Buffer.from(signature,"base64url").toString("base64url")!==signature)return undefined;
 const trust={...authority};
 try{
  const value:unknown=JSON.parse(document);
  if(validateJsonSchemaSubset(contract,value,contract).length)return undefined;
  const row=value as NativePolicyAuthorityDocumentV1;
  if(nativePolicyAuthorityTextV1(row)!==document||trust.issuer!==trust.group+"-server"||row.group!==trust.group||row.issuer!==trust.issuer||
    row.expected.sourceCutSha256!==trust.acceptedSourceCutSha256)return undefined;
  const current=()=>{
   try{
    const now=clock();
    return Number.isSafeInteger(now)&&Number.isSafeInteger(trust.maximumAgeMs)&&trust.maximumAgeMs>0&&row.issuedAtMs<=now&&now<row.expiresAtMs&&
     row.expiresAtMs-row.issuedAtMs<=trust.maximumAgeMs&&trust.isCurrent()===true;
   }catch{return false;}
  };
  if(!current())return undefined;
  const encoded=Buffer.from(trust.authorityKey,"base64url");
  if(encoded.toString("base64url")!==trust.authorityKey)return undefined;
  const key=createPublicKey({key:encoded,format:"der",type:"spki"});
  if(key.asymmetricKeyType!=="ed25519")return undefined;
  const registry={
   refresh:async()=>{},
   learn:async()=>{throw Error("Native policy authority must already be pinned");},
   key:(origin:string,role:string)=>origin===trust.issuer&&role==="admin"?key:undefined,
   groupOf:(origin:string)=>origin===trust.issuer?trust.group:undefined,
   status:(origin:string)=>({status:origin===trust.issuer?"ok" as const:"invalid" as const}),
   origins:()=>({[trust.issuer]:{status:"ok" as const}}),
  };
  if(!await verifyFleetDocumentV1(registry,row.issuer,"admin",NATIVE_POLICY_AUTHORITY_LABEL,document,signature)||!current())return undefined;
  const evidence=Object.freeze({...row.expected,policies:Object.freeze(row.expected.policies)});
  const token=Object.freeze({}) as VerifiedNativeExpectedV1;
  verified.set(token,{expected:evidence,current});
  return token;
 }catch{return undefined;}
}

/** 🪪 Read only a still-current capability created by the verified issuer boundary. */
export function readVerifiedNativeExpectedV1(value:unknown):NativeExpectedV1|undefined{
 if(value===null||typeof value!=="object")return undefined;
 const token=value as VerifiedNativeExpectedV1,evidence=verified.get(token);
 if(evidence?.current()===true)return evidence.expected;
 verified.delete(token);
 return undefined;
}
