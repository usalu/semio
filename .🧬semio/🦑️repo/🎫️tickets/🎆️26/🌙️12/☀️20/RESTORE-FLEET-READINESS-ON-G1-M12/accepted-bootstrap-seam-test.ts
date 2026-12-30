import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import cases from "./accepted-bootstrap-seam.cases.json" with {type:"json"};
import schema from "./accepted-bootstrap-seam.schema.json" with {type:"json"};
import {createScratchCheckpointContext,prepareScratchCheckpoint} from "./scratch-checkpoint-producer.ts";
import {RECOVERY_CHECKPOINT_LABEL_V1,verifyRecoveryCheckpointV1,readVerifiedRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {NATIVE_POLICY_AUTHORITY_LABEL,nativePolicyAuthorityTextV1} from "./native-policy-authority.ts";
import {verifyAcceptedCheckpointNativeV1} from "./accepted-checkpoint-native-bridge.ts";
import {nativeEngineV1,stageNativeV1,testNativeAuthorityV1,testNativeStageFaultV1} from "./🗑️generated/native-policy-bootstrap-test-candidate.mjs";

assert(new Ajv({strict:false}).compile(schema)(cases));
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const scratch=await createScratchCheckpointContext(),root=scratch.root,store=join(root,"store"),peer=join(store,"v1/origins/scratch-peer"),local=join(store,"v1/origins/scratch-local"),snapshot=join(root,"snapshot.json");
try{
 await mkdir(join(peer,"segments"),{recursive:true});await mkdir(local,{recursive:true});
 const hlc="1798340000000-000001-scratch-peer",line=JSON.stringify({version:1,hlc,operation:"delete",path:"item",base:null})+"\n",head={version:1,segment:1,bytes:Buffer.byteLength(line),events:1,hlc};
 await writeFile(join(peer,"segments/000000000001.jsonl"),line);await writeFile(join(peer,"head.json"),JSON.stringify(head)+"\n");
 await writeFile(snapshot,JSON.stringify({version:1,hlc,manifest:{item:{hlc,operation:"delete"}},cursors:{"scratch-peer":{segment:1,bytes:head.bytes},"scratch-local":{segment:0,bytes:0}}}));
 const spec={roster:["scratch-peer","scratch-local"],dispositions:{"scratch-peer":"head" as const,"scratch-local":"empty" as const},starts:{"scratch-peer":{segment:1,bytes:0},"scratch-local":{segment:0,bytes:0}},baseSha256:"b".repeat(64)},signal=new AbortController().signal;
 const prepared=await prepareScratchCheckpoint(scratch,spec,signal);assert(prepared);const doc=prepared.document;
 const identity=join(root,"identity"),registration=await fleet.ensureFleetIdentityV1({root:identity,originId:doc.authority,group:doc.group,now:doc.issuedAtMs});
 const sign=(label:string,text:string)=>{const s=fleet.signFleetDocumentV1(identity,"admin",label,text)?.signature;assert(s);return s;};
 const verify=await verifyRecoveryCheckpointV1(JSON.stringify(doc),sign(RECOVERY_CHECKPOINT_LABEL_V1,prepared.text),{group:doc.group,authority:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,rosterEpoch:doc.rosterEpoch,policyDigest:doc.policyDigest,nonce:doc.nonce,authorityKey:registration.registration.keys.admin,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}},async()=>true,()=>doc.issuedAtMs+1);assert(verify.ok);
 const checkpoint=verify.checkpoint,metadata=readVerifiedRecoveryCheckpointV1(checkpoint);assert(metadata);
 const acceptance={version:1 as const,state:"accepted" as const,group:doc.group,authority:doc.authority,role:"admin" as const,authorityKey:metadata.authorityKey,checkpointSha256:metadata.digest};
 const source="c".repeat(64),policies={roster:"1".repeat(64),workerObservation:"2".repeat(64),workerFleet:"3".repeat(64),workerSummary:"4".repeat(64)},script='#!/bin/sh\nprintf "%s\\n" "$SELF_REPORT"\n';
 const binary=createHash("sha256").update(script).digest("hex"),expected={version:1 as const,binarySha256:binary,sourceCutSha256:metadata.digest,nativeSourceDigest:source,policies};
 const text=nativePolicyAuthorityTextV1({version:1,group:doc.group,issuer:doc.authority,issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs,expected}),signature=sign(NATIVE_POLICY_AUTHORITY_LABEL,text);
 const results=[];
 for(const [index,test] of cases.entries()){
  let active=test.mode!=="missing";
  const token=await verifyAcceptedCheckpointNativeV1(checkpoint,text,signature,()=>active?acceptance:undefined,{snapshot,store,maximumSnapshotBytes:doc.snapshot.bytes},30000,signal,()=>doc.issuedAtMs+1);
  if(test.mode==="missing")assert.equal(token,undefined);else assert(token);
  const entry=join(root,`stage-${index}`),native=join(entry,"native"),target=join(native,"repo"),candidate=join(entry,"candidate");await mkdir(native,{recursive:true});
  await writeFile(target,script+"#old\n",{mode:0o755});await writeFile(candidate,script,{mode:0o755});
  testNativeAuthorityV1(entry,token);
  if(test.mode==="revoked")active=false;
  testNativeStageFaultV1([],point=>{if(test.mode==="commit"&&point==="after-target")active=false;});
  const outcome=await stageNativeV1(entry,candidate,{SELF_REPORT:JSON.stringify({version:1,ok:true,digest:source,nativeReadinessPolicy:{version:1,policies}})},{gateMs:2000,gateRetryMs:2000},undefined,{sha256:binary,sourceDigest:source});
  testNativeStageFaultV1([]);assert.equal(outcome.action,test.stage,test.name);
  if(test.stage==="refused")assert.equal(await readFile(target,"utf8"),script+"#old\n",test.name);
  if(test.mode==="engine")active=false;
  const engine=Boolean(nativeEngineV1(entry,entry,{}));assert.equal(engine,test.engine,test.name);
  results.push({name:test.name,mode:test.mode,stage:outcome.action,engine});
 }
 const resultFile=join(import.meta.dir,"🗑️generated",`accepted-bootstrap-seam-${Date.now()}.json`);
 await writeFile(resultFile,JSON.stringify({results,synthetic:true,productionAuthority:false}),{flag:"wx"});
 console.log(JSON.stringify({cases:cases.length,resultFile,synthetic:true,productionAuthority:false}));
}finally{testNativeStageFaultV1([]);await rm(root,{recursive:true,force:true});}
