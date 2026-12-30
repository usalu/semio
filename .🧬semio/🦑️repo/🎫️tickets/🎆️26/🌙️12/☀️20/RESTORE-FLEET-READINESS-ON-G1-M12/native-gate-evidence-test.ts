import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {access,lstat,mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {gateNativeV1,stageNativeV1} from "./🗑️generated/native-gate-candidate.mjs";

const testCases=JSON.parse(await readFile(join(import.meta.dir,"native-gate-evidence-cases.json"),"utf8"));
const source="b".repeat(64),wrong="c".repeat(64);
const body='#!/bin/sh\nprintf \"called\\n\" > "$MARKER"\nprintf \'%s\\n\' "$SELF_REPORT"\nexit "$SELF_EXIT"\n';
const installed=body+"# installed\n";
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const root=await mkdtemp(join(import.meta.dir,"🗑️generated","native-evidence-"));
try {
 for(const fixture of testCases){
   const work=join(root,fixture.name),native=join(work,"native"),target=join(native,"repo");
   const oldBody=fixture.same?body:installed,title=join(native,"gate.json"),currentSource=join(native,"repo.digest");
   const targetSha=sha(oldBody),candidateSha=sha(body),candidate=join(work,"candidate"),ran=join(work,"ran");
   await mkdir(native,{recursive:true});
   await writeFile(target,oldBody,{mode:0o755});
   await writeFile(candidate,body,{mode:0o755});
   const before=await lstat(target);
   if(fixture.gate){
    const recorded={version:1,ok:true,sha256:targetSha,atMs:Date.now(),reason:"",...(fixture.gate==="qualified"?{nativeReadinessPolicy:1}:{})};
    await writeFile(title,JSON.stringify(recorded));
    await writeFile(currentSource,source);
   }
   const report={version:1,ok:fixture.reply!=="failure",digest:fixture.reply==="wrong-source"?wrong:source,...(["qualified","wrong-source"].includes(fixture.reply)?{nativeReadinessPolicy:1}:{})};
   const env={MARKER:ran,SELF_REPORT:JSON.stringify(report),SELF_EXIT:fixture.reply==="failure"?"1":"0"};
   const limits={gateMs:2000,gateRetryMs:2000};
   const result=fixture.probe
    ?{action:await gateNativeV1(work,undefined,env,limits)?"allowed":"refused"}
    :await stageNativeV1(work,candidate,env,limits,undefined,{sha256:candidateSha,sourceDigest:source});
   assert.equal(result.action,fixture.action,fixture.name);
   const ranCheck=await access(ran).then(()=>true,()=>false);
   assert.equal(ranCheck,fixture.called,fixture.name);
   const gate=await readFile(title,"utf8").then(text=>JSON.parse(text),()=>null);
   const state=gate===null?"absent":gate.ok!==true?"failed":gate.nativeReadinessPolicy===1?"qualified":"legacy";
   assert.equal(state,fixture.resultGate,fixture.name);
   assert.equal(await readFile(target,"utf8"),fixture.action==="staged"?body:oldBody,fixture.name);
   if(fixture.action!=="staged")assert.equal((await lstat(target)).ino,before.ino,fixture.name);
   if(state==="qualified")assert.equal(gate.sha256,fixture.action==="staged"?candidateSha:targetSha,fixture.name);
   console.log(fixture.name,result.action,state,ranCheck);
 }
}finally{await rm(root,{force:true,recursive:true});}
