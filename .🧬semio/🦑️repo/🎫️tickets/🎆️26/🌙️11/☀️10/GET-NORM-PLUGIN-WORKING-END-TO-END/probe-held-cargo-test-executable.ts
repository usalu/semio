#!/usr/bin/env repo
import assert from "node:assert/strict";
import {basename,isAbsolute,join,resolve} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {buildAdmittedCargoArtifactsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {withCapturedCargoArtifactsTaskV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts";
import {decodeCargoProvenanceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

/** 🧪️ Probes whether a held Cargo artifact can capture and execute one exact unit-test target. */
class HeldCargoTestProbe extends BundleScript{
 async run(segments:string[]):Promise<void>{
  assert.equal(segments.length,5);
  const [root,digest,relativeManifest,packageName,law]=segments as [string,string,string,string,string];
  assert.ok(isAbsolute(root)&&resolve(root)===root&&/^[a-f0-9]{64}$/.test(digest));
  assert.ok(!isAbsolute(relativeManifest)&&!relativeManifest.split("/").includes("..")&&basename(relativeManifest)==="Cargo.toml");
  assert.match(packageName,/^[a-z][a-z0-9-]*$/);
  assert.match(law,/^[a-zA-Z0-9_]+(?:::[a-zA-Z0-9_]+)*$/);
  const control=scriptCompilerAdmissionControlV1(this.invocation,"norm:held-test-executable-probe",0);
  await withExistingCheckoutSnapshotV1(this.repoRoot,root,control.signal,async snapshot=>{
   assert.equal(snapshot.digest,digest);
   const manifest=join(snapshot.root,relativeManifest),invocation=this.invocation;
   await buildAdmittedCargoArtifactsV1(manifest,["-p",packageName,"--tests","--jobs","1"],this.repoRoot,{invocation,control,producer:"artifact",sourceRoot:snapshot.root,consume:token=>withCapturedCargoArtifactsTaskV1(token,async view=>{
    const provenance=decodeCargoProvenanceV1(view.observation);
    assert.equal(provenance.status,0);
    assert.equal(provenance.manifest,manifest);
    const candidates=provenance.units.flatMap(({message,artifacts})=>{
     const profile=message.profile as {test?:boolean}|undefined,target=message.target as {kind?:string[]}|undefined;
     if(message.manifest_path!==manifest||profile?.test!==true||!target?.kind?.includes("lib")||typeof message.executable!=="string")return [];
     const compiled=artifacts.find(({path})=>path===message.executable);
     const executable=view.files.get(basename(message.executable));
     return executable&&compiled?.sha256?[{executable,sha256:compiled.sha256}]:[];
    });
    assert.equal(candidates.length,1,"Selected Cargo library test executable");
    const [{executable,sha256}]=candidates as [{executable:string;sha256:string}];
    const options={control:view.control,env:process.env,output:{maximumBytes:262144,maximumLines:4096}};
    await view.recheck();
    const listing=await captureOwnedCommandResultV1(executable,["--list","--format","terse"],snapshot.root,options);
    assert.equal(listing.status,0,listing.stderr);
    assert.equal(listing.stdout.split(/\r?\n/).filter(line=>line===law+": test").length,1);
    const run=await captureOwnedCommandResultV1(executable,[law,"--exact","--test-threads","1"],snapshot.root,options);
    assert.equal(run.status,0,run.stdout+"\n"+run.stderr);
    assert.ok(run.stdout.split(/\r?\n/).includes("test "+law+" ... ok"),run.stdout);
    assert.match(run.stdout,/test result: ok\. 1 passed; 0 failed; 0 ignored/);
    await view.recheck();
    console.log(JSON.stringify({sourceDigest:digest,package:packageName,law,sha256,observationSha256:view.observationSha256,stdout:run.stdout}));
   })});
  });
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("test",HeldCargoTestProbe),{invocation}));
