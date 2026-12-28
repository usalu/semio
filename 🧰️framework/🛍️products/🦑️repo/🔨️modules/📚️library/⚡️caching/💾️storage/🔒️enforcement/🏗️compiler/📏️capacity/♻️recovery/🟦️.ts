import{sameCallerCheckoutV1}from"../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import{machinePathV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{retireInactiveCargoStoreV1}from"../../../../../🧹️pruning/🏪️budget/⚙️execution/🟦️.ts";
import{repositoryCompilerLayoutV1}from"../../📍️layout/🟦️.ts";
import{requireCompilerWriterCustodyV1}from"../🟦️.ts";
import{lstat,mkdir,mkdtemp,rm}from"node:fs/promises";
import{nativeStatfsV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{join}from"node:path";
import{requireNativeStorageReservationV1,type NativeStorageReservationV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import{checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{readBuildMode,type BuildMode}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import{requireNativeStoragePathV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{collectGarbageNativeV1}from"../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🚰️single-flight/🟦️.ts";
import{laneMessageV1,unitCacheCapacityBytesV1,unitCacheRootV1}from"../../../../../🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import{measureVolumeV1}from"../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts";
import{holdLanesForWaitingRunV1,shedIdleLanesForHeadroomV1}from"../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import{resolveLanguageV1}from"../../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{reclaimSealedModulesV1}from"../../../../../🦀️cargo/🗃️unit-cache/🏛️seal/🟦️.ts";
import scratchSchema from"./📦️install-scratch/🧬️schema/🔣️.json"with{type:"json"};
/** ♻️ Reclaims inactive compiler caches under the retained real writer. */
export async function recoverCompactCompilerHeadroomV1(workspace:string,mode:BuildMode,original:ScriptInvocation,control:ResourceLeaseControl,storage:NativeStorageReservationV1):Promise<void>{
 checkScriptInvocation(original);checkResourceLeaseControl(control);requireIssuedResourceControlInvocationV1(control,original);requireNativeStorageReservationV1(storage,control);requireCompilerWriterCustodyV1(storage.backing.root,control);mode=readBuildMode(mode);if(storage.allocation.kind!=="compiler-workspace")throw Error("Original compiler pressure owner required");await storage.recheck();const protocol=schema.definitions.Protocol.const,requiredBytes=storage.allocation.bytes,available=async()=>{await storage.recheck();const fs=await nativeStatfsV1(storage.backing.root,{bigint:true}),bytes=Number(fs.bavail*fs.bsize);if(!Number.isSafeInteger(bytes)||bytes<0)throw Error("Actual compact compiler headroom required");return bytes;};
 const needBytes=requiredBytes-await available();
 if(needBytes<=0)return;
 if(process.env[scratchSchema.definitions.Protocol.const.previewEnvironment]==="1"){
  try{const {previewInstallScratchV1}=await import("./📦️install-scratch/🟦️.ts"),plan=await previewInstallScratchV1({storage,mode,workspace,invocation:original,control});process.stderr.write("[compiler install scratch preview] "+JSON.stringify(plan??{status:"busy"})+"\n");}
  catch(error){checkResourceLeaseControl(control);process.stderr.write("[compiler install scratch preview] unavailable: "+String((error as Error)?.message??error)+"\n");}
 }
 const root=unitCacheRootV1(storage.backing.root);
 requireNativeStoragePathV1(storage.backing.root,root);
 const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
 await reclaimSealedModulesV1(root,{dryRun:false,needBytes,language,signal:control.signal,write:line=>process.stderr.write(line+"\n")});
 if(await available()>=requiredBytes)return;
 const scratchStamp=process.env[scratchSchema.definitions.Protocol.const.retireEnvironment];
 if(scratchStamp!==undefined){
  const {retireInstallScratchV1}=await import("./📦️install-scratch/🟦️.ts"),retired=await retireInstallScratchV1({storage,mode,workspace,invocation:original,control},scratchStamp);
  process.stderr.write("[compiler install scratch] "+JSON.stringify(retired??{status:"busy"})+"\n");
  if(await available()>=requiredBytes)return;
 }
 if(sameCallerCheckoutV1(original.capabilities,workspace)){
  const {publishedCargoPinCandidatesV1,retireReproduciblePublishedCargoPinV1}=await import("../../../../../📦️artifacts/🏗️native-build/📥️published/🟦️.ts");
  const pinOwner={workspace,invocation:original,storage,control};
  let pinBudget=protocol.maximumDeletionBytes;
  for(const candidate of await publishedCargoPinCandidatesV1(pinOwner)){
   const before=await available();
   if(before>=requiredBytes)return;
   if(candidate.allocatedBytes>pinBudget)continue;
   if(await retireReproduciblePublishedCargoPinV1({...candidate,...pinOwner})){
    pinBudget-=candidate.allocatedBytes;
    const bytes=Math.max(0,await available()-before);
    process.stderr.write(protocol.pinRetired[language].replace("{name}",candidate.name).replace("{bytes}",String(bytes))+"\n");
   }
  }
  if(await available()>=requiredBytes)return;
 }
 try{const captureDirectory=repositoryCompilerLayoutV1(storage.backing.root,mode).captureDirectory;requireNativeStoragePathV1(storage.backing.root,captureDirectory);await storage.recheck();await mkdir(captureDirectory,{recursive:true});const artifactDirectory=await mkdtemp(join(captureDirectory,"cr-"));let remaining=Math.min(protocol.maximumDeletionBytes,storage.backing.maximumPhysicalBytes);try{for(const selected of[mode,mode==="prototype"?"release":"prototype"] as const){const layout=repositoryCompilerLayoutV1(storage.backing.root,selected);requireNativeStoragePathV1(storage.backing.root,layout.buildDirectory);try{const status=await lstat(layout.buildDirectory);if(!status.isDirectory()||status.isSymbolicLink())throw Error("Original compact compiler root required");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}for(let pass=0;pass<protocol.maximumMaintenancePasses&&remaining>0;pass++){const before=await available();if(before>=requiredBytes)return;const result=await retireInactiveCargoStoreV1({workspace,buildDirectory:layout.buildDirectory,relatedDirectories:[layout.targetDirectory],leaseDirectory:machinePathV1(workspace,".cache/b/l/m/data"),artifactDirectory,invocation:original,control,policy:{version:1,retainedBytes:Math.min(protocol.maintenanceRetainedBytes,storage.backing.maximumPhysicalBytes),targetAvailableBytes:requiredBytes,maximumDeletionBytes:remaining},preview:false,wait:false,deferPruneContention:true,compilerStorage:storage,compilerMode:selected});if(!result)return;remaining-=result.logicalBytes;await storage.recheck();if(result.availableBytes<=before||!result.units)break;}}}finally{await storage.recheck();await rm(artifactDirectory,{recursive:true});}}catch(error){checkResourceLeaseControl(control);if((error as NodeJS.ErrnoException)?.code!=="ENOSPC")throw error;}
}

/** 🧹️ Frees idle units through the single-flight collector for the missing compiler headroom. A run that is about to build in lanes of its own (`wanted`: its owner and, when known, its workspace and crates) first renews the hold of those lanes (`holdLanesForWaitingRunV1`) and says so once per lane, so neither the collector nor the shedding below removes them while the run waits; `now` is the clock of the holds and the shedding. */
type ReliefOptionsV1=Parameters<typeof collectGarbageNativeV1>[2]&Readonly<{shed?:typeof shedIdleLanesForHeadroomV1;say?:(line:string)=>void;wanted?:Parameters<typeof holdLanesForWaitingRunV1>[1];hold?:typeof holdLanesForWaitingRunV1;now?:()=>number}>;
export async function relieveUnitCacheRootV1(request:Readonly<{imageRoot:string;capacityBytes:number;maximumWorkspaceBytes:number;demandBytes:number}>,collect:typeof collectGarbageNativeV1=collectGarbageNativeV1,options:ReliefOptionsV1={}):Promise<"collected"|"running"|"skipped">{
 if(!Number.isSafeInteger(request.demandBytes)||request.demandBytes<=0)return "skipped";
 const {shed=shedIdleLanesForHeadroomV1,say,wanted,hold=holdLanesForWaitingRunV1,now=Date.now,...collector}=options,root=unitCacheRootV1(request.imageRoot),measure=()=>measureVolumeV1(request.imageRoot,request.capacityBytes),before=measure(),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,write=say??((line:string)=>process.stderr.write(line+"\n"));
 if(wanted)for(const lane of hold(root,wanted,now()))if(lane.fresh)write(laneMessageV1("laneHeldForWaitingRun",{lane:lane.id,freeGib:(before.freeBytes/2**30).toFixed(2),needGib:((before.freeBytes+request.demandBytes)/2**30).toFixed(2)},language));
 const result=await collect(root,unitCacheCapacityBytesV1({capacityBytes:request.capacityBytes,maximumWorkspaceBytes:request.maximumWorkspaceBytes}),{...collector,demandBytes:request.demandBytes});
 options.signal?.throwIfAborted();const after=measure();if(before.unmeasured||after.unmeasured)return result.running?"running":"collected";
 const missing=Math.max(0,request.demandBytes-Math.max(0,after.freeBytes-before.freeBytes));if(!missing)return result.running?"running":"collected";
 const free=()=>{const value=measure();if(value.unmeasured)throw Error("Actual compiler image headroom required");return value.freeBytes;};
 const lanes=await shed(root,{missingBytes:missing,freeBytes:free,onShed:(lane,bytes)=>write(laneMessageV1("laneShedForHeadroom",{lane,freeGib:(bytes/2**30).toFixed(2),needGib:((after.freeBytes+missing)/2**30).toFixed(2)},language)),...options.signal===undefined?{}:{signal:options.signal}},now());
 options.signal?.throwIfAborted();return lanes.length?"collected":result.running?"running":"collected";
}

/** 🧹️ Reclaims idle units within the original compiler reservation. */
export async function relieveUnitCacheHeadroomV1(storage:NativeStorageReservationV1,demandBytes:number,collect:typeof collectGarbageNativeV1=collectGarbageNativeV1,options:ReliefOptionsV1={}):Promise<"collected"|"running"|"skipped">{
 if(storage.allocation.kind!=="compiler-workspace")return "skipped";
 return relieveUnitCacheRootV1({imageRoot:storage.backing.root,capacityBytes:storage.backing.maximumPhysicalBytes,maximumWorkspaceBytes:storage.allocation.bytes,demandBytes},collect,options);
}
