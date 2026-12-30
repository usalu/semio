import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,readFile,readdir,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import Ajv from "ajv";
import cases from "./peer-five-stage.cases.json" with {type:"json"};
import schema from "./peer-five-stage.schema.json" with {type:"json"};
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";
import {ACCEPTANCE_WITNESS_LABEL,acceptanceWitnessText,witnessedResume} from "./acceptance-witness.ts";
import {PEER_POLICY_LABEL,peerAuthorityText,type PeerNativeAuthority} from "./peer-native-owner-wire-1333.ts";
import {scratchFiveAuthority,readFiveOwnerToken} from "./peer-five-stage-authority.ts";
import {nativeEngineV1,stageNativeV1,testNativeAuthorityV1,testNativeStageFaultV1} from "./🗑️generated/peer-five-bootstrap-candidate.mjs";

const base=resolve(import.meta.dir,"🗑️generated"),input=resolve(process.argv[2]!);
if(dirname(dirname(input))!==base||!dirname(input).startsWith(join(base,"accepted-ref-")))throw Error("synthetic scratch input required");
const previous=JSON.parse(await readFile(input,"utf8"));assert(previous.synthetic&&!previous.productionAuthority);assert(new Ajv({strict:false}).compile(schema)(cases));
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const root=await mkdtemp(join(base,"peer-five-stage-")),doc=previous.document,spec=previous.spec,now=doc.issuedAtMs+1,signal=new AbortController().signal;
const sign=(label:string,text:string)=>{const s=fleet.signFleetDocumentV1(previous.identity,"admin",label,text)?.signature;assert(s);return s;};
const expectedCheckpoint={group:doc.group,authority:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,rosterEpoch:doc.rosterEpoch,policyDigest:doc.policyDigest,nonce:doc.nonce,authorityKey:previous.publicKey,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}};
const checkpointText=JSON.stringify(doc),canonical=recoveryCheckpointTextV1(doc),checkpointSignature=sign(RECOVERY_CHECKPOINT_LABEL_V1,canonical),cut=createHash("sha256").update(canonical).digest("hex"),store=scratchAcceptedStore(join(root,"state.sqlite"),true);
const verified=await verifyRecoveryCheckpointV1(checkpointText,checkpointSignature,expectedCheckpoint,store.claim(cut,"new"),()=>now);assert(verified.ok);const reference=store.advance(verified.checkpoint,null);assert(reference);
const witness=acceptanceWitnessText({version:1,group:doc.group,issuer:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,revision:reference.revision,digest:reference.digest,challenge:"b".repeat(32),issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs}),witnessSignature=sign(ACCEPTANCE_WITNESS_LABEL,witness);
const pin={group:doc.group,issuer:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,revision:reference.revision,digest:reference.digest,challenge:"b".repeat(32),authorityKey:previous.publicKey,maximumAgeMs:30000};
const script='#!/bin/sh\nprintf "%s\\n" "$SELF_REPORT"\n',old=script+"#retained old\n",binary=createHash("sha256").update(script).digest("hex"),source="c".repeat(64),policies={roster:"b65f452e04ecf94c44930de91e36634ba7a3e306b1ad8cf70a1ac1a6513ff000",workerObservation:"e".repeat(64),workerFleet:"a".repeat(64),workerSummary:"9".repeat(64),storeGate:"973b0c8e7e4d830052a2a60f9cc0d1075ea4462d1f34d568c8bf8f9d3c670f5f"};
const authority:PeerNativeAuthority={version:2,group:doc.group,issuer:doc.authority,issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs,expected:{version:2,binarySha256:binary,sourceCutSha256:cut,nativeSourceDigest:source,policies}},document=peerAuthorityText(authority),signature=sign(PEER_POLICY_LABEL,document),files={snapshot:join(dirname(previous.identity),"snapshot.json"),store:join(dirname(previous.identity),"store"),maximumSnapshotBytes:doc.snapshot.bytes};
const results=[];
for(const [index,test] of cases.entries()){
 let active=true;
 const witnessArgs:Parameters<typeof witnessedResume>=[checkpointText,checkpointSignature,expectedCheckpoint,store,witness,witnessSignature,()=>active?pin:undefined,()=>now];
 const token=await scratchFiveAuthority(witnessArgs,document,signature,files,30000,signal,()=>now);assert(token);assert(readFiveOwnerToken(token));
 const entry=join(root,`case-${index}`),native=join(entry,"native"),target=join(native,"repo"),candidate=join(entry,"candidate");await mkdir(native,{recursive:true});
 await writeFile(target,old,{mode:0o755});await writeFile(join(native,"repo.digest"),"old-digest");await writeFile(join(native,"gate.json"),'{"old":true}');
 await writeFile(candidate,test.mode==="wrong-binary"?script+"#changed\n":script,{mode:0o755});
 const oldInode=(await lstat(target)).ino,observed={...policies};
 if(test.mode==="wrong-store")observed.storeGate="0".repeat(64);
 if(test.mode==="missing-store")delete (observed as Partial<typeof observed>).storeGate;
 testNativeAuthorityV1(entry,token);testNativeStageFaultV1([],point=>{if(test.mode==="revoke-commit"&&point==="before-commit")active=false;});
 const outcome=await stageNativeV1(entry,candidate,{SELF_REPORT:JSON.stringify({version:1,ok:true,digest:source,nativeReadinessPolicy:{version:2,policies:observed}})},{gateMs:2000,gateRetryMs:2000},undefined,{sha256:binary,sourceDigest:source});
 testNativeStageFaultV1([]);assert.equal(outcome.action,test.stage,test.name);
 if(test.stage==="refused"){assert.equal(await readFile(target,"utf8"),old,test.name);assert.equal((await lstat(target)).ino,oldInode,test.name);}
 if(test.mode==="revoke-select")active=false;
 const selected=Boolean(nativeEngineV1(entry,entry,{}));assert.equal(selected,test.selected,test.name);
 const saved=(await readdir(native)).filter(name=>name.startsWith("stage.saved."));
 if(test.stage==="staged"){assert.equal(saved.length,1);assert.equal(await readFile(join(native,saved[0]!,"custody/target.old.bytes"),"utf8"),old,test.name);}
 results.push({mode:test.mode,stage:outcome.action,selected,preimageRetained:true,oldInode,targetInode:(await lstat(target)).ino,saved});
}
store.close();await writeFile(join(root,"results.json"),JSON.stringify({results,old,binary,synthetic:true,productionAuthority:false}),{flag:"wx"});
console.log(JSON.stringify({cases:results.length,root,synthetic:true,productionAuthority:false}));
