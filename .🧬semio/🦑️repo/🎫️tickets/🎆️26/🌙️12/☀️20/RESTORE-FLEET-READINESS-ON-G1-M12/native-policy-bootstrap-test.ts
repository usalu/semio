import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {access,lstat,mkdir,mkdtemp,readFile,readdir,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {gateNativeV1,nativeEngineV1,nativeSelfCheckV1,stageNativeV1,publishNativeV1,promoteNativeV1,promoteVerifiedNativeV1,testNativeAuthorityV1,testNativeStageFaultV1} from "./🗑️generated/native-policy-bootstrap-test-candidate.mjs";
import {gateNativeV1 as heldGate,stageNativeV1 as heldStage} from "./🗑️generated/native-policy-bootstrap-held-candidate.mjs";
import {nativePolicyAuthorityTextV1,verifyNativeExpectedV1,NATIVE_POLICY_AUTHORITY_LABEL} from "./native-policy-authority.ts";
import Ajv from "ajv";
import attestationSchema from "./native-policy-attestation.schema.json" with {type:"json"};
import custodySchema from "./native-stage-custody.schema.json" with {type:"json"};

const cases=JSON.parse(await readFile(join(import.meta.dir,"native-policy-bootstrap-cases.json"),"utf8"));
const root=await mkdtemp(join(import.meta.dir,"🗑️generated","policy-bootstrap-"));
const fleet=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const identity=join(root,"issuer"),now=1798340001000;
const registration=await fleet.ensureFleetIdentityV1({root:identity,originId:"scratch-server",group:"scratch",now});
const source="b".repeat(64),cut="c".repeat(64),bad="d".repeat(64),policies={roster:"1".repeat(64),workerObservation:"2".repeat(64),workerFleet:"3".repeat(64),workerSummary:"4".repeat(64)};
const script='#!/bin/sh\nprintf "called\\n" >> "$MARKER"\nprintf \'%s\\n\' "$SELF_REPORT"\nif [ "$SELF_MUTATE" = 1 ]; then printf "#changed\\n" >> "$0"; fi\nexit "$SELF_EXIT"\n';
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),candidateSha=sha(script);
const limits={gateMs:2000,gateRetryMs:2000};
const owner=()=>({version:1,binarySha256:candidateSha,sourceCutSha256:cut,nativeSourceDigest:source,policies:{...policies}});
const report=()=>({version:1,ok:true,digest:source,nativeReadinessPolicy:{version:1,policies:{...policies}}});
const validateExpected=new Ajv({allErrors:true,strict:false}).compile(attestationSchema.definitions.Expected);
assert.equal(validateExpected(owner()),true);
assert.equal(validateExpected({...owner(),nativeSourceDigest:"bad"}),false);
async function tokenFor(expected:any,isCurrent=()=>true){
 const document={version:1,group:"scratch",issuer:"scratch-server",issuedAtMs:now,expiresAtMs:now+10000,expected},text=nativePolicyAuthorityTextV1(document);
 const signed=fleet.signFleetDocumentV1(identity,"admin",NATIVE_POLICY_AUTHORITY_LABEL,text);assert(signed?.signature);
 const token=await verifyNativeExpectedV1(text,signed.signature,{group:"scratch",issuer:"scratch-server",authorityKey:registration.registration.keys.admin,acceptedSourceCutSha256:expected.sourceCutSha256,maximumAgeMs:10000,isCurrent},()=>now+1);
 assert(token);return token;
}
for(const fixture of cases){
 const entry=join(root,fixture.mode),native=join(entry,"native"),target=join(native,"repo"),candidate=join(entry,"candidate"),marker=join(entry,"ran");
 await mkdir(native,{recursive:true}); await writeFile(target,script+"#old\n",{mode:0o755}); await writeFile(candidate,script,{mode:0o755});
 const before=await lstat(target),expected=owner(),result=report();
 if(fixture.mode==="wrong-binary")expected.binarySha256=bad;
 if(fixture.mode==="wrong-owner")result.nativeReadinessPolicy.policies.workerSummary=bad;
 if(fixture.mode==="missing-owner")delete (result.nativeReadinessPolicy.policies as any).workerFleet;
 if(fixture.mode==="malformed-owner")result.nativeReadinessPolicy.policies.workerFleet="bad";
 if(fixture.mode==="missing-policy")delete (result as any).nativeReadinessPolicy;
 if(fixture.mode==="wrong-native-source")result.digest=bad;
 if(fixture.mode==="failed-check")result.ok=false;
 if(fixture.mode==="failed-gate-write")await mkdir(join(native,"gate.json"));
 if(fixture.mode!=="missing-authority")testNativeAuthorityV1(entry,await tokenFor(expected));
 const env={MARKER:marker,SELF_REPORT:JSON.stringify(result),SELF_EXIT:fixture.mode==="failed-check"?"1":"0",SELF_MUTATE:fixture.mode==="mutating-selfcheck"?"1":"0"};
 const actual=await stageNativeV1(entry,candidate,env,limits,undefined,{sha256:candidateSha,sourceDigest:source});
 assert.equal(actual.action,fixture.outcome,fixture.name);
 if(fixture.outcome==="refused"){assert.equal((await lstat(target)).ino,before.ino,fixture.name);assert.equal(await readFile(target,"utf8"),script+"#old\n",fixture.name);}
 if(fixture.mode==="missing-authority"||fixture.mode==="wrong-binary")assert.equal(await access(marker).then(()=>true,()=>false),false);
 if(fixture.mode==="cold"){
  const gate=JSON.parse(await readFile(join(native,"gate.json"),"utf8"));
  assert.deepEqual(gate.nativeReadinessPolicy,result.nativeReadinessPolicy); assert.equal(gate.sourceCutSha256,cut); assert.equal(gate.nativeSourceDigest,source);
  assert.equal(await gateNativeV1(entry,undefined,env,limits),true);
  assert.equal((await readFile(marker,"utf8")).trim().split("\n").length,1);
  assert.equal(nativeEngineV1(entry,entry,{}).command,target);
  assert.equal((await nativeSelfCheckV1(target,env,limits,entry)).ok,true);
  testNativeAuthorityV1(entry,await tokenFor(owner()));
  assert.equal(nativeEngineV1(entry,entry,{}),undefined);
  assert.throws(()=>publishNativeV1(join(root,"reissued-store"),target,{authorityEntry:entry,publisher:"scratch-server",sourceDigest:source}));
  assert.equal(await gateNativeV1(entry,undefined,{...env,SELF_EXIT:"1"},limits),false);
  testNativeAuthorityV1(entry,await tokenFor({...owner(),sourceCutSha256:bad}));
  assert.equal(await gateNativeV1(entry,undefined,{...env,SELF_EXIT:"1"},limits),false);
  assert.equal(nativeEngineV1(entry,entry,{}),undefined);
 }
}
const inferred=join(root,"forged"),native=join(inferred,"native"),target=join(native,"repo"),marker=join(inferred,"ran");
await mkdir(native,{recursive:true}); await writeFile(target,script,{mode:0o755}); testNativeAuthorityV1(inferred,owner());
assert.equal((await nativeSelfCheckV1(target,{MARKER:marker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits,inferred)).ok,false);
testNativeAuthorityV1(inferred,await tokenFor(owner()));
await writeFile(join(native,"gate.json"),JSON.stringify({version:1,ok:true,sha256:candidateSha,sourceCutSha256:cut,nativeSourceDigest:source,nativeReadinessPolicy:report().nativeReadinessPolicy,atMs:Date.now()}));
assert.equal(nativeEngineV1(inferred,inferred,{}),undefined);
await writeFile(join(inferred,"engine"),"rust");
assert.equal(nativeEngineV1(inferred,inferred,{SEMIO_FLEET_REPO:target}),undefined);
assert.equal(await gateNativeV1(inferred,undefined,{MARKER:marker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"1"},limits),false);
assert.equal(await access(marker).then(()=>true,()=>false),true);
assert.throws(()=>publishNativeV1(join(root,"store"),target,{publisher:"scratch-server",sourceDigest:source}));
assert.throws(()=>promoteNativeV1(join(root,"store"),{flight:"scratch"}));
assert.equal(await promoteVerifiedNativeV1(join(root,"store"),{launched:candidateSha,uptimeMs:9999999,rebaselineAgeMs:null,healthy:true,flight:"scratch",milliseconds:1000}),false);
assert.equal(await access(join(root,"store")).then(()=>true,()=>false),false);
const partial=join(root,"post-rename-failure"),partialNative=join(partial,"native"),partialTarget=join(partialNative,"repo"),partialCandidate=join(partial,"candidate"),partialMarker=join(partial,"ran");
await mkdir(partialNative,{recursive:true}); await writeFile(partialTarget,script+"#old\n",{mode:0o755}); await writeFile(partialCandidate,script,{mode:0o755}); await mkdir(join(partialNative,"repo.digest"));
testNativeAuthorityV1(partial,await tokenFor(owner()));
const partialResult=await stageNativeV1(partial,partialCandidate,{MARKER:partialMarker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits);
assert.equal(partialResult.action,"refused"); assert.equal(nativeEngineV1(partial,partial,{}),undefined);
assert.equal(await readFile(partialTarget,"utf8"),script+"#old\n");
assert.equal(await access(join(partialNative,"stage.pending")).then(()=>true,()=>false),true);
const custodyCases=JSON.parse(await readFile(join(import.meta.dir,"native-stage-custody-cases.json"),"utf8"));
assert.equal(new Ajv({allErrors:true,strict:false}).compile(custodySchema)(custodyCases),true);
for(const fixture of custodyCases){
 const faults=fixture.faults as string[];
 const name=fixture.name,entry=join(root,"fault-"+name.replaceAll(" ","-")),dir=join(entry,"native"),oldTarget=join(dir,"repo"),oldDigest=join(dir,"repo.digest"),oldGate=join(dir,"gate.json"),incoming=join(entry,"candidate"),ran=join(entry,"ran");
 await mkdir(dir,{recursive:true});await writeFile(oldTarget,script+"#old\n",{mode:0o755});await writeFile(oldDigest,"old-digest");await writeFile(oldGate,'{"old":true}');await writeFile(incoming,script,{mode:0o755});
 const originalInodes=await Promise.all([oldTarget,oldDigest,oldGate].map(async path=>(await lstat(path)).ino));
 testNativeAuthorityV1(entry,await tokenFor(owner()));testNativeStageFaultV1(faults,(point:string)=>{
  if(fixture.foreign==="target"&&point==="after-target")writeFileSync(oldTarget,"foreign-target");
  if(fixture.foreign==="gate"&&point==="after-gate")writeFileSync(oldGate,"foreign-gate");
 });
 const result=await stageNativeV1(entry,incoming,{MARKER:ran,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits);
 testNativeStageFaultV1([]);assert.equal(result.action,"refused",name);assert.equal(nativeEngineV1(entry,entry,{}),undefined,name);
 const uncertain=fixture.expected==="held",pending=join(dir,"stage.pending");
 if(uncertain){
  assert.equal(await access(pending).then(()=>true,()=>false),true,name);
  assert.equal(await readFile(join(pending,"target.old"),"utf8"),script+"#old\n",name);
  assert.equal(await readFile(join(pending,"digest.old"),"utf8"),"old-digest",name);
  assert.equal(await readFile(join(pending,"gate.old"),"utf8"),'{"old":true}',name);
  assert.deepEqual(await Promise.all(["target.old","digest.old","gate.old"].map(async path=>(await lstat(join(pending,path))).ino)),originalInodes,name);
  assert.equal(await readFile(join(pending,"target.old.bytes"),"utf8"),script+"#old\n",name);
  if(fixture.foreign==="target")assert.equal(await readFile(oldTarget,"utf8"),"foreign-target",name);
  if(fixture.foreign==="gate")assert.equal(await readFile(oldGate,"utf8"),"foreign-gate",name);
  assert.equal(await readFile(incoming,"utf8"),script,name);
  assert.equal(await gateNativeV1(entry,undefined,{MARKER:ran,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits),false,name);
  const beforeRetry=await readFile(ran,"utf8");
  assert.equal((await stageNativeV1(entry,incoming,{MARKER:ran,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits)).action,"refused",name);
  assert.equal(await readFile(ran,"utf8"),beforeRetry,name);
 }else{
  assert.equal(await readFile(oldTarget,"utf8"),script+"#old\n",name);
  assert.equal(await readFile(oldDigest,"utf8"),"old-digest",name);
  assert.equal(await readFile(oldGate,"utf8"),'{"old":true}',name);
  assert.deepEqual(await Promise.all([oldTarget,oldDigest,oldGate].map(async path=>(await lstat(path)).ino)),originalInodes,name);
  assert.equal(await access(pending).then(()=>true,()=>false),false,name);
  const saved=(await readdir(dir)).filter(x=>x.startsWith("stage.saved."));assert.equal(saved.length,1,name);
  const custody=join(dir,saved[0],"custody");
  assert.equal(await readFile(join(custody,"target.old"),"utf8"),script+"#old\n",name);
  assert.equal(await readFile(join(custody,"digest.old"),"utf8"),"old-digest",name);
  assert.equal(await readFile(join(custody,"gate.old"),"utf8"),'{"old":true}',name);
 }
}
assert.equal(await heldGate(inferred,undefined,{MARKER:marker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits),false);
assert.equal((await heldStage(inferred,target,{MARKER:marker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits)).action,"refused");
const wrongDoc={version:1,group:"scratch",issuer:"scratch-server",issuedAtMs:now,expiresAtMs:now+10000,expected:owner()},wrongText=nativePolicyAuthorityTextV1(wrongDoc);
const wrongSignature=fleet.signFleetDocumentV1(identity,"admin",NATIVE_POLICY_AUTHORITY_LABEL,wrongText).signature;
const wrongCutToken=await verifyNativeExpectedV1(wrongText,wrongSignature,{group:"scratch",issuer:"scratch-server",authorityKey:registration.registration.keys.admin,acceptedSourceCutSha256:bad,maximumAgeMs:10000,isCurrent:()=>true},()=>now+1);
assert.equal(wrongCutToken,undefined);testNativeAuthorityV1(inferred,wrongCutToken);
assert.equal((await nativeSelfCheckV1(target,{MARKER:marker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits,inferred)).ok,false);
const wrongIssuerToken=await verifyNativeExpectedV1(wrongText,wrongSignature,{group:"scratch",issuer:"scratch-other",authorityKey:registration.registration.keys.admin,acceptedSourceCutSha256:cut,maximumAgeMs:10000,isCurrent:()=>true},()=>now+1);
assert.equal(wrongIssuerToken,undefined);
let live=true;testNativeAuthorityV1(inferred,await tokenFor(owner(),()=>live));live=false;
assert.equal((await nativeSelfCheckV1(target,{MARKER:marker,SELF_REPORT:JSON.stringify(report()),SELF_EXIT:"0"},limits,inferred)).ok,false);
console.log(JSON.stringify({cases:cases.length,warm:"passed",stale:"refused",forged:"refused",revoked:"refused",directPublication:"refused",root}));
