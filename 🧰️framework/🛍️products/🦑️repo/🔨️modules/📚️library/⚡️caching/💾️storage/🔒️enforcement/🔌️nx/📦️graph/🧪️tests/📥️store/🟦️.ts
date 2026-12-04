import{createIssuedResourceControlV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {mkdtemp,mkdir,rm,readdir} from "node:fs/promises";
import {existsSync,lstatSync} from "node:fs";
import {join,relative} from "node:path";
import {withRepositoryCacheStoreV1} from "../../../../📦️budget/📥️opening/🏪️store/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1,repositoryCachePartitionRootV1} from "../../../../📦️budget/📥️opening/🟦️.ts";
import {recoverNativeStorageReservationV1,observeNativeStorageStateV1,nativeStorageRetirementPortV1} from "@semio-tech/process/artifacts/native-build/storage";
import {openNativePlatformStorageV1,retireNativePlatformStorageV1} from "@semio-tech/process/artifacts/native-build/storage/platform";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {requireIssuedScriptInvocationV1,type ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import * as owner from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import {AsyncLocalStorage} from "node:async_hooks";
import {registerBuildTestFixtureV1,type BuildTestFixtureV1} from "@semio-tech/process/testing/invocation";
import {withNxGraphOperationV1,withNxGraphOperationTaskV1,type NxGraphOperationV1,type NxGraphRetainedAuthorityV1,nxGraphOperationControlV1} from "../../🎛️operation/🟦️.ts";
import{privateRepositoryWorkspaceV1,testCheckoutRootV1}from"../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{withRepositoryCompilerRuntimeEntriesV1}from"../../../../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
const repository=await privateRepositoryWorkspaceV1();
type FixtureRunV1=<T>(law:ScriptInvocation,body:(store:owner.NxGraphCacheStoreV1,native:Set<string>,operation:NxGraphOperationV1,retirement:Map<string,owner.NxGraphNamespaceV1>)=>Promise<T>)=>Promise<T>;
type FixturePlacementV1="products"|"workspace";
const fixtures=new Map<FixturePlacementV1,BuildTestFixtureV1<FixtureRunV1>>();
/** 🎛️ Restores actual suite resources and immediately enters the privately issued law operation. */
export function nxGraphFixtureLawRunnerV1(retained:NxGraphRetainedAuthorityV1):<T>(law:ScriptInvocation,body:(operation:NxGraphOperationV1)=>Promise<T>)=>Promise<T>{const context=AsyncLocalStorage.snapshot();return(law,body)=>context(()=>withNxGraphOperationV1(retained,law,{version:1,kind:"law"},body));}
/** 🧪️ Holds one real isolated graph pool in the receiver-owned suite scope across genuine law aliases. */
async function withPrivatePoolV1<T>(original:ScriptInvocation,placement:FixturePlacementV1,body:(store:owner.NxGraphCacheStoreV1,native:Set<string>,operation:NxGraphOperationV1,retirement:Map<string,owner.NxGraphNamespaceV1>)=>Promise<T>):Promise<T>{
 requireIssuedScriptInvocationV1(original);
 let fixture=fixtures.get(placement);
 if(fixture===undefined){fixture=registerBuildTestFixtureV1((root,retain)=>
  withRepositoryCompilerRuntimeEntriesV1(testCheckoutRootV1(),root,createIssuedResourceControlV1(root,"nx:private-fixture-runtime",0),()=>
   privatePool(root,placement,async(store,native)=>{
    const run=nxGraphFixtureLawRunnerV1(store),retirement=new Map<string,owner.NxGraphNamespaceV1>();
    await retain((law,callback)=>run(law,operation=>callback(store,native,operation,retirement)));
    for(const [directory,descriptor] of retirement){
     if(!await owner.retireNxGraphNamespaceV1(store,descriptor))throw Error("Private publication namespace still has a reader");
     native.delete(directory);
    }
   })));
 fixtures.set(placement,fixture);}
 return fixture.run(run=>run(original,body));
}
/** 🧷️ Issues each test namespace from the same genuine bounded pool, retaining its native image until the callback settles. */
export async function withNxGraphFixtureV1<T>(sourceRoot:string,original:ScriptInvocation,body:(directory:string,environment:Record<string,string|undefined>,store:owner.NxGraphCacheStoreV1,track:(lease:owner.NxGraphNamespaceLeaseV1)=>Promise<void>,operation:NxGraphOperationV1)=>Promise<T>,placement:FixturePlacementV1="products"):Promise<T>{
 return withPrivatePoolV1(original,placement,async(store,native,operation,retirement)=>{const descriptor={version:1 as const,workspaceRoot:sourceRoot,toolingIdentity:"a".repeat(64),graphIdentity:"b".repeat(64),implementationIdentity:"c".repeat(64)},lease=await owner.acquireNxGraphNamespaceV1(store,descriptor);const childDirectory=join(lease.directory,schema.definitions.NativePolicy.const.directory);native.add(childDirectory);if(placement==="workspace")retirement.set(childDirectory,descriptor);const environment={...process.env,NX_WORKSPACE_ROOT_PATH:sourceRoot,NX_WORKSPACE_DATA_DIRECTORY:lease.directory,NX_PROJECT_GRAPH_CACHE_DIRECTORY:lease.directory,SEMIO_NX_NATIVE_GRAPH_DIRECTORY:lease.nativeDirectory,SEMIO_NX_GRAPH_STORAGE:store.root,SEMIO_NX_TOOLING_IDENTITY:descriptor.toolingIdentity,SEMIO_BUILD_GRAPH_DIGEST:descriptor.graphIdentity,SEMIO_NX_IMPLEMENTATION_IDENTITY:descriptor.implementationIdentity,SEMIO_NX_WATCHER_IDENTITY:undefined};try{return await withNxGraphOperationTaskV1(store.storage,store.control,nxGraphOperationControlV1(store.storage,store.control),()=>body(lease.directory,environment,store,async child=>{await child.recheck();if(!child.directory.startsWith(store.root+"/"))throw Error("Owned fixture child namespace required");native.add(join(child.directory,schema.definitions.NativePolicy.const.directory));},operation));}finally{
  await lease.release();
 }});
}

async function privatePool(original:ScriptInvocation,placement:FixturePlacementV1,body:(store:owner.NxGraphCacheStoreV1,native:Set<string>)=>Promise<void>):Promise<void>{
 const open=async(workspace:string,hostPhase:Parameters<typeof owner.prepareNxGraphCacheStorageV1>[2]):Promise<void>=>{
 const budget=repositoryCacheBudgetV1(workspace),control=scriptCompilerAdmissionControlV1(original,"nx:private-graph-fixture",0),leases=repositoryLeaseDirectoryV1(workspace),nativePolicy=schema.definitions.NativePolicy.const,native=new Set<string>();let poolDirectory:string|undefined,primary:{error:unknown}|undefined;
 try{await owner.prepareNxGraphCacheStorageV1(workspace,original,hostPhase,0);poolDirectory=budget.partitions.nx.directory;await owner.withNxGraphCacheStoreV1(workspace,original,hostPhase,async store=>{await body(store,native);});}catch(error){primary={error};throw error;}finally{
 const cleanup:unknown[]=[];for(const directory of native)if(existsSync(directory))try{if(!await retireNativePlatformStorageV1({directory,leaseDirectory:join(repository.root,".cache/b/l/m/data"),filesystemBytes:nativePolicy.filesystemBytes,maximumPhysicalBytes:nativePolicy.maximumPhysicalBytes,control},{version:1,wait:false}))throw Error("Private native fixture remains live");}catch(error){cleanup.push(error);}
 if(!cleanup.length&&poolDirectory&&existsSync(poolDirectory))try{await retireCharged({...budget.partitions.nx,leaseDirectory:leases,maximumPhysicalBytes:budget.partitions.nx.capacityBytes,control},["repository:nx-store"]);}catch(error){cleanup.push(error);}
 const graph=budget.partitions.graph;if(!cleanup.length&&existsSync(graph.directory))try{await retireCharged({...graph,leaseDirectory:leases,maximumPhysicalBytes:graph.capacityBytes,control},["repository:graph-store"]);}catch(error){cleanup.push(error);}
 const partition=budget.partitions.leases;if(!cleanup.length&&existsSync(partition.directory))try{if(!await retireNativePlatformStorageV1({...partition,leaseDirectory:budget.controlDirectory,maximumPhysicalBytes:partition.capacityBytes,maximumLeaseDatabaseBytes:16384,control},{version:1,wait:false}))throw Error("Private lease fixture remains live");}catch(error){cleanup.push(error);}
 if(!cleanup.length)await rm(workspace,{recursive:true,force:true});if(cleanup.length){if(primary?.error instanceof Error)attachCleanup(primary.error,cleanup);else if(!primary)throw new AggregateError(cleanup,"Private graph fixture cleanup failed");}
 }
 };
 if(placement==="workspace"){
  const parent=join(repository.root,".cache","graph-fixtures");
  await mkdir(parent,{recursive:true});
  return open(await mkdtemp(join(parent,"gf-")),createIssuedResourceControlV1(original,"nx:private-workspace-fixture",0));
 }
 return withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"cache:store-entry",0),(host,phase)=>mkdtemp(join(host.root,"gf-")).then(workspace=>open(workspace,phase)));
}
async function retireCharged(options:Parameters<typeof openNativePlatformStorageV1>[0],owners:readonly string[]):Promise<void>{
 const image=await openNativePlatformStorageV1(options);let primary:{error:unknown}|undefined;try{if(owners.includes("repository:nx-store"))await retirePoolChildren(image.root,options.control);const result=await image.withExclusiveMaintenance({version:1,wait:false},async port=>{const policy={version:1 as const,root:image.root,leaseDirectory:options.leaseDirectory,capacityBytes:options.maximumPhysicalBytes,maximumWorkspaceBytes:options.filesystemBytes,maximumArtifactBytes:options.filesystemBytes},state=await observeNativeStorageStateV1({policy,control:options.control,port});if(state.allocations.some(row=>!owners.includes(row.owner)))throw Error("Foreign private fixture allocation refused");let removed=false;const retiring=nativeStorageRetirementPortV1(port,async()=>{if(!removed){for(const name of await readdir(image.root)){if(name==="storage-events.jsonl")continue;await rm(join(image.root,name),{recursive:true,force:true});}removed=true;}});for(const row of state.allocations){const receipt=await recoverNativeStorageReservationV1({policy,control:options.control,port:retiring,id:row.id});await receipt.retire();}});if(!result.acquired)throw Error("Private graph fixture has active readers");}catch(error){primary={error};throw error;}finally{try{await image.close();}catch(error){if(primary)attachCleanup(primary.error,[error]);else throw error;}}if(!await retireNativePlatformStorageV1(options,{version:1,wait:false}))throw Error("Private graph fixture image remains live");
}

