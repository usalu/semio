import assert from "node:assert/strict";
import {mkdtemp,rm} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import Ajv from "ajv";
import cases from "./native-policy-authority-cases.json" with {type:"json"};
import schema from "./native-policy-authority.schema.json" with {type:"json"};
import wire from "./native-policy-attestation.schema.json" with {type:"json"};
import {NATIVE_POLICY_AUTHORITY_LABEL,nativePolicyAuthorityTextV1,readVerifiedNativeExpectedV1,verifyNativeExpectedV1,type NativePolicyAuthorityDocumentV1} from "./native-policy-authority.ts";

const {ensureFleetIdentityV1,fleetIdentityDirectoryV1,signFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const parent=await mkdtemp(join(import.meta.dir,"🗑️generated","native-policy-auth-"));
const group="scratch-policy",issuer=group+"-server",when=1798360000000;
const baseline:NativePolicyAuthorityDocumentV1={
 version:1,group,issuer,issuedAtMs:when-1,expiresAtMs:when+15000,
 expected:{version:1,binarySha256:"a".repeat(64),sourceCutSha256:"b".repeat(64),nativeSourceDigest:"c".repeat(64),
  policies:{roster:"d".repeat(64),workerObservation:"e".repeat(64),workerFleet:"e".repeat(64),workerSummary:"e".repeat(64)}},
};
try{
 const expectedIdentity=join(parent,"issuer"),other=join(parent,"other");
 for(const root of [expectedIdentity,other]){
  const keyDirectory=relative(parent,fleetIdentityDirectoryV1(root));
  assert(keyDirectory&&!keyDirectory.startsWith(".."));
 }
 const local=await ensureFleetIdentityV1({root:expectedIdentity,originId:issuer,group,now:when});
 await ensureFleetIdentityV1({root:other,originId:issuer,group,now:when});
 const key=local.registration.keys.admin;
 assert(key);
 const ajv=new Ajv({strict:false}).addSchema(wire,"native-policy-attestation.schema.json");
 const validates=ajv.compile(schema);
 for(const scenario of cases){
  let time=when,active=true;
  const row=structuredClone(baseline) as any;
  let issuerRoot=expectedIdentity,label=NATIVE_POLICY_AUTHORITY_LABEL;
  const scope={group,issuer,authorityKey:key,acceptedSourceCutSha256:baseline.expected.sourceCutSha256,maximumAgeMs:30000,isCurrent:()=>active};
  if(scenario.mode==="key")issuerRoot=other;
  if(scenario.mode==="label")label="native-wrong-document";
  if(scenario.mode==="cut")scope.acceptedSourceCutSha256="f".repeat(64);
  if(scenario.mode==="issuer")row.issuer="another-server";
  if(scenario.mode==="owner")row.expected.policies.workerSummary="bad";
  if(scenario.mode==="expired")time=baseline.expiresAtMs;
  if(scenario.mode==="revoked")active=false;
  if(scenario.mode==="future")row.issuedAtMs=when+1;
  if(scenario.mode==="window")row.expiresAtMs=when+60000;
  assert.equal(validates(row),scenario.mode!=="owner",scenario.name);
  let text=nativePolicyAuthorityTextV1(row);
  if(scenario.mode==="duplicate")text=text.replace('{"version":1,','{"version":2,"version":1,');
  const signature=signFleetDocumentV1(issuerRoot,"admin",label,text)?.signature;
  assert(signature);
  const proof=await verifyNativeExpectedV1(text,signature,scope,()=>time);
  assert.equal(proof!==undefined,scenario.accepts,scenario.name);
  if(proof){
   assert.deepEqual(readVerifiedNativeExpectedV1(proof),baseline.expected);
   assert(Object.isFrozen(readVerifiedNativeExpectedV1(proof)?.policies));
   assert.equal(readVerifiedNativeExpectedV1({...proof}),undefined);
   active=false;
   assert.equal(readVerifiedNativeExpectedV1(proof),undefined);
   active=true;
   assert.equal(readVerifiedNativeExpectedV1(proof),undefined);
   const expiring=await verifyNativeExpectedV1(text,signature,scope,()=>time);
   assert(expiring);
   time=baseline.expiresAtMs;
   assert.equal(readVerifiedNativeExpectedV1(expiring),undefined);
  }
 }
 console.log(JSON.stringify({scenarios:cases.length,opaqueCloneRefused:true,revocationAndExpiry:true,synthetic:true}));
}finally{await rm(parent,{recursive:true,force:true});}
