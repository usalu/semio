import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdirSync,mkdtempSync,writeFileSync,statfsSync,existsSync,rmSync}from"node:fs";
import{join,resolve}from"node:path";
import{withBuildTestInvocationV1}from"@semio-tech/process/testing/invocation";
import{createRequestedIssuedResourceControlV1}from"@semio-tech/process/routing";
import{scriptCompilerAdmissionControlV1}from"@semio-tech/process/compiler-capacity";
import{withNativePlatformImageStorageV1}from"@semio-tech/process/artifacts/native-build/storage/platform";
import{acquireNativeStorageV1,nativeStorageRetirementPortV1,recoverNativeStorageReservationV1}from"@semio-tech/process/artifacts/native-build/storage";
import{repositoryLeaseDirectoryV1}from"../../../../📦️budget/📥️opening/🟦️.ts";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import{settledAdmissionWaitV1,readSettledAdmissionWaitV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🔁️settled-wait/🟦️.ts";
import{AdmissionTempfailErrorV1,retryArtifactCompilerTempfailV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import*as api from"../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
import size from"../♻️recovery.json"with{type:"json"};
declareLibraryBuildTestEnvelopeV1({suite:"storage-compiler-processes"});
test.skipIf(process.platform!=="darwin")("a settled wait preserves the authentic writer through a low-headroom retry",()=>withBuildTestInvocationV1(async original=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifact)throw Error("Original diagnostic fixture directory required");
 const control=scriptCompilerAdmissionControlV1(original,"rust:settled-retry",120000),parent=mkdtempSync(join(resolve(artifact),"sr-")),directory=join(parent,"i"),leaseDirectory=repositoryLeaseDirectoryV1(artifact),maximumPhysicalBytes=size.imageBytes+1048576;
 try{await withNativePlatformImageStorageV1({directory,leaseDirectory,filesystemBytes:size.imageBytes,maximumPhysicalBytes,control},async(image,bodyControl)=>{
  const policy={version:1 as const,root:image.root,leaseDirectory,capacityBytes:image.maximumPhysicalBytes,maximumWorkspaceBytes:size.workspaceBytes,maximumArtifactBytes:1048576};
  const held=await acquireNativeStorageV1({policy,control:bodyControl,port:image.port,owner:"repo:settled-retry-law",kind:"compiler-workspace",bytes:size.workspaceBytes});
  const db=new Database(":memory:");db.exec("create table events(sequence integer primary key,event text)");const record=(event:string)=>db.query("insert into events(event) values(?)").run(event);let count=0;
  try{await api.withCompilerWorkspaceLifetimeV1(held,bodyControl,owner=>api.withCompilerWorkspaceSharedWriteV1(held,leaseDirectory,owner,async writer=>{record("writer+");try{
   let escaped=0;const action=async()=>{escaped++;};
   await expect(Promise.resolve().then(()=>api.withCompilerWorkspaceWriterOperationV1(held,control,writer,action))).rejects.toThrow();
   const cancelled=new AbortController(),expired=createRequestedIssuedResourceControlV1(writer,0,cancelled.signal);cancelled.abort(Error("cancelled"));
   await expect(Promise.resolve().then(()=>api.withCompilerWorkspaceWriterOperationV1(held,bodyControl,expired,action))).rejects.toThrow();expect(escaped).toBe(0);
   const ordinary=Error("compiler failure");expect(()=>settledAdmissionWaitV1(ordinary)).toThrow(ordinary);expect(readSettledAdmissionWaitV1({})).toBeUndefined();
   const abort=new AbortController(),reason=Error("stopped");abort.abort(reason);let retries=0;
   await expect(retryArtifactCompilerTempfailV1(async()=>{retries++;throw new AdmissionTempfailErrorV1("temporary admission");},{signal:abort.signal,check:()=>abort.signal.throwIfAborted(),wait:async()=>{},report:()=>{}})).rejects.toBe(reason);expect(retries).toBe(1);
   return await retryArtifactCompilerTempfailV1(async()=>{const result=await api.withCompilerWorkspaceWriterOperationV1(held,bodyControl,writer,async()=>{count++;record("compute+"+count);try{if(count===1){const fs=statfsSync(image.root),free=fs.bavail*fs.bsize;mkdirSync(join(image.root,"lane"));writeFileSync(join(image.root,"lane","partial"),Buffer.alloc(size.unitBytes));const after=statfsSync(image.root);expect(after.bavail*after.bsize).toBeLessThan(free);expect(after.bavail*after.bsize).toBeLessThan(size.workspaceBytes);return settledAdmissionWaitV1(new AdmissionTempfailErrorV1("temporary admission"));}return "ok";}finally{record("compute-"+count);}});const failure=readSettledAdmissionWaitV1(result);if(failure)throw failure;return result;},{check:()=>writer.signal.throwIfAborted(),signal:writer.signal,wait:async()=>{record("pause");},report:()=>{}});}finally{record("writer-");}}));expect((db.query("select event from events order by sequence").all()as {event:string}[]).map(row=>row.event)).toEqual(fixture.expected);expect(count).toBe(2);
  }finally{db.close();await(await recoverNativeStorageReservationV1({policy,control:bodyControl,port:nativeStorageRetirementPortV1(image.port,async()=>{}),id:held.allocation.id})).retire();}
 });}finally{if(!existsSync(directory))rmSync(parent,{recursive:true,force:true});}
}),180000);
