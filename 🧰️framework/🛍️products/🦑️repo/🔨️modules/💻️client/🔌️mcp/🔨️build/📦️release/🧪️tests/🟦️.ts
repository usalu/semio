import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {gunzipSync} from "node:zlib";
import {releaseSnapshotLockScopeV1} from "../checkout.ts";
import {settleSnapshotCargoLocksV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {createHash,generateKeyPairSync,sign,verify} from "node:crypto";
import {chmod,mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import {captureCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {nativeRepoPublicationV1} from "../../📍️publication/🟦️.ts";
import {observeFrozenRepoExecutablesV1,priorRepoReleaseForSourceVerificationV1,repoReleaseInputsV1,repoReleasePlacementV1,stageFrozenRepoReleaseV1,verifyFrozenRepoReleaseSourceV1} from "../🟦️.ts";
import {nativeRepoExecutableEvidenceV1} from "../../../📥️installation/✅️verification/🟨️.mjs";
import {machOSignatureDefectV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔏️signature/🟦️.ts";
import {withNativeRepoInstallationArtifactV1} from "../../../📥️installation/✅️verification/📦️release/🟦️.ts";
import schema from "../🔣️.json" with {type:"json"};

import {buildCacheDecisionV1} from "../../../../../📚️library/🏗️build/🧮️task-model/🟦️.ts";
import {invocationPlanRequestV1} from "../../../../../📚️library/🏗️build/🧭️invocation/🛰️plan/🟦️.ts";
import {snapshotDueV1,type snapshotRunV1} from "../../../../../📚️library/🏗️build/📸️snapshot/🟦️.ts";
import {snapshotDoorV1} from "../../../../../📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts";
import {runBuildDoorV1} from "../../../../../📚️library/🏗️build/🚪️door/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../📚️library/🏗️build/📥️caller/🟦️.ts";
import {createBuildBootstrapCapabilitiesV1} from "../../../../../📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import {readNativeRepoRecoveryPlanV1,runNativeRepoRecoveryV1} from "../../../../../📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts";
import recoverySchema from "../../../../../📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧬️schema/🔣️.json" with {type:"json"};
import {nativeRepoRecoveryPortsV1} from "../../../../../📚️library/🏗️build/🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts";
import {Database} from "bun:sqlite";
import {greenReceiptOfBuildV1,greenReceiptTextV1,greenReceiptVerifiedV1,greenVerifiedV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {selectNativeSourceFileReaderV1} from "../../../../../📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";

const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

const fixtureBytes=(platform:keyof typeof fixture.nativeBinaries):Buffer=>{
 const row=fixture.nativeBinaries[platform];
 const bytes=gunzipSync(Buffer.from(row.gzipBase64,"base64"),{maxOutputLength:row.bytes});
 expect(bytes.length).toBe(row.bytes);
 expect(digest(bytes)).toBe(row.sha256);
 return bytes;
};

test("the linked native fixtures pass release validation for all platforms",async()=>{
 const scratch=await mkdtemp(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"fr-formats-"));
 try{
  for(const platform of ["darwin","linux","win32"] as const){
   const path=join(scratch,platform==="win32"?"repo.exe":`repo-${platform}`);
   await writeFile(path,fixtureBytes(platform),{mode:0o755});
   await expect(machOSignatureDefectV1(path)).resolves.toBeUndefined();
   expect(nativeRepoExecutableEvidenceV1(path,()=>{},platform)).toMatchObject({
    bytes:fixture.nativeBinaries[platform].bytes,digest:fixture.nativeBinaries[platform].sha256
   });
  }
 }finally{await rm(scratch,{recursive:true,force:true});}
});

test("one live capture must contain exactly the frontend and dispatcher roles",async()=>{
 const scratch=await mkdtemp(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"fr-pair-"));
 try{
  for(const platform of ["darwin","linux","win32"] as const){
   const suffix=platform==="win32"?".exe":"",name="repo"+suffix,dispatcherName="repo-dispatch"+suffix;
   const frontend=join(scratch,name+"-front"),dispatcher=join(scratch,dispatcherName+"-thin");
   const binary=fixtureBytes(platform),thin=Buffer.concat([binary,Buffer.from("separate")]);
   await writeFile(frontend,binary,{mode:0o755});
   await writeFile(dispatcher,thin,{mode:0o755});
   const files=new Map([[name,frontend],[dispatcherName,dispatcher]]);
   expect(observeFrozenRepoExecutablesV1(files,platform,()=>{})).toEqual([
    {name,sha256:digest(binary),bytes:binary.length},{name:dispatcherName,sha256:digest(thin),bytes:thin.length},
   ]);
   expect(()=>observeFrozenRepoExecutablesV1(new Map([[name,frontend]]),platform,()=>{})).toThrow("exact release executable pair");
   expect(()=>observeFrozenRepoExecutablesV1(new Map([...files,["extra",frontend]]),platform,()=>{})).toThrow("exact release executable pair");
   expect(()=>observeFrozenRepoExecutablesV1(new Map([[name,frontend],[dispatcherName,frontend]]),platform,()=>{})).toThrow("distinct");
  }
 }finally{await rm(scratch,{recursive:true,force:true});}
});

test("freezes one actual source cut and publishes only matching binary and receipt bytes",async()=>{
 const parent=process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir();
 const scratch=await mkdtemp(join(parent,"fr-")),workspace=join(scratch,"w"),state=join(scratch,"m");
 try{
  for(const [name,text] of Object.entries(fixture.files)){const path=join(workspace,name);await mkdir(dirname(path),{recursive:true});await writeFile(path,text);}
  const caller=createNativeBuildCallerCapabilitiesV1(workspace,["run","repo-mcp:build:release"],"semio",{SEMIO_BUILD_MODE:"release"});
  const envelope=createScriptProcessEnvelope({version:1,owner:"test:frozen-release",maximumElapsedMilliseconds:30000},caller,Date.now());
  await withScriptProcessEnvelope(envelope,async original=>{
   const control=createIssuedResourceControlV1(original,"test:freeze-release",25000);
   const entries=[...new Set(Object.keys(fixture.files).map(path=>path.split("/")[0]!))];
   const cut=await captureCheckoutSnapshotV1({workspace,state,entries,signal:control.signal});
   const manifest=join(cut.root,"Cargo.toml"),invocationInputs=Object.entries(fixture.files).map(([path,text])=>({path:join(cut.root,path),sha256:digest(text)}));
   const evidence={status:0,cancelled:false,manifest,cwd:cut.root,invocationInputs};
   const [lock,configuration,toolchain]=await repoReleaseInputsV1(cut,manifest,evidence);
   expect([lock,configuration,toolchain]).toEqual(fixture.refusals.map(name=>digest(fixture.files[name as keyof typeof fixture.files])));
   for(const name of fixture.refusals){
    const path=join(cut.root,name);
    await expect(repoReleaseInputsV1(cut,manifest,{...evidence,invocationInputs:invocationInputs.map(row=>row.path===path?{...row,sha256:digest(fixture.mutation)}:row)})).rejects.toThrow(name);
   }
   await expect(repoReleaseInputsV1(cut,manifest,{...evidence,cwd:workspace})).rejects.toThrow("frozen checkout");
   const canonical=repoReleasePlacementV1(workspace,original,control);
   const privateDestination=join(scratch,"private-release");
   const {name,binary}=repoReleasePlacementV1(workspace,original,control,privateDestination);
   expect(binary).toBe(join(privateDestination,canonical.name));
   expect(binary).not.toBe(canonical.binary);
   expect(()=>repoReleasePlacementV1(workspace,original,control,"relative-output")).toThrow("Bounded absolute release publication directory required");
   expect(()=>repoReleasePlacementV1(workspace,original,control,join(scratch,"x".repeat(256)))).toThrow("Bounded absolute release publication directory required");
   const source=join(scratch,"source-"+name),destination=dirname(binary);
   const rustc=process.env.SEMIO_RELEASE_PROOF_RUSTC;
   let bytes=fixtureBytes(process.platform as keyof typeof fixture.nativeBinaries);
   if(rustc){
    const child=Bun.spawn([rustc,"main.rs","-o",source],{cwd:cut.root,signal:control.signal,stderr:"pipe"});
    const [status,stderr]=await Promise.all([child.exited,new Response(child.stderr).text()]);
    expect(status,stderr).toBe(0);
    bytes=await readFile(source);
   }else await writeFile(source,bytes,{mode:0o755});
   const facts={version:1 as const,source:cut.digest,lock,configuration,toolchain,toolchainIdentity:digest("issued compiler identity fixture"),recipe:digest("issued recipe fixture"),plan:digest("issued plan fixture"),observation:digest("issued Cargo observation fixture"),binary:{name,sha256:digest(bytes),bytes:bytes.length}};
   const prior=process.env.SEMIO_RELEASE_PROOF_INSTALLED==="1"?priorRepoReleaseForSourceVerificationV1():undefined;
   if(process.env.SEMIO_RELEASE_PROOF_INSTALLED==="1")expect(prior?.executable).toBeTruthy();
   if(prior){
    const reader=await selectNativeSourceFileReaderV1(prior.executable,original,control,cut.root,control.signal);
    const inputs=await verifyFrozenRepoReleaseSourceV1(cut,source,destination,control,{invocation:original,prior});
    expect(inputs).toBe(reader?Object.keys(fixture.files).length:0);
    expect(await verifyFrozenRepoReleaseSourceV1(cut,prior.executable,destination,control,{invocation:original,prior})).toBe(0);
    expect(await verifyFrozenRepoReleaseSourceV1(cut,source,destination,control,{invocation:original,prior:{...prior,digest:"0".repeat(64)}})).toBe(0);
   }
   const stage={cut,facts,source,destination,owner:"test:frozen-release",leaseDirectory:join(scratch,"leases"),control,...prior?{verification:{invocation:original,prior}}:{}};
   const liveWriter=Bun.spawn([process.execPath,"-e","await Bun.write(process.argv[1],process.argv[2])",join(workspace,"Cargo.lock"),fixture.mutation],{stdout:"ignore",stderr:"inherit"});
   await Promise.all([stageFrozenRepoReleaseV1(stage),liveWriter.exited.then(status=>expect(status).toBe(0))]);
   expect(await readFile(join(workspace,"Cargo.lock"),"utf8")).toBe(fixture.mutation);
   expect(await readFile(join(cut.root,"Cargo.lock"),"utf8")).toBe(fixture.files["Cargo.lock"]);
   const releaseReceipt=join(destination,"release-source.json"),releaseBinary=join(destination,name),validReceipt=await readFile(releaseReceipt,"utf8");
   await expect(readFile(canonical.binary)).rejects.toMatchObject({code:"ENOENT"});
   const published=JSON.parse(validReceipt);
   expect(new Ajv({strict:true}).validate(schema,published)).toBe(true);
   const releaseBytes=await readFile(releaseBinary),publishedDigest=digest(releaseBytes);
   expect(published).toEqual({...facts,binary:{...facts.binary,sha256:publishedDigest,bytes:releaseBytes.length}});
   expect(await readFile(source)).toEqual(bytes);
   if(rustc){
    const launched=Bun.spawn([join(destination,name)],{signal:control.signal,stdout:"pipe",stderr:"inherit"});
    expect(await new Response(launched.stdout).text()).toBe(fixture.files["Cargo.lock"]);
    expect(await launched.exited).toBe(0);
   }
   const expectedRelease={binaryDigest:publishedDigest,receiptDigest:digest(validReceipt)};
   const install={source:releaseBinary,mode:"release",platform:process.platform,leaseDirectory:stage.leaseDirectory,control,check:()=>control.signal.throwIfAborted()};
   let probed=0,publishedCount=0;
   const probe=async(value:string)=>{expect(value).toBe(publishedDigest);probed++;};
   const publish=async(value:string)=>{expect(value).toBe(publishedDigest);publishedCount++;};
   await withNativeRepoInstallationArtifactV1({...install,expectedRelease},probe,publish);
   expect([probed,publishedCount]).toEqual([1,1]);
   for(const invalid of [
    {...published,binary:{...published.binary,name:"unexpected"}},
    {...published,binary:{...published.binary,bytes:published.binary.bytes+1}},
    {...published,binary:{...published.binary,sha256:digest("other binary")}},
    {...published,extra:true},
   ]){
    await writeFile(releaseReceipt,JSON.stringify(invalid)+"\n");
    await expect(withNativeRepoInstallationArtifactV1(install,probe,publish)).rejects.toThrow("Verified native release receipt");
   }
   for(const prefix of fixture.invalidReceiptPrefixesHex){
    await writeFile(releaseReceipt,Buffer.concat([Buffer.from(prefix,"hex"),Buffer.from(validReceipt)]));
    await expect(withNativeRepoInstallationArtifactV1(install,probe,publish)).rejects.toThrow("Verified native release receipt");
   }
   await rm(releaseReceipt);
   await expect(withNativeRepoInstallationArtifactV1(install,probe,publish)).rejects.toThrow("Verified native release receipt");
   expect([probed,publishedCount]).toEqual([1,1]);
   await withNativeRepoInstallationArtifactV1({...install,mode:"prototype"},probe,publish);
   expect([probed,publishedCount]).toEqual([2,2]);
   await writeFile(releaseReceipt,validReceipt);
   for(const pins of [{...expectedRelease,binaryDigest:digest("wrong candidate")},{...expectedRelease,receiptDigest:digest("wrong receipt")}]){
    await expect(withNativeRepoInstallationArtifactV1({...install,expectedRelease:pins},probe,publish)).rejects.toThrow("Verified native release receipt");
   }
   const nextReceipt=JSON.stringify({...published,observation:digest("different observation")})+"\n";
   await expect(withNativeRepoInstallationArtifactV1(install,async value=>{
    await probe(value);
    await writeFile(releaseReceipt,nextReceipt);
   },publish)).rejects.toThrow("Verified native release receipt");
   await writeFile(releaseReceipt,validReceipt);
   const modified=Buffer.from(releaseBytes);
   modified[modified.length-1]^=1;
   await expect(withNativeRepoInstallationArtifactV1({...install,expectedRelease},async value=>{
    await probe(value);
    await writeFile(releaseBinary,modified);
   },publish)).rejects.toThrow("Verified native release receipt");
   expect([probed,publishedCount]).toEqual([4,2]);
   await writeFile(releaseBinary,releaseBytes);
   const substitute=Buffer.from(bytes);
   substitute[substitute.length-1]^=1;
   await writeFile(source,substitute);
   await expect(stageFrozenRepoReleaseV1(stage)).rejects.toThrow("differ from verified compiler observation");
   await writeFile(source,bytes);
   const dispatcherName=process.platform==="win32"?"repo-dispatch.exe":"repo-dispatch",dispatcherSource=join(scratch,"thin");
   const dispatcherBytes=process.platform==="darwin"?await readFile("/usr/bin/false")
    :Buffer.concat([fixtureBytes(process.platform as keyof typeof fixture.nativeBinaries),Buffer.from("dispatcher")]);
   const dispatcher={name:dispatcherName,sha256:digest(dispatcherBytes),bytes:dispatcherBytes.length};
   const releaseWithDispatcher={...stage,facts:{...facts,dispatcher},dispatcherSource,destination:join(scratch,"dual")};
   const changedDispatcher=Buffer.from(dispatcherBytes);
   changedDispatcher[changedDispatcher.length-1]^=1;
   await writeFile(dispatcherSource,changedDispatcher,{mode:0o755});
   await expect(stageFrozenRepoReleaseV1(releaseWithDispatcher)).rejects.toThrow("differ from verified compiler observation");
   await writeFile(dispatcherSource,dispatcherBytes);
   await stageFrozenRepoReleaseV1(releaseWithDispatcher);
   const dualReceiptPath=join(releaseWithDispatcher.destination,schema.definitions.publication.const.filename);
   const dualReceipt=await readFile(dualReceiptPath,"utf8"),dualPublished=JSON.parse(dualReceipt);
   const installedDispatcher=join(releaseWithDispatcher.destination,dispatcherName),installedDispatcherBytes=await readFile(installedDispatcher);
   const dispatcherDigest=digest(installedDispatcherBytes),alteredDispatcher=Buffer.from(installedDispatcherBytes);
   alteredDispatcher[alteredDispatcher.length-1]^=1;
   expect(dualPublished.dispatcher).toEqual({...dispatcher,sha256:dispatcherDigest,bytes:installedDispatcherBytes.length});
   expect(await readFile(dispatcherSource)).toEqual(dispatcherBytes);
   const outer=greenReceiptOfBuildV1({
    manifest:{version:1,kind:"native-repo",name:"repo-release",sourceClosure:cut.digest,identity:facts.toolchainIdentity,artifacts:[
     {path:name,sha256:dualPublished.binary.sha256,bytes:dualPublished.binary.bytes},
     {path:schema.definitions.publication.const.filename,sha256:digest(dualReceipt),bytes:Buffer.byteLength(dualReceipt)},
     {path:dispatcher.name,sha256:dispatcherDigest,bytes:installedDispatcherBytes.length},
    ]},
    contracts:Object.fromEntries(GREEN_CONTRACTS_V1.map(row=>[row.path,digest(row.path)])),releaseReceipt:dualPublished,
    generation:digest("private-store activation"),triple:"darwin-arm64",publisher:"test-origin",nowMs:1,smoke:{help:true,toolDispatch:true},
   });
   expect(outer).toBeDefined();
   if(!outer)throw Error("Green receipt fixture did not validate");
   const {privateKey,publicKey}=generateKeyPairSync("ed25519");
   const signature={origin:"test-origin",value:sign(null,Buffer.from(greenReceiptTextV1(outer)),privateKey).toString("base64")};
   const verifySignature=async(origin:string,text:string,value:string)=>origin===signature.origin&&verify(null,Buffer.from(text),publicKey,Buffer.from(value,"base64"));
   const signedOuter={...outer,signature};
   expect(greenReceiptVerifiedV1(signedOuter,await greenVerifiedV1(verifySignature,[signedOuter]))).toBe(true);
   const dual={...install,source:join(releaseWithDispatcher.destination,name),expectedRelease:{binaryDigest:outer.binary.sha256,receiptDigest:outer.release.sha256}};
   const dualProbe=async(value:string)=>{expect(value).toBe(outer.binary.sha256);probed++;};
   const dualPublish=async(value:string)=>{expect(value).toBe(outer.binary.sha256);publishedCount++;};
   await withNativeRepoInstallationArtifactV1(dual,dualProbe,dualPublish);
   const accepted=[probed,publishedCount];
   await writeFile(installedDispatcher,alteredDispatcher);
   await expect(withNativeRepoInstallationArtifactV1(dual,dualProbe,dualPublish)).rejects.toThrow("Verified native release receipt");
   expect([probed,publishedCount]).toEqual(accepted);
   await writeFile(installedDispatcher,installedDispatcherBytes);
   await expect(withNativeRepoInstallationArtifactV1(dual,async value=>{await dualProbe(value);await rm(installedDispatcher);},dualPublish)).rejects.toThrow("Verified native release receipt");
   expect(publishedCount).toBe(accepted[1]!);
   await writeFile(installedDispatcher,alteredDispatcher,{mode:0o755});
   const rewritten=JSON.stringify({...dualPublished,dispatcher:{...dualPublished.dispatcher,sha256:digest(alteredDispatcher)}})+"\n";
   await writeFile(dualReceiptPath,rewritten);
   const substituted={...outer,release:{...outer.release,sha256:digest(rewritten),bytes:Buffer.byteLength(rewritten)},signature};
   const verified=await greenVerifiedV1(verifySignature,[signedOuter,substituted]);
   expect(greenReceiptVerifiedV1(signedOuter,verified)).toBe(true);
   expect(greenReceiptVerifiedV1(substituted,verified)).toBe(false);
   await expect(withNativeRepoInstallationArtifactV1(dual,dualProbe,dualPublish)).rejects.toThrow("Verified native release receipt");
   const sealedLock=join(cut.root,"Cargo.lock");
   if(process.platform!=="win32"){
    await chmod(sealedLock,0o555);
    await expect(stageFrozenRepoReleaseV1(stage)).rejects.toThrow("Frozen release source changed");
    expect(digest(await readFile(releaseBinary))).toBe(publishedDigest);
    expect(await readFile(releaseReceipt,"utf8")).toBe(validReceipt);
   }
   await chmod(sealedLock,0o644);
   await writeFile(sealedLock,fixture.mutation);
   await expect(stageFrozenRepoReleaseV1(stage)).rejects.toThrow("Frozen release source changed");
   expect(JSON.parse(await readFile(join(destination,"release-source.json"),"utf8"))).toEqual(published);
   expect(digest(await readFile(join(destination,name)))).toBe(publishedDigest);
  });
 }finally{await rm(scratch,{recursive:true,force:true});}
},30000);

test("the public build always enters the source-aware artifact owner",async()=>{
 const raw=await readFile(new URL("../../../📋️project.json",import.meta.url),"utf8");
 const project=JSON.parse(raw);
 const target=project.targets.build;
 const actual=buildCacheDecisionV1({id:project.name+":build",definition:{...target,execution:{kind:"script"}}},false);
 const database=new Database(":memory:");
 try{
  const row=database.query("SELECT json_extract(?1,'$.targets.build.cache') replay,json_extract(?1,'$.targets.build.metadata.semio.cache.class') owner").get(raw) as {replay:number;owner:string|null};
  expect({cache:Boolean(row.replay),reason:row.owner}).toEqual(fixture.taskCache);
  expect(actual as unknown).toEqual(fixture.taskCache);
 }finally{database.close();}
});

test("the public door delegates only the default release digest to the compiler source owner",async()=>{
 const workspace=process.cwd();
 for(const row of fixture.doorSnapshots){
  const typed=["repo",...row.arguments],environment:NodeJS.ProcessEnv={...row.environment};
  let captures=0;
  const capture=async (request:Parameters<typeof snapshotRunV1>[0])=>{
   captures++;
   expect(request.root).toBe(workspace);
   expect(request.arguments).toEqual(typed);
   return {kind:"inline" as const};
  };
  const unexpected=()=>{throw Error("Non-full front-door route");};
  expect(await runBuildDoorV1(workspace,typed,environment,{
   write:unexpected,error:unexpected,exit:unexpected,load:unexpected,
   snapshot:operation=>snapshotDoorV1(workspace,typed,operation,environment,undefined,{capture}),
  })).toBe("full");
  expect(captures,row.arguments.join(" ")+" "+JSON.stringify(row.environment)).toBe(row.captures);
  expect(environment.SEMIO_SOURCE_SNAPSHOT).toBeUndefined();
  expect(environment.SEMIO_INPUT_MANIFEST).toBeUndefined();
 }
});

test("the held release dispatcher refuses an owner edit after the front door delegates",async()=>{
 const workspace=await mkdtemp(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"fd-"));
 try{
  const args=["run","repo-mcp:build:release"],typed=["repo",...args];
  const target=join(workspace,recoverySchema.$defs.Protocol.const.owner,"📋️project.json");
  const originalOwner=await readFile(new URL("../../../📋️project.json",import.meta.url),"utf8");
  await mkdir(dirname(target),{recursive:true});
  await writeFile(target,originalOwner);
  const capture=()=>{throw Error("Generic snapshot reached during the owner handoff");};
  expect(await snapshotDoorV1(workspace,typed,args,{},undefined,{capture})).toBeUndefined();
  const caller=createNativeBuildCallerCapabilitiesV1(workspace,args,"semio",{SEMIO_BUILD_MODE:"release"});
  const policy={version:1 as const,owner:"test:release-door-edit",maximumElapsedMilliseconds:10000};
  await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,caller,Date.now()),async original=>{
   const control=createIssuedResourceControlV1(original,"test:release-door-edit",5000),ports={build:async()=>{throw Error("Changed owner reached compiler");}};
   const changed=JSON.parse(originalOwner);
   changed.targets.build.options.command="repo ./📜️script.ts install";
   await writeFile(target,JSON.stringify(changed));
   await expect(runNativeRepoRecoveryV1(workspace,args,original,control,ports)).rejects.toThrow("Exact authored native recovery owner");
   await expect(snapshotDoorV1(workspace,typed,args,{},undefined,{capture})).rejects.toThrow("Exact authored native recovery owner");
  });
 }finally{await rm(workspace,{recursive:true,force:true});}
});

