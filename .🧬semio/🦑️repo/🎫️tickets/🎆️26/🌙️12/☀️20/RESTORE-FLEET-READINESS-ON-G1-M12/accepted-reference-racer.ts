import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";

const result=resolve(process.argv[2]!),digit=process.argv[3],base=resolve(import.meta.dir,"🗑️generated");
if(dirname(dirname(result))!==base||!dirname(result).startsWith(join(base,"accepted-ref-"))||!(digit==="3"||digit==="4"))throw Error("scratch contender required");
const previous=JSON.parse(await readFile(result,"utf8")),child=JSON.parse(await readFile(join(dirname(result),"child.json"),"utf8"));assert(previous.synthetic&&child.synthetic);
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const state=scratchAcceptedStore(join(dirname(result),"state.sqlite.held"),false),doc={...previous.document,nonce:digit.repeat(32)},encoded=recoveryCheckpointTextV1(doc),digest=createHash("sha256").update(encoded).digest("hex"),signature=fleet.signFleetDocumentV1(previous.identity,"admin",RECOVERY_CHECKPOINT_LABEL_V1,encoded)?.signature;assert(signature);
const spec=previous.spec,expect={group:doc.group,authority:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,rosterEpoch:doc.rosterEpoch,policyDigest:doc.policyDigest,nonce:doc.nonce,authorityKey:previous.publicKey,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}};
const checked=await verifyRecoveryCheckpointV1(JSON.stringify(doc),signature,expect,state.claim(digest,"new"),()=>doc.issuedAtMs+1);assert(checked.ok);
const next=state.advance(checked.checkpoint,child.next);state.close();
await writeFile(join(dirname(result),`race-${digit}.json`),JSON.stringify({digit,accepted:!!next,next:next??null,synthetic:true}),{flag:"wx"});
console.log(JSON.stringify({digit,accepted:!!next,synthetic:true}));
