import{detachTestMountV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import{expect,test}from"bun:test";
import{constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{dirname,isAbsolute,join}from"node:path";
import{spawnSync}from"node:child_process";
import{privateRepositoryWorkspaceV1,testCheckoutRootV1}from"../../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{repositoryCachePartitionNativeImageV1,repositoryLeaseDirectoryV1,requoteReleasedRepositoryProductsChargeV1}from"../../../🟦️.ts";
import{openRepositoryCachePartitionV1}from"../../../♻️reset/🟦️.ts";
import{repositoryCacheBudgetV1}from"../../../../🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{acquireNativeStorageOwnerV1,observeNativeStorageStateV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import{openNativePlatformStorageV1,withNativePlatformExistingImageReadV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import{withNativeImageMetadataV1,syncNativeImageMetadataV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import{captureNativePersistentStateExistingBackingContentV1,withNativePersistentStateTaskV1,withNativePersistentStateV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🟦️.ts";
import{persistentStateLayoutV1,persistentStatePolicyV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/📋️layout/🟦️.ts";
import{withNativePersistentStateTransferActivationV1,withNativePersistentStateTransferStageV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/🟦️.ts";
import{observeNativePersistentStateTransferReadyBackingV1,writeNativePersistentStateTransferBackingV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📤️stage/🟦️.ts";
import{withNativePersistentStateImportedBackingV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📤️publication/🍎️native/🟦️.ts";
import{withNativePersistentStateTransferredDataV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/📂️data/🤝️transfer/🟦️.ts";
import{bindNativePersistentStateTransferredBackingV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📤️publication/📜️binding/🟦️.ts";
import{settleNativePersistentStateTransferV1,withNativePersistentStateTransferCompletionV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📤️publication/🧾️settlement/🟦️.ts";
import{releaseNativePersistentStateSourceV1,withNativePersistentStateReleaseProofV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📥️source/🟦️.ts";

const repository=await privateRepositoryWorkspaceV1();
test.skipIf(process.platform!=="darwin")("actual released State authorizes a Products re-quote in a private repository",()=>repository.invoke(async invocation=>{
 await repository.requireIsolated();const workspace=repository.root,control=createIssuedResourceControlV1(invocation,"test:products-state-requote",240000),budget=repositoryCacheBudgetV1(workspace),products=budget.partitions.products,leaseDirectory=repositoryLeaseDirectoryV1(workspace),open=(id:"products")=>openRepositoryCachePartitionV1(workspace,id,control),statePolicy=persistentStatePolicyV1();
 let original=await open("products"),parent=repositoryCachePartitionNativeImageV1(original),sourceRoot=parent.root,sourceLayout=persistentStateLayoutV1(sourceRoot);const policy={version:1 as const,root:sourceRoot,leaseDirectory,capacityBytes:products.capacityBytes,maximumWorkspaceBytes:products.filesystemBytes,maximumArtifactBytes:products.maximumArtifactBytes},oldBytes=policy.maximumArtifactBytes-statePolicy.chargeBytes;
 expect(oldBytes).toBeGreaterThan(0);
 const charge=await acquireNativeStorageOwnerV1({policy,control,port:parent.port,owner:"repository:products-store",kind:"artifact-publication",bytes:oldBytes});
 const allocation=charge.allocation.id;expect(charge.allocation.phase).toBe("committed");
 await withNativeImageMetadataV1(parent,control,async(metadata,actual)=>{writeFileSync(join(sourceRoot,"products.json"),JSON.stringify({version:1,allocation,owner:"repository:products-store",bytes:oldBytes})+"\n",{flag:"wx"});await syncNativeImageMetadataV1(metadata,sourceRoot,actual);});
 await withNativePersistentStateV1({parent,parentPolicy:policy,invocation,control},(scope,actual)=>withNativePersistentStateTaskV1(scope,invocation,actual,async data=>{writeFileSync(join(data.directory,"proof"),"private state survives");}));
 await original.close();
 const backing=join(sourceLayout.directory,"fixed.dmg");if(lstatSync(sourceLayout.root).dev!==lstatSync(backing).dev){const result=detachTestMountV1(sourceLayout.root);expect(result.status,result.stderr).toBe(0);}
 const scratch=await repository.scratch("destination-"),destinationDirectory=join(scratch,"d"),filesystemBytes=1536*1024*1024,maximumPhysicalBytes=filesystemBytes+1024*1024,target=await openNativePlatformStorageV1({directory:destinationDirectory,leaseDirectory,filesystemBytes,maximumPhysicalBytes,control}),targetPolicy={version:1 as const,root:target.root,leaseDirectory,capacityBytes:maximumPhysicalBytes,maximumWorkspaceBytes:filesystemBytes,maximumArtifactBytes:filesystemBytes},targetLayout=persistentStateLayoutV1(target.root);
 try{
  const options={directory:products.directory,leaseDirectory,filesystemBytes:products.filesystemBytes,maximumPhysicalBytes:products.capacityBytes,control};
  await withNativePlatformExistingImageReadV1(options,async read=>{
   const source=await captureNativePersistentStateExistingBackingContentV1({read,parentPolicy:policy,invocation,control}),request={parent:target,parentPolicy:targetPolicy,invocation,control,source};
   await withNativePersistentStateTransferStageV1(request,(stage,actual)=>writeNativePersistentStateTransferBackingV1({stage,parent:target,source:{read,parentPolicy:policy},invocation,control:actual}));
   const ready=await withNativePersistentStateTransferStageV1(request,(stage,actual)=>observeNativePersistentStateTransferReadyBackingV1({stage,parent:target,invocation,control:actual})),{sha256,byteLength,dev,ino,mtimeNs}=ready;
   await withNativePersistentStateTransferActivationV1({...request,incoming:{version:1,sha256,byteLength,dev,ino,mtimeNs}},(activation,actual)=>withNativePersistentStateImportedBackingV1({activation,parent:target,invocation,control:actual,leaseDirectory},(proof,child,childControl)=>withNativePersistentStateTransferredDataV1({activation,proof,parent:target,child,invocation,control:childControl},(data,dataControl)=>bindNativePersistentStateTransferredBackingV1({activation,proof,data,parent:target,child,invocation,control:dataControl}))));
   expect(await settleNativePersistentStateTransferV1({parent:target,parentPolicy:targetPolicy,invocation,control})).toBe(true);
  });
  await withNativePersistentStateTransferCompletionV1({parent:target,parentPolicy:targetPolicy,invocation,control},async(completion,actual)=>{
   original=await open("products");parent=repositoryCachePartitionNativeImageV1(original);let held=true;
   try{const request={parent,parentPolicy:policy,completion,invocation,control:actual};await releaseNativePersistentStateSourceV1(request);await withNativePersistentStateReleaseProofV1(request,async(proof,released)=>{
    expect(existsSync(sourceLayout.directory)).toBe(false);await original.close();held=false;
    const next=await open("products");try{expect(await requoteReleasedRepositoryProductsChargeV1(workspace,next,invocation,released,proof)).toBe(true);}finally{await next.close();}
   });}finally{if(held)await original.close();}
  });
  const check=await open("products");try{const image=repositoryCachePartitionNativeImageV1(check),receipt=JSON.parse(readFileSync(join(sourceRoot,"products.json"),"utf8")),journal=await observeNativeStorageStateV1({policy,control,port:image.port});expect(receipt).toEqual({version:1,allocation,owner:"repository:products-store",bytes:policy.maximumArtifactBytes});expect(journal.allocations.find(row=>row.id===allocation)?.bytes).toBe(policy.maximumArtifactBytes);expect(journal.allocations.some(row=>row.kind==="persistent-state")).toBe(false);if(process.env.SEMIO_NATIVE_REPLAY_EXE){
   const executable=process.env.SEMIO_NATIVE_REPLAY_EXE;if(!isAbsolute(executable)||!products.directory.startsWith(workspace+"/")||!leaseDirectory.startsWith(workspace+"/"))throw Error("Private Products and absolute installed executable required");
   expect(readFileSync(join(sourceRoot,"storage-events.jsonl"),"utf8")).toContain('"persistent-state-released"');
   const checkout=testCheckoutRootV1(),protocol=JSON.parse(readFileSync(join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks/🔣️.json"),"utf8")).definitions.Protocol.const;
   const schemaRoot=process.env.SEMIO_NATIVE_REPLAY_SCHEMA_ROOT;if(schemaRoot&&!isAbsolute(schemaRoot))throw Error("Absolute native declaration source required");const executableBytes=schemaRoot?readFileSync(executable):undefined;
   for(const name of [...Object.values(protocol.declarations),protocol.buildEntry.script] as string[]){const source=join(schemaRoot&&name===protocol.declarations.image?schemaRoot:checkout,name),to=join(workspace,name);if(schemaRoot&&name===protocol.declarations.image&&!executableBytes!.includes(readFileSync(source)))throw Error("Installed native schema source mismatch");if(to.length>256)throw Error("Private replay declaration path exceeds limit");mkdirSync(dirname(to),{recursive:true});if(!realpathSync(dirname(to)).startsWith(workspace+"/"))throw Error("Private declaration parent required");try{copyFileSync(source,to,constants.COPYFILE_EXCL);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;const actual=lstatSync(to);if(!actual.isFile()||actual.isSymbolicLink()||actual.nlink!==1||!readFileSync(to).equals(readFileSync(source)))throw Error("Foreign private replay declaration retained");}}
   const env:NodeJS.ProcessEnv={...process.env,SEMIO_REPO_PROFILE:"json",SEMIO_MACHINE_STATE_DIRECTORY:join(workspace,".cache"),SEMIO_WORKSPACE_ROOT:workspace};delete env.SEMIO_SCRIPT_PROCESS_INVOCATION;delete env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;delete env.SEMIO_RUNTIME;delete env.SEMIO_RUN_DIRECTORY;delete env.SEMIO_RUN_ID;delete env.SEMIO_TICKET_FOLDER;delete env.SEMIO_HOST_CAPACITY_DIRECTORY;
   const observed=spawnSync(executable,["cache","status","--tasks","--tool=semio","--json","--language=en"],{cwd:workspace,env,encoding:"utf8",timeout:60000});expect(observed.status,observed.stderr).toBe(0);expect(observed.stderr).toContain("cache.tasks.native-served");const result=JSON.parse(observed.stdout);expect(result.available).toBe(true);expect(result.directory).toBe(join(sourceRoot,"semio/actions"));
  }}finally{await check.close();}
  await withNativePersistentStateV1({parent:target,parentPolicy:targetPolicy,invocation,control},(scope,actual)=>withNativePersistentStateTaskV1(scope,invocation,actual,async data=>{expect(readFileSync(join(data.directory,"proof"),"utf8")).toBe("private state survives");}));
 }finally{await target.close();for(const [mount,file]of[[targetLayout.root,join(targetLayout.directory,"fixed.dmg")],[target.root,target.image]])if(existsSync(mount)&&existsSync(file)&&lstatSync(mount).dev!==lstatSync(file).dev){const result=detachTestMountV1(mount);expect(result.status,result.stderr).toBe(0);}rmSync(scratch,{recursive:true,force:true});}
},{owner:"test:products-state-requote",maximumElapsedMilliseconds:270000}),270000);

test.skipIf(process.platform!=="darwin")("dedicated State partition opens through its owned Native path",()=>repository.invoke(async invocation=>{await repository.requireIsolated();const control=createIssuedResourceControlV1(invocation,"test:state-partition-opening",100000),partition=await openRepositoryCachePartitionV1(repository.root,"state",control);try{const image=repositoryCachePartitionNativeImageV1(partition);expect(image.root).toBe(join(repositoryCacheBudgetV1(repository.root).partitions.state.directory,"m"));await image.recheck();}finally{await partition.close();}},{owner:"test:state-partition-opening",maximumElapsedMilliseconds:120000}),120000);