test("the configured public release reaches only the held original's Cargo publication",async()=>{
 const workspace=process.cwd(),args=["run","repo-mcp:build:release"],environment={SEMIO_BUILD_TOOL:"semio",SEMIO_SOURCE_SNAPSHOT_MODE:"on"};
 expect(snapshotDueV1(args,environment)).toBe("digest");
 const validate=new Ajv({strict:true}).addSchema(recoverySchema).compile({$ref:recoverySchema.$id+"#/$defs/FrontendRouteCase"});
 for(const row of fixture.routes){
  expect(validate(row),JSON.stringify(validate.errors)).toBe(true);
  const parsed=readNativeRepoRecoveryPlanV1(workspace,row.arguments);
  if(row.mode===null)expect(parsed,row.arguments.join(" ")).toBeUndefined();
  else{
   expect(parsed,row.arguments.join(" ")).toMatchObject({kind:"frontend",mode:row.mode});
   expect(await invocationPlanRequestV1(workspace,row.arguments,environment)).toBeUndefined();
  }
 }
 const plan=readNativeRepoRecoveryPlanV1(workspace,args);
 expect(plan).toMatchObject({kind:"frontend",target:"build",mode:"release"});
 const ports=await nativeRepoRecoveryPortsV1(plan!);
 expect(ports.build).toBe((await import("../../../🟦️.ts")).runBuildScript);
 const capabilities=await createBuildBootstrapCapabilitiesV1(workspace,["repo",...args],environment);
 const policy={version:1 as const,owner:"test:release-route",maximumElapsedMilliseconds:15000};
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"test:release-route",10000);
  let published=0;
  expect(await runNativeRepoRecoveryV1(workspace,args,original,control,{build:async context=>{
   expect(context.invocation).toBe(original);
   expect(context.control).toBe(control);
   const placement=repoReleasePlacementV1(context.repoRoot,context.invocation,context.control);
   for(const environment of fixture.installEnvironments){
    const previous={REPO_MCP_BIN:process.env.REPO_MCP_BIN,SEMIO_BUILD_MODE:process.env.SEMIO_BUILD_MODE};
    try{
     Object.assign(process.env,environment);
     expect(nativeRepoPublicationV1(workspace,original,control)).toEqual({mode:"release",binary:placement.binary});
    }finally{
     for(const [key,value] of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;
    }
   }
   expect(placement.tail).toEndWith("/⌨️cli/📦️packages/🦀️rust/Cargo.toml");
   const raw=await readFile(new URL("../../../📋️project.json",import.meta.url),"utf8"),database=new Database(":memory:");
   try{
    const projected=(path:string)=>relative(workspace,path).split(sep).join("/");
    const dispatcher=join(dirname(placement.binary),process.platform==="win32"?"repo-dispatch.exe":"repo-dispatch");
    const row=database.query("SELECT count(*) n FROM json_each(json_extract(?1,'$.targets.build.outputs')) WHERE replace(replace(value,'{workspaceRoot}/',''),'{options.env.SEMIO_BUILD_MODE}','release') IN (?2,?3,?4)").get(raw,projected(placement.binary),projected(join(dirname(placement.binary),"release-source.json")),projected(dispatcher)) as {n:number};
    expect(row.n).toBe(3);
   }finally{database.close();}
   expect(()=>repoReleasePlacementV1(plan!.owner,context.invocation,context.control)).toThrow("held original checkout");
   published++;
  }})).toBe(true);
  expect(published).toBe(1);
 });
 const frozen=join(workspace,"release-test-frozen"),frozenCaller={...createNativeBuildCallerCapabilitiesV1(frozen,args,"semio",{SEMIO_BUILD_MODE:"release"}),originalRoot:workspace};
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,frozenCaller,Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"test:release-frozen",10000);
  const {installNativeRepoV1}=await import("../../../📥️installation/🟦️.ts");
  await expect(installNativeRepoV1({root:plan!.owner,repoRoot:frozen,invocation:original,control})).rejects.toThrow("held original checkout");
  await expect(ports.build!({root:join(frozen,relative(workspace,plan!.owner)),repoRoot:frozen,invocation:original,control})).rejects.toThrow("held original checkout");
  await expect(runNativeRepoRecoveryV1(workspace,["run","repo-mcp:build:prototype"],original,control,ports)).rejects.toThrow("Original native recovery build mode required");
 });
});

