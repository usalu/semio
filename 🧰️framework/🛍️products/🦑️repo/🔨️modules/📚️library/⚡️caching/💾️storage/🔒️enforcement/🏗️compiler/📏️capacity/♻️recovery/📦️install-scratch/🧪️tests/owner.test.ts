import {expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {openNativePlatformStorageV1,retireNativePlatformStorageV1} from "@semio-tech/process/artifacts/native-build/storage/platform";
import {acquireNativeStorageV1,nativeStorageRetirementPortV1,recoverNativeStorageReservationV1} from "@semio-tech/process/artifacts/native-build/storage";
import {repositoryLeaseDirectoryV1} from "../../../../../📦️budget/📥️opening/🟦️.ts";
import {repositoryCompilerLayoutV1} from "../../../../📍️layout/🟦️.ts";
import {withCompilerWriterCustodyV1} from "../../../🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import {previewInstallScratchV1,retireInstallScratchV1} from "../🟦️.ts";

declareLibraryBuildTestEnvelopeV1({suite:"storage-compiler-processes"});
const repository=await privateRepositoryWorkspaceV1();await repository.prepare("diagnostics");

test.skipIf(process.platform!=="darwin")("actual writer and Cargo locks preserve installed tools and refuse stale scratch plans",async()=>repository.invoke(async original=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Original diagnostic fixture directory required");
 const control=scriptCompilerAdmissionControlV1(original,"scratch:owner",120000),workspace=repository.root,leaseDirectory=repositoryLeaseDirectoryV1(workspace),parent=mkdtempSync(join(resolve(base),"scratch-owner-")),directory=join(parent,"i"),imageBytes=33554432,maximumPhysicalBytes=imageBytes+1048576;
 let image:Awaited<ReturnType<typeof openNativePlatformStorageV1>>|undefined,storage:Awaited<ReturnType<typeof acquireNativeStorageV1>>|undefined,policy:Parameters<typeof recoverNativeStorageReservationV1>[0]["policy"]|undefined;
 try{
  image=await openNativePlatformStorageV1({directory,leaseDirectory,filesystemBytes:imageBytes,maximumPhysicalBytes,control});
  policy={version:1,root:image.root,leaseDirectory,capacityBytes:image.maximumPhysicalBytes,maximumWorkspaceBytes:25165824,maximumArtifactBytes:1048576};
  storage=await acquireNativeStorageV1({policy,control,port:image.port,owner:"repo:scratch-owner-law",kind:"compiler-workspace",bytes:25165824});
  const layout=repositoryCompilerLayoutV1(image.root,"prototype"),target=join(layout.targetDirectory,"release"),binary=join(layout.homeDirectory,"bin","trunk"),receipt=join(layout.homeDirectory,".crates2.json");
  mkdirSync(join(target,"deps"),{recursive:true});mkdirSync(join(target,"build"),{recursive:true});mkdirSync(join(layout.homeDirectory,"bin"),{recursive:true});mkdirSync(layout.buildDirectory,{recursive:true});
  for(const name of [".cargo-lock",".cargo-build-lock",".cargo-artifact-lock"])writeFileSync(join(target,name),"");
  writeFileSync(join(target,"trunk.d"),"fixture");writeFileSync(join(target,"wasm-bindgen.d"),"fixture");writeFileSync(join(target,"libwasm_bindgen_cli.d"),"fixture");writeFileSync(join(target,"libwasm_bindgen_cli.rlib"),"library");writeFileSync(join(target,"deps","old.rlib"),"cache");writeFileSync(join(target,"build","old"),"build");
  writeFileSync(binary,"#!/bin/sh\nprintf 'trunk 0.21.14\\n'\n");chmodSync(binary,0o755);const wasm=join(layout.homeDirectory,"bin","wasm-bindgen");writeFileSync(wasm,"#!/bin/sh\nprintf 'wasm-bindgen 0.2.129\\n'\n");chmodSync(wasm,0o755);writeFileSync(receipt,JSON.stringify({installs:{"trunk 0.21.14 (registry+test)":{bins:["trunk"]},"wasm-bindgen-cli 0.2.129 (registry+test)":{bins:["wasm-bindgen"]}}}));
  const held=storage,originalImage=image,input={storage:held,mode:"prototype" as const,workspace,invocation:original,control};
  await withCompilerWriterCustodyV1(originalImage,leaseDirectory,control,{version:1,wait:true,mode:"shared"},async()=>{
   const plan=await previewInstallScratchV1(input);expect(plan).toBeDefined();
   await expect(retireInstallScratchV1(input,plan!.stamp)).rejects.toThrow();expect(existsSync(join(target,"deps","old.rlib"))).toBe(true);
  });
  await withCompilerWriterCustodyV1(originalImage,leaseDirectory,control,{version:1,wait:true},async()=>{
   await expect(previewInstallScratchV1({...input,workspace:parent})).rejects.toThrow();expect(existsSync(join(target,"deps","old.rlib"))).toBe(true);
   const plan=await previewInstallScratchV1(input);expect(plan?.names).toEqual(["build","deps"]);expect(plan?.bytes).toBe(10);
   await expect(retireInstallScratchV1(input,"0".repeat(64))).rejects.toThrow();expect(existsSync(join(target,"deps","old.rlib"))).toBe(true);
   const retired=await retireInstallScratchV1(input,plan!.stamp);expect(retired?.bytes).toBe(10);
   expect(existsSync(join(target,"deps"))).toBe(false);expect(existsSync(join(target,"build"))).toBe(false);
   for(const path of [binary,wasm,receipt,join(target,"trunk.d"),join(target,"wasm-bindgen.d"),join(target,"libwasm_bindgen_cli.d"),join(target,"libwasm_bindgen_cli.rlib"),join(target,".cargo-lock"),join(target,".cargo-build-lock"),join(target,".cargo-artifact-lock")])expect(existsSync(path)).toBe(true);
  });
 }finally{
  if(storage&&policy&&image)await(await recoverNativeStorageReservationV1({policy,control,port:nativeStorageRetirementPortV1(image.port,async()=>{}),id:storage.allocation.id})).retire();
  await image?.close();if(image)await retireNativePlatformStorageV1({directory,leaseDirectory,control,filesystemBytes:imageBytes,maximumPhysicalBytes});rmSync(parent,{recursive:true,force:true});
 }
}),120000);
