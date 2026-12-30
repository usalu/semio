import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {copyFile,mkdtemp,readFile,rename,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";
import {ACCEPTANCE_WITNESS_LABEL,acceptanceWitnessText,witnessedResume} from "./acceptance-witness.ts";
import {PEER_POLICY_LABEL,peerAuthorityText,type PeerNativeAuthority} from "./peer-native-owner-wire-1333.ts";
import {qualifiesWitnessedPeerNative} from "./peer-native-witness-bridge-1337.ts";

const base=resolve(import.meta.dir,"🗑️generated"),input=resolve(process.argv[2]!);
if(dirname(dirname(input))!==base||!dirname(input).startsWith(join(base,"accepted-ref-")))throw Error("synthetic scratch input required");
const previous=JSON.parse(await readFile(input,"utf8"));
assert(previous.synthetic&&!previous.productionAuthority);
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const directory=await mkdtemp(join(base,"pwb-")),path=join(directory,"state.sqlite"),oldPath=join(directory,"old.sqlite");
const doc=previous.document,doc2={...doc,nonce:"5".repeat(32)},spec=previous.spec,now=doc.issuedAtMs+1;
const sign=(label:string,text:string)=>{const s=fleet.signFleetDocumentV1(previous.identity,"admin",label,text)?.signature;assert(s);return s;};
const expectation=(value:any)=>({group:value.group,authority:value.authority,origin:value.origin,ownerGeneration:value.ownerGeneration,rosterEpoch:value.rosterEpoch,policyDigest:value.policyDigest,nonce:value.nonce,authorityKey:previous.publicKey,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}});
let store=scratchAcceptedStore(path,true);
async function advance(value:any,before:ReturnType<typeof store.inspect>){
 const canonical=recoveryCheckpointTextV1(value),text=JSON.stringify(value),signature=sign(RECOVERY_CHECKPOINT_LABEL_V1,canonical);
 const digest=createHash("sha256").update(canonical).digest("hex");
 const verified=await verifyRecoveryCheckpointV1(text,signature,expectation(value),store.claim(digest,"new"),()=>now);
 assert(verified.ok);
 const reference=store.advance(verified.checkpoint,before);assert(reference);
 return {text,signature,reference};
}
const first=await advance(doc,null);store.close();await copyFile(path,oldPath);
store=scratchAcceptedStore(path,false);
const next=await advance(doc2,first.reference),challenge="b".repeat(32);
const witness=acceptanceWitnessText({version:1,group:doc.group,issuer:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,
 revision:next.reference.revision,digest:next.reference.digest,challenge,issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs});
const witnessSignature=sign(ACCEPTANCE_WITNESS_LABEL,witness);
const pin={group:doc.group,issuer:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,revision:next.reference.revision,
 digest:next.reference.digest,challenge,authorityKey:previous.publicKey,maximumAgeMs:30000};
const policy:PeerNativeAuthority={version:2,group:doc.group,issuer:doc.authority,issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs,
 expected:{version:2,binarySha256:"f".repeat(64),sourceCutSha256:next.reference.digest,nativeSourceDigest:"c".repeat(64),policies:{
 roster:"b65f452e04ecf94c44930de91e36634ba7a3e306b1ad8cf70a1ac1a6513ff000",storeGate:"973b0c8e7e4d830052a2a60f9cc0d1075ea4462d1f34d568c8bf8f9d3c670f5f",
 workerObservation:"e".repeat(64),workerFleet:"a".repeat(64),workerSummary:"9".repeat(64),
 }}};
const document=peerAuthorityText(policy),signature=sign(PEER_POLICY_LABEL,document);
const files={snapshot:join(dirname(previous.identity),"snapshot.json"),store:join(dirname(previous.identity),"store"),maximumSnapshotBytes:doc.snapshot.bytes};
const badSnapshot=join(directory,"wrong.json");
await writeFile(badSnapshot,"{}",{flag:"wx"});
const run=(observed:unknown=policy.expected,physical=files,active=true)=>{
 const witnessArgs:Parameters<typeof witnessedResume>=[next.text,next.signature,expectation(doc2),store,witness,witnessSignature,()=>active?pin:undefined,()=>now];
 return qualifiesWitnessedPeerNative(witnessArgs,document,signature,observed,physical,30000,new AbortController().signal,()=>now);
};
const results={qualified:await run(),storeDriftRefused:!await run({...policy.expected,policies:{...policy.expected.policies,storeGate:"0".repeat(64)}}),
 wrongSnapshotRefused:!await run(policy.expected,{...files,snapshot:badSnapshot}),revokedPinRefused:!await run(policy.expected,files,false),rollbackRefused:false};
store.close();
await rename(path,join(directory,"latest.sqlite"));
await copyFile(oldPath,path);
store=scratchAcceptedStore(path,false);
results.rollbackRefused=!await run();
store.close();
assert(Object.values(results).every(Boolean),JSON.stringify(results));
await writeFile(join(directory,"results.json"),JSON.stringify({results,synthetic:true,productionAuthority:false}),{flag:"wx"});
console.log(JSON.stringify({results,synthetic:true,productionAuthority:false}));
