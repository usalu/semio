import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,writeFile,rename,readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import cases from "./descriptor-handoff.cases.json" with {type:"json"};
import schema from "./descriptor-handoff.schema.json" with {type:"json"};
import {inspectHandoff} from "./descriptor-handoff.ts";
import {NATIVE_POLICY_AUTHORITY_LABEL,nativePolicyAuthorityTextV1,verifyNativeExpectedV1} from "./native-policy-authority.ts";

const {ensureFleetIdentityV1,signFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
assert(new Ajv({strict:false}).compile(schema)(cases));
const dir=await mkdtemp(join(import.meta.dir,"🗑️generated","descriptor-handoff-"));
const content=Buffer.from("verified executable bytes\n"),foreign=Buffer.from("other candidate bytes\n");
const digest=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");
const group="scratch-descriptor",issuer=group+"-server",now=1798360000000,identity=join(dir,"identity");
const local=await ensureFleetIdentityV1({root:identity,originId:issuer,group,now});
const row={version:1 as const,group,issuer,issuedAtMs:now-1,expiresAtMs:now+15000,expected:{version:1 as const,binarySha256:digest(content),sourceCutSha256:"b".repeat(64),nativeSourceDigest:"c".repeat(64),policies:{roster:"d".repeat(64),workerObservation:"e".repeat(64),workerFleet:"e".repeat(64),workerSummary:"e".repeat(64)}}};
const text=nativePolicyAuthorityTextV1(row),signature=signFleetDocumentV1(identity,"admin",NATIVE_POLICY_AUTHORITY_LABEL,text)?.signature;
assert(signature);
const observations=[];
for(const [i,test] of cases.entries()){
 let active=true;
 const token=await verifyNativeExpectedV1(text,signature,{group,issuer,authorityKey:local.registration.keys.admin!,acceptedSourceCutSha256:row.expected.sourceCutSha256,maximumAgeMs:30000,isCurrent:()=>active},()=>now);
 assert(token);
 const root=join(dir,String(i));await mkdir(root);await writeFile(join(root,"candidate"),content);
 const candidate=join(root,"candidate"),retained=join(root,"old"),other=join(root,"other");
 await writeFile(other,foreign);
 let observed="",called=false;
 const replace=async()=>{await rename(candidate,retained);await rename(other,candidate);};
 const result=await inspectHandoff(candidate,token,async()=>{
  if(test.interference==="replace-before-final")await replace();
  if(test.interference==="modify-before-final")await writeFile(candidate,foreign);
  if(test.interference==="revoke-before-final")active=false;
 },async fd=>{
  called=true;
  if(test.interference==="replace-after-final")await replace();
  const buffer=Buffer.alloc(content.length),read=await fd.read(buffer,0,buffer.length,0);
  observed=digest(buffer.subarray(0,read.bytesRead));return observed;
 });
 assert.equal(result.accepted,test.accepted,test.name);
 assert.equal(called,test.accepted,test.name);
 if(called)assert.equal(observed,row.expected.binarySha256,test.name);
 if(test.interference==="replace-after-final")assert.deepEqual(await readFile(candidate),foreign);
 observations.push({name:test.name,accepted:result.accepted,called,observed});
}
console.log(JSON.stringify({dir,observations}));