async function retirePoolChildren(root:string,control:Parameters<typeof openNativePlatformStorageV1>[0]["control"]):Promise<void>{const base=join(root,"nx/graphs");if(!existsSync(base))return;let count=0;for(const sdk of await readdir(base)){const sdkPath=join(base,sdk),sdkStat=lstatSync(sdkPath);if(!sdkStat.isDirectory()||sdkStat.isSymbolicLink()||sdkStat.dev!==lstatSync(root).dev||!/^[a-f0-9]{20}$/u.test(sdk))throw Error("Closed private fixture toolkit required");for(const name of await readdir(sdkPath)){const namespace=join(sdkPath,name),status=lstatSync(namespace);if(!status.isDirectory()||status.isSymbolicLink()||status.dev!==sdkStat.dev||!/^[a-f0-9]{20}$/u.test(name)||++count>schema.definitions.Policy.const.maximumNamespaces)throw Error("Closed private fixture namespace required");const directory=join(base,sdk,name,schema.definitions.NativePolicy.const.directory);if(existsSync(directory)&&!await retireNativePlatformStorageV1({directory,leaseDirectory:join(repository.root,".cache/b/l/m/data"),filesystemBytes:schema.definitions.NativePolicy.const.filesystemBytes,maximumPhysicalBytes:schema.definitions.NativePolicy.const.maximumPhysicalBytes,control},{version:1,wait:false}))throw Error("Private fixture has an active native reader");}}}
/** 🛟️ Reopens only an exact products-hosted private fixture and retires its actual remaining images under fresh original custody. */
export async function recoverNxGraphFixtureV1(original:ScriptInvocation,workspace:string):Promise<void>{return withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"cache:store-entry",0),async(host,hostPhase)=>{const inside=relative(host.root,workspace);if(!/^gf-[a-zA-Z0-9]+$/u.test(inside)||lstatSync(workspace).isSymbolicLink()||!lstatSync(workspace).isDirectory())throw Error("Exact owned private graph fixture required");const budget=repositoryCacheBudgetV1(workspace),control=scriptCompilerAdmissionControlV1(original,"nx:private-graph-recovery",0),pool=budget.partitions.nx;if(existsSync(pool.directory))await retireCharged({...pool,leaseDirectory:repositoryLeaseDirectoryV1(workspace),maximumPhysicalBytes:pool.capacityBytes,control},["repository:nx-store"]);const graph=budget.partitions.graph;if(existsSync(graph.directory))await retireCharged({...graph,leaseDirectory:repositoryLeaseDirectoryV1(workspace),maximumPhysicalBytes:graph.capacityBytes,control},["repository:graph-store"]);const lease=budget.partitions.leases;if(existsSync(lease.directory)&&!await retireNativePlatformStorageV1({...lease,leaseDirectory:budget.controlDirectory,maximumPhysicalBytes:lease.capacityBytes,maximumLeaseDatabaseBytes:16384,control},{version:1,wait:false}))throw Error("Private recovered fixture still has active leases");await rm(workspace,{recursive:true,force:true});});}

function attachCleanup(primary:unknown,errors:readonly unknown[]):void{if(primary instanceof Error&&Object.isExtensible(primary))try{Object.defineProperty(primary,"graphFixtureCleanupErrors",{value:errors});}catch{}}
