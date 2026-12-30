import assert from "node:assert/strict";
import {mkdtemp} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import Ajv from "ajv";
import schema from "./peer-native-owner-wire-1333.schema.json" with {type:"json"};
import cases from "./peer-native-owner-wire-1333.cases.json" with {type:"json"};
import {PEER_POLICY_LABEL,peerAuthorityText,qualifiesPeerOwner,type PeerNativeAuthority} from "./peer-native-owner-wire-1333.ts";

const identity=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const scratch=await mkdtemp(join(import.meta.dir,"🗑️generated","pno-"));
const group="scratch-policy",issuer=group+"-server",when=1798360000000;
const goodRoot=join(scratch,"good"),otherRoot=join(scratch,"other");
for(const root of [goodRoot,otherRoot]){
 const directory=relative(scratch,identity.fleetIdentityDirectoryV1(root));
 assert(directory&&!directory.startsWith(".."));
}
const good=await identity.ensureFleetIdentityV1({root:goodRoot,originId:issuer,group,now:when});
await identity.ensureFleetIdentityV1({root:otherRoot,originId:issuer,group,now:when});
const authorityKey=good.registration.keys.admin;
assert(authorityKey);
const expected:PeerNativeAuthority["expected"]={version:2,binarySha256:"a".repeat(64),sourceCutSha256:"b".repeat(64),nativeSourceDigest:"c".repeat(64),policies:{
 roster:"b65f452e04ecf94c44930de91e36634ba7a3e306b1ad8cf70a1ac1a6513ff000",
 storeGate:"973b0c8e7e4d830052a2a60f9cc0d1075ea4462d1f34d568c8bf8f9d3c670f5f",
 workerObservation:"e".repeat(64),workerFleet:"f".repeat(64),workerSummary:"9".repeat(64),
}};
const baseline={version:2,group,issuer,issuedAtMs:when-1,expiresAtMs:when+1000,expected} as const;
const ajv=new Ajv({strict:false});
const validateEvidence=ajv.compile({$ref:"#/definitions/Evidence",definitions:schema.definitions});
const validateAuthority=ajv.compile({$ref:"#/definitions/Authority",definitions:schema.definitions});
for(const [name,mode,accepts] of cases){
 const row=structuredClone(baseline) as any,evidence=structuredClone(expected) as any;
 if(mode==="missing-store")delete evidence.policies.storeGate;
 if(mode==="signed-missing-store")delete row.expected.policies.storeGate;
 if(mode==="swap-owners")[evidence.policies.roster,evidence.policies.storeGate]=[evidence.policies.storeGate,evidence.policies.roster];
 if(mode==="store-drift")evidence.policies.storeGate="0".repeat(64);
 if(mode==="binary-drift")evidence.binarySha256="1".repeat(64);
 if(mode==="extra-owner")evidence.policies.unexpected="2".repeat(64);
 assert.equal(validateAuthority(row),mode!=="signed-missing-store",name);
 assert.equal(validateEvidence(evidence),mode!=="missing-store"&&mode!=="extra-owner",name);
 let document=peerAuthorityText(row);
 if(mode==="duplicate")document=document.replace('{"version":2,','{"version":1,"version":2,');
 const signature=identity.signFleetDocumentV1(mode==="key"?otherRoot:goodRoot,"admin",mode==="label"?"other-policy":PEER_POLICY_LABEL,document)?.signature;
 assert(signature);
 let tests=0;
 const scope={group,issuer,authorityKey,acceptedSourceCutSha256:mode==="wrong-cut"?"d".repeat(64):expected.sourceCutSha256,
  maximumAgeMs:2000,isCurrent:()=>{
   tests++;
   if(mode==="in-flight-drift"&&tests===2)evidence.policies.storeGate="0".repeat(64);
   return mode!=="revoked"||tests===1;
  }};
 assert.equal(await qualifiesPeerOwner(document,signature,evidence,scope,()=>mode==="expired"?baseline.expiresAtMs:when),accepts,name);
}
console.log(JSON.stringify({scenarios:cases.length,independentAjv:true,synthetic:true}));