test("the release settles exactly its compiler lock and refuses an unproven owner",async()=>{
 const stage=await mkdtemp(join(tmpdir(),"release-scope-")),row=fixture.lockScope,signal=new AbortController().signal;
 try{
  for(const [name,text] of Object.entries(row.files)){
   const path=join(stage,name);await mkdir(dirname(path),{recursive:true});await writeFile(path,text);
  }
  const located=spawnSync("cargo",["locate-project","--workspace","--message-format","plain","--manifest-path",row.manifest],{cwd:stage,encoding:"utf8"});
  expect(located.status).toBe(0);
  expect(relative(stage,located.stdout.trim()).split(sep).join("/")).toBe(row.owner);
  const seen:string[]=[];
  await settleSnapshotCargoLocksV1({stage,files:Object.keys(row.files),signal,language:"en",scope:releaseSnapshotLockScopeV1(row.manifest),
   ensure:async({manifest:path})=>{seen.push(relative(stage,path).split(sep).join("/"));return "current";}});
  expect(seen.sort()).toEqual([row.owner]);
  await expect(settleSnapshotCargoLocksV1({stage,files:Object.keys(row.files),signal,language:"en",scope:releaseSnapshotLockScopeV1("absent/Cargo.toml"),ensure:async()=>{throw Error("must not run");}})).rejects.toThrow("Cargo lock scope could not be proven: missing-manifest");
 }finally{await rm(stage,{recursive:true,force:true});}
});

test("release compiler selects both declared binary targets in one capture",async()=>{
 const source=await readFile(new URL("../🟦️.ts",import.meta.url),"utf8");expect(source).toContain('arguments:["--bins"]');expect(source).toContain("withRepositoryCargoArtifactPlanV1(sourceManifest,cargoArguments");expect(source).toContain('deliverables:[name,dispatcherName]');
});
