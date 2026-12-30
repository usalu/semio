import assert from "node:assert/strict";
import Ajv from "ajv";
import acceptanceSchema from "./accepted-checkpoint-native.schema.json" with {type:"json"};
import {mkdir,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {createScratchCheckpointContext,prepareScratchCheckpoint} from "./scratch-checkpoint-producer.ts";
import {RECOVERY_CHECKPOINT_LABEL_V1,verifyRecoveryCheckpointV1,readVerifiedRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {NATIVE_POLICY_AUTHORITY_LABEL,nativePolicyAuthorityTextV1,readVerifiedNativeExpectedV1} from "./native-policy-authority.ts";
import {verifyAcceptedCheckpointNativeV1,type AcceptedCheckpointV1} from "./accepted-checkpoint-native-bridge.ts";
import cases from "./accepted-checkpoint-native-cases.json" with {type:"json"};

const api=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const scratch=await createScratchCheckpointContext(),root=scratch.root,store=join(root,"store"),peer=join(store,"v1/origins/scratch-peer"),empty=join(store,"v1/origins/scratch-local"),segments=join(peer,"segments"),snapshot=join(root,"snapshot.json");
try{
 await mkdir(segments,{recursive:true});await mkdir(empty,{recursive:true});
 const hlc="1798340000000-000001-scratch-peer",line=JSON.stringify({version:1,hlc,operation:"delete",path:"item",base:null})+"\n",head={version:1,segment:1,bytes:Buffer.byteLength(line),events:1,hlc};
 await writeFile(join(segments,"000000000001.jsonl"),line);await writeFile(join(peer,"head.json"),JSON.stringify(head)+"\n");
 await writeFile(snapshot,JSON.stringify({version:1,hlc,manifest:{item:{hlc,operation:"delete"}},cursors:{"scratch-peer":{segment:1,bytes:head.bytes},"scratch-local":{segment:0,bytes:0}}}));
 const spec={roster:["scratch-peer","scratch-local"],dispositions:{"scratch-peer":"head" as const,"scratch-local":"empty" as const},starts:{"scratch-peer":{segment:1,bytes:0},"scratch-local":{segment:0,bytes:0}},baseSha256:"b".repeat(64)},signal=new AbortController().signal;
 const prepared=await prepareScratchCheckpoint(scratch,spec,signal);assert(prepared);const d=prepared.document;
 const identity=join(root,"identity"),other=join(root,"other"),registration=await api.ensureFleetIdentityV1({root:identity,originId:d.authority,group:d.group,now:d.issuedAtMs});
 await api.ensureFleetIdentityV1({root:other,originId:d.authority,group:d.group,now:d.issuedAtMs});
 const checkpointSignature=api.signFleetDocumentV1(identity,"admin",RECOVERY_CHECKPOINT_LABEL_V1,prepared.text)?.signature;assert(checkpointSignature);
 let time=d.issuedAtMs+1;
 const checked=await verifyRecoveryCheckpointV1(JSON.stringify(d),checkpointSignature,{group:d.group,authority:d.authority,origin:d.origin,ownerGeneration:d.ownerGeneration,rosterEpoch:d.rosterEpoch,policyDigest:d.policyDigest,nonce:d.nonce,authorityKey:registration.registration.keys.admin,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}},async()=>true,()=>time);assert(checked.ok);
 const checkpoint=checked.checkpoint,metadata=readVerifiedRecoveryCheckpointV1(checkpoint);assert(metadata);assert.equal(readVerifiedRecoveryCheckpointV1({...checkpoint}),undefined);
 const acceptance:AcceptedCheckpointV1={version:1,state:"accepted",group:d.group,authority:d.authority,role:"admin",authorityKey:metadata.authorityKey,checkpointSha256:metadata.digest};
 const schemaCheck=new Ajv({strict:false}).compile(acceptanceSchema);assert(schemaCheck(acceptance));assert(!schemaCheck({...acceptance,extra:true}));
 const row={version:1 as const,group:d.group,issuer:d.authority,issuedAtMs:d.issuedAtMs,expiresAtMs:d.expiresAtMs,expected:{version:1 as const,binarySha256:"a".repeat(64),sourceCutSha256:metadata.digest,nativeSourceDigest:"c".repeat(64),policies:{roster:"d".repeat(64),workerObservation:"e".repeat(64),workerFleet:"e".repeat(64),workerSummary:"e".repeat(64)}}};
 const files={snapshot,store,maximumSnapshotBytes:d.snapshot.bytes};
 for(const c of cases.cases){
  let checkpointInput=checkpoint,accepted:any={...acceptance},candidate=structuredClone(row),signer=identity;
  if(c.name==="raw-clone")checkpointInput={...checkpoint};
  if(c.name==="no-acceptance")accepted=undefined;
  if(c.name==="wrong-digest")accepted.checkpointSha256="f".repeat(64);
  if(c.name==="wrong-group")accepted.group="other";
  if(c.name==="wrong-issuer")accepted.authority="other-server";
  if(c.name==="wrong-role")accepted.role="write";
  if(c.name==="wrong-state")accepted.state="pending";
  if(c.name==="wrong-key")accepted.authorityKey="wrong";
  if(c.name==="extra-acceptance-property")accepted.extra=true;
  if(c.name==="wrong-native-cut")candidate.expected.sourceCutSha256="f".repeat(64);
  if(c.name==="wrong-native-signature")signer=other;
  const text=nativePolicyAuthorityTextV1(candidate),signature=api.signFleetDocumentV1(signer,"admin",NATIVE_POLICY_AUTHORITY_LABEL,text)?.signature;assert(signature);
  const proof=await verifyAcceptedCheckpointNativeV1(checkpointInput,text,signature,()=>{if(c.name==="port-throws")throw Error("unavailable");return accepted;},files,30000,signal,()=>time);
  assert.equal(Boolean(proof),c.accepted,c.name);
 }
 const text=nativePolicyAuthorityTextV1(row),signature=api.signFleetDocumentV1(identity,"admin",NATIVE_POLICY_AUTHORITY_LABEL,text)?.signature;assert(signature);
 let calls=0;assert.equal(await verifyAcceptedCheckpointNativeV1(checkpoint,text,signature,()=>++calls===1?acceptance:undefined,files,30000,signal,()=>time),undefined);assert(calls>=2);
 let active=true;const proof=await verifyAcceptedCheckpointNativeV1(checkpoint,text,signature,()=>active?acceptance:undefined,files,30000,signal,()=>time);assert(proof);assert.deepEqual(readVerifiedNativeExpectedV1(proof),row.expected);
 active=false;assert.equal(readVerifiedNativeExpectedV1(proof),undefined);active=true;assert.equal(readVerifiedNativeExpectedV1(proof),undefined);
 const expiring=await verifyAcceptedCheckpointNativeV1(checkpoint,text,signature,()=>acceptance,files,30000,signal,()=>time);assert(expiring);time=d.expiresAtMs;assert.equal(readVerifiedNativeExpectedV1(expiring),undefined);time=d.issuedAtMs+1;assert.equal(readVerifiedNativeExpectedV1(expiring),undefined);
 console.log(JSON.stringify({cases:cases.cases.length,revocationDuringAsync:true,revocationAndExpirySticky:true,synthetic:true,productionAuthority:false}));
}finally{await rm(root,{recursive:true,force:true});}
