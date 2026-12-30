import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import cases from "./accepted-crash.cases.json" with {type:"json"};
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";

const root=resolve(process.argv[2]!),index=Number(process.argv[3]),base=resolve(import.meta.dir,"🗑️generated");
if(dirname(root)!==base||!root.startsWith(join(base,"accepted-crash-"))||!Number.isInteger(index)||!cases[index])throw Error("scratch child required");
const input=JSON.parse(await readFile(join(root,"input.json"),"utf8")),previous=JSON.parse(await readFile(input.input,"utf8"));assert(input.synthetic&&previous.synthetic&&!previous.productionAuthority);
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const state=scratchAcceptedStore(join(root,String(index),"state.sqlite"),false,point=>{if(point===cases[index]!.point)process.kill(process.pid,"SIGKILL");});
const doc=previous.document,encoded=recoveryCheckpointTextV1(doc),digest=createHash("sha256").update(encoded).digest("hex"),signature=fleet.signFleetDocumentV1(previous.identity,"admin",RECOVERY_CHECKPOINT_LABEL_V1,encoded)?.signature;assert(signature);
const spec=previous.spec,expect={group:doc.group,authority:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,rosterEpoch:doc.rosterEpoch,policyDigest:doc.policyDigest,nonce:doc.nonce,authorityKey:previous.publicKey,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}};
const checked=await verifyRecoveryCheckpointV1(JSON.stringify(doc),signature,expect,state.claim(digest,"new"),()=>doc.issuedAtMs+1);assert(checked.ok);
state.advance(checked.checkpoint,null);
throw Error("requested termination point was not reached");
