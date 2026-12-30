import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";

const resultPath=resolve(process.argv[2]!),base=resolve(import.meta.dir,"🗑️generated");
if(dirname(dirname(resultPath))!==base||!dirname(resultPath).startsWith(join(base,"accepted-ref-")))throw Error("scratch result required");
const previous=JSON.parse(await readFile(resultPath,"utf8"));assert(previous.synthetic&&!previous.productionAuthority);
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const state=scratchAcceptedStore(join(dirname(resultPath),"state.sqlite.held"),false),doc={...previous.document,nonce:"2".repeat(32)},encoded=recoveryCheckpointTextV1(doc),digest=createHash("sha256").update(encoded).digest("hex"),signature=fleet.signFleetDocumentV1(previous.identity,"admin",RECOVERY_CHECKPOINT_LABEL_V1,encoded)?.signature;assert(signature);
const spec=previous.spec,expect={group:doc.group,authority:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,rosterEpoch:doc.rosterEpoch,policyDigest:doc.policyDigest,nonce:doc.nonce,authorityKey:previous.publicKey,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}};
const checked=await verifyRecoveryCheckpointV1(JSON.stringify(doc),signature,expect,state.claim(digest,"new"),()=>doc.issuedAtMs+1);assert(checked.ok);
assert.equal(state.advance(checked.checkpoint,null),undefined);
const next=state.advance(checked.checkpoint,previous.second);assert(next);assert.equal(next.revision,3);assert.deepEqual(state.inspect(),next);state.close();
await writeFile(join(dirname(resultPath),"child.json"),JSON.stringify({previous:previous.second,next,staleRefused:true,synthetic:true}),{flag:"wx"});
console.log(JSON.stringify({processIndependentAdvance:true,revision:next.revision,synthetic:true}));
