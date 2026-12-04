import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream,watch} from "node:fs";
import {lstat,readFile} from "node:fs/promises";
import {basename,dirname,join,resolve} from "node:path";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,scriptInvocationEnvironment,scriptResourceProcessEnvironmentV1,withRequestedIssuedResourceControlV1,withScriptProcessEnvelope} from "./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1} from "./🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {captureFrozenRepoReleaseSourceV1,priorRepoReleaseForSourceVerificationV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/checkout.ts";
import {selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";

const [workspace,state]=process.argv.slice(2,4).map(path=>resolve(path));
const [mode,worker,workerDigest]=process.argv.slice(4);
assert.ok(workspace&&state);
const envelope=createScriptProcessEnvelope({version:1,owner:"test:warm-checkout",maximumElapsedMilliseconds:840000},{},Date.now());
if(mode==="install"){
 assert.ok(worker&&workerDigest);
 const document=await readFile(join(dirname(worker),"release-source.json"));
 const binary=createHash("sha256").update(await readFile(worker)).digest("hex");
 const facts=JSON.parse(document.toString());
 assert.equal(binary,facts.binary.sha256);
 assert.equal(facts.source,workerDigest);
 const release=createHash("sha256").update(document).digest("hex");
 await withScriptProcessEnvelope(envelope,async original=>{
  const control=createIssuedResourceControlV1(original,"test:verified-release-publication",30000);
  const child=Bun.spawn([worker,"--semio-publish-installation",binary,"release",release],{cwd:workspace,
   env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(original,process.env)),signal:control.signal,stdout:"inherit",stderr:"inherit"});
  assert.equal(await child.exited,0);
 });
 const installed=priorRepoReleaseForSourceVerificationV1();
 assert.equal(installed?.digest,binary);
 assert.equal(installed.releaseDigest,release);
 console.log(JSON.stringify({kind:"verified-private-install",...installed}));
 process.exit(0);
}
const prior=priorRepoReleaseForSourceVerificationV1();
assert.ok(prior,"Verified installed release required");
if(worker&&mode!=="existing"){
 const digest=createHash("sha256");
 for await(const part of createReadStream(worker))digest.update(part);
 assert.equal(digest.digest("hex"),workerDigest);
}
process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
console.log(JSON.stringify({workspace,state,prior:prior.digest,release:prior.releaseDigest,mode,workerDigest}));
const protocol=checkoutSnapshotProtocolV1();
await withScriptProcessEnvelope(envelope,async original=>{
 const control=createIssuedResourceControlV1(original,"test:warm-checkout",830000);
 if(mode==="existing"){
  assert.ok(worker,"Expected sealed root required");
  assert.ok(await selectNativeSourceFileReaderV1(prior.executable,original,control,workspace,control.signal),"Installed observer lacks byte-and-mode support");
  const rowsPath=join(worker,protocol.rowsName),text=await readFile(rowsPath),before=await lstat(worker,{bigint:true});
  const digest=createHash("sha256").update(text).digest("hex");
  assert.equal(digest.slice(0,protocol.idCharacters),basename(worker));
  const started=performance.now();
  const stop=new AbortController();
  const ownStage=".t"+process.pid+"-";
  const guardian=watch(dirname(worker),(_event,name)=>{
   if(name?.startsWith(ownStage))stop.abort(Error("Verification-only trial refused a cold staging directory"));
  });
  guardian.on("error",error=>stop.abort(error));
  const cut=await withRequestedIssuedResourceControlV1(control,0,
   issued=>captureFrozenRepoReleaseSourceV1(workspace,original,issued,prior),stop.signal).finally(()=>guardian.close());
  assert.equal(cut.state,state);
  assert.equal(cut.root,worker);
  assert.equal(cut.digest,digest);
  assert.equal(cut.attempts,0);
  assert.equal(cut.reused,true);
  assert.equal((await lstat(cut.root,{bigint:true})).ino,before.ino);
  assert.ok((await readFile(rowsPath)).equals(text));
  console.log(JSON.stringify({label:"registered-warm",files:cut.files,links:cut.links,bytes:cut.bytes,digest:cut.digest,reused:cut.reused,attempts:cut.attempts,milliseconds:Math.round(performance.now()-started)}));
  return;
 }
 const direct=worker?await selectNativeSourceFileReaderV1(worker,original,control,workspace,control.signal):undefined;
 if(worker)assert.ok(direct,"Mode-aware worker required");
 let digest="",inode=0n,canonical=Buffer.alloc(0);
 for(const [label,observer] of [["initial",undefined],["warm",prior],["recopy",undefined]] as const){
  const started=performance.now();
  let samples=0;
  const cut=direct&&label==="warm"?await captureCheckoutSnapshotV1({workspace,omitGeneratedOutputLinks:true,signal:control.signal,
   fileObserver:root=>({maximumFiles:SOURCE_DIGEST_WORKER_V1.maximumFiles,async read(paths,signal){
    const result=await direct(root,paths,signal);
    samples+=result?.filter(sample=>sample!==null).length??0;
    return result;
   }})}):await captureFrozenRepoReleaseSourceV1(workspace,original,control,observer);
  assert.equal(cut.state,state);
  const row=await lstat(cut.root,{bigint:true}),text=await readFile(join(cut.root,protocol.rowsName));
  if(digest){
   assert.equal(cut.digest,digest);
   assert.equal(row.ino,inode);
   assert.ok(text.equals(canonical));
   assert.equal(cut.reused,true);
   assert.equal(cut.attempts===0,label==="warm"&&mode!=="unsupported");
   if(direct&&label==="warm")assert.equal(samples,cut.files*2);
  }else{
   digest=cut.digest;
   inode=row.ino;
   canonical=text;
   assert.equal(cut.reused,false);
  }
  console.log(JSON.stringify({label,files:cut.files,links:cut.links,bytes:cut.bytes,digest:cut.digest,reused:cut.reused,attempts:cut.attempts,samples,milliseconds:Math.round(performance.now()-started)}));
 }
});
