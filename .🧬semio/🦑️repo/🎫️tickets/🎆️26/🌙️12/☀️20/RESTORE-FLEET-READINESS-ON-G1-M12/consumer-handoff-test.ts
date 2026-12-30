import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {constants} from "node:fs";
import {mkdir,mkdtemp,open,readFile,rename,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import Ajv from "ajv";
import cases from "./consumer-handoff.cases.json" with {type:"json"};
import schema from "./consumer-handoff.schema.json" with {type:"json"};
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";
import {ACCEPTANCE_WITNESS_LABEL,acceptanceWitnessText} from "./acceptance-witness.ts";
import {PEER_POLICY_LABEL,peerAuthorityText,type PeerNativeAuthority} from "./peer-native-owner-wire-1333.ts";

const base=resolve(import.meta.dir,"🗑️generated"),input=resolve(process.argv[2]!);
if(dirname(dirname(input))!==base||!dirname(input).startsWith(join(base,"accepted-ref-")))throw Error("synthetic scratch input required");
const previous=JSON.parse(await readFile(input,"utf8"));assert(previous.synthetic&&!previous.productionAuthority);assert(new Ajv({strict:false}).compile(schema)(cases));
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const root=await mkdtemp(join(base,"consumer-handoff-")),doc=previous.document,spec=previous.spec,now=doc.issuedAtMs+1;
const sign=(label:string,text:string)=>{const s=fleet.signFleetDocumentV1(previous.identity,"admin",label,text)?.signature;assert(s);return s;};
const expect={group:doc.group,authority:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,rosterEpoch:doc.rosterEpoch,policyDigest:doc.policyDigest,nonce:doc.nonce,authorityKey:previous.publicKey,requiredOrigins:spec.roster,maximumAgeMs:30000,catchup:{baseSha256:spec.baseSha256,starts:spec.starts}};
const checkpointText=JSON.stringify(doc),canonical=recoveryCheckpointTextV1(doc),checkpointSignature=sign(RECOVERY_CHECKPOINT_LABEL_V1,canonical),cut=createHash("sha256").update(canonical).digest("hex"),state=scratchAcceptedStore(join(root,"state.sqlite"),true);
const verified=await verifyRecoveryCheckpointV1(checkpointText,checkpointSignature,expect,state.claim(cut,"new"),()=>now);assert(verified.ok);const reference=state.advance(verified.checkpoint,null);assert(reference);state.close();
const witness=acceptanceWitnessText({version:1,group:doc.group,issuer:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,revision:reference.revision,digest:reference.digest,challenge:"b".repeat(32),issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs}),witnessSignature=sign(ACCEPTANCE_WITNESS_LABEL,witness);
const pin={group:doc.group,issuer:doc.authority,origin:doc.origin,ownerGeneration:doc.ownerGeneration,revision:reference.revision,digest:reference.digest,challenge:"b".repeat(32),authorityKey:previous.publicKey,maximumAgeMs:30000};
const original=Buffer.from("synthetic verified descriptor\n"),foreign=Buffer.from("synthetic foreign descriptor\n"),binary=createHash("sha256").update(original).digest("hex");
const authority:PeerNativeAuthority={version:2,group:doc.group,issuer:doc.authority,issuedAtMs:doc.issuedAtMs,expiresAtMs:doc.expiresAtMs,expected:{version:2,binarySha256:binary,sourceCutSha256:cut,nativeSourceDigest:"c".repeat(64),policies:{roster:"b".repeat(64),workerObservation:"e".repeat(64),workerFleet:"a".repeat(64),workerSummary:"9".repeat(64),storeGate:"d".repeat(64)}}};
const policyText=peerAuthorityText(authority),policySignature=sign(PEER_POLICY_LABEL,policyText),files={snapshot:join(dirname(previous.identity),"snapshot.json"),store:join(dirname(previous.identity),"store"),maximumSnapshotBytes:doc.snapshot.bytes};
const outcomes=[];
for(const [index,test] of cases.entries()){
 const name=`case-${index}`,dir=join(root,name),candidate=join(dir,"candidate"),other=join(dir,"foreign");await mkdir(dir);await writeFile(candidate,original);await writeFile(other,foreign);await writeFile(join(dir,"original"),original);
 await writeFile(join(dir,"pin.json"),JSON.stringify(test.mode==="revoked"?{...pin,revision:pin.revision+1}:pin));
 const handle=await open(test.mode==="wrong-descriptor"?other:candidate,constants.O_RDONLY|constants.O_NOFOLLOW);
 const child=spawn(process.execPath,[join(import.meta.dir,"consumer-handoff-child.ts"),root],{stdio:["pipe","pipe","pipe",handle.fd]});await handle.close();
 let stdout="",stderr="";child.stdout.setEncoding("utf8");child.stderr.setEncoding("utf8");child.stdout.on("data",data=>stdout+=data);child.stderr.on("data",data=>stderr+=data);
 const ended=new Promise<{code:number|null;signal:string|null}>((done,reject)=>{child.once("error",reject);child.once("close",(code,signal)=>done({code,signal}));});
 const timer=setTimeout(()=>child.kill("SIGKILL"),15000);
 if(test.mode==="replace"){await rename(candidate,join(dir,"old"));await writeFile(candidate,foreign);}
 if(test.mode==="mutate")await writeFile(candidate,foreign);
 child.stdin.end(JSON.stringify({synthetic:true,pin:`${name}/pin.json`,checkpointText,checkpointSignature,expect,witness,witnessSignature:test.mode==="bad-signature"?"A".repeat(86):witnessSignature,policyText,policySignature,files,now}));
 const exit=await ended;clearTimeout(timer);assert.equal(exit.code,0,stderr);const answer=JSON.parse(stdout);assert.equal(answer.accepted,test.accepted,test.name);
 if(test.accepted)assert.equal(answer.digest,binary,test.name);
 outcomes.push({mode:test.mode,accepted:answer.accepted,digest:answer.digest??null,device:answer.device??null,inode:answer.inode??null});
}
await writeFile(join(root,"results.json"),JSON.stringify({outcomes,binary,foreign:createHash("sha256").update(foreign).digest("hex"),synthetic:true,productionAuthority:false}),{flag:"wx"});
console.log(JSON.stringify({cases:outcomes.length,root,synthetic:true,productionAuthority:false}));
