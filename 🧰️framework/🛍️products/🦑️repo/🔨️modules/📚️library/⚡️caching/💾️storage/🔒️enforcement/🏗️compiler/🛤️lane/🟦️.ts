import {profilePhaseV1} from "../../../../../🏗️build/⏱️profile/🟨️.mjs";
import {} from "node:fs";
import {nativeDirectoryHostAvailableBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {boundedLaneGrowthVolumeV1} from "../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/📐️physical-headroom.ts";
import {nativeStatfsSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {agentSessionAddressV1,currentAgentSessionV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../../🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {acquirePooledLaneV1,poolQuotaBytesV1} from "../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import {acquireProductLaneV1} from "../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🎯️product/🟦️.ts";
import {measureVolumeV1} from "../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts";
import {laneMessageV1,unitCacheCapacityBytesV1,unitCacheEnvironmentV1,unitCacheRootV1} from "../../../../🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import {laneIncrementalEnvironmentV1,laneIncrementalModeV1,type LanePurposeV1} from "../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🌱️incremental-mode/🟦️.ts";
import {admitLaneGrowthV1,recordLaneGrowthV1} from "../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts";
import {coldLaneForecastV1} from "../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️forecast.ts";
import {withLaneRetentionV1} from "../../../../🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts";
import {LANE_OWNER_VARIABLE_V1,laneOwnerTextV1} from "../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🔐️ownership/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {cacheLedgerV1,cacheRootDirectoryV1} from "../../../🧾️ledger/🟦️.ts";
import {machineHostCapV1,machinePolicyV1,resolveMachineTotalV1,splitMachineBudgetV1} from "../../../🧾️ledger/🎚️machine/🟦️.ts";
import type {RepositoryCompilerStoreV1} from "../🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
/** 📣️ Prints a lane wait notice to stderr in the language the environment resolves. */
export function productLaneReporterV1(environment:Environment):(kind:Parameters<typeof laneMessageV1>[0],parameters:Readonly<Record<string,string|number>>)=>void{
 return (kind,parameters)=>{process.stderr.write(laneMessageV1(kind,parameters,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],environment).language)+"\n");};
}

/** 🛤️ What a caller says about the compile it is about to run: the crates it builds or tests (the affinity of its lane), whether the lane compiles through the shared unit cache (`false` when its target directory is a private one) and what it compiles for (`purpose`, `verify` unless the caller is an interactive loop; the policy decides from it whether Cargo keeps incremental sessions, see `laneIncrementalModeV1`). */
export type CompilerLaneRequestV1=Readonly<{workspace?:string;crates:readonly string[];unitCache?:boolean;flavour?:string;fresh?:boolean;purpose?:LanePurposeV1}>;

/** 🧱️ The compiler store's quota in the machine disk budget: the total from the environment or the machine file, bounded by the host share of the volume that holds the repository (`machineHostCapV1`, 60 % by policy), split by the declared weights; `null` when no budget is known. It bounds the recorded bytes of the idle lanes (`compilerLaneQuotaBytesV1`) and the declared capacities of the lane images (`commitmentBytes` of the pool acquisition). */
export async function compilerLaneStoreBytesV1(host:string,environment:Environment):Promise<number|null>{
 try{
  const declared=machinePolicyV1(),fileText=await readFile(join(cacheRootDirectoryV1(host,cacheLedgerV1(),"repository"),declared.file),"utf8").catch(()=>undefined),stated=resolveMachineTotalV1({environment,...fileText===undefined?{}:{fileText}},declared).bytes;
  const volume=(()=>{try{const row=nativeStatfsSyncV1(host);return Number(row.blocks)*row.bsize;}catch{return null;}})(),total=Math.min(stated,machineHostCapV1(declared,volume));
  return splitMachineBudgetV1(total,declared.stores.map(store=>({id:store.id,weight:store.weightBasisPoints,floor:store.floorBytes,demand:Number.MAX_SAFE_INTEGER})),true).get(UNIT_CACHE_POLICY_V1.pool.machineStore)??null;
 }catch{return null;}
}

/** 💰️ The recorded bytes the idle lanes of the pool may hold on this machine: the lane share of the smaller of the image capacity and the compiler store's quota in the machine disk budget (see `compilerLaneStoreBytesV1`). */
export async function compilerLaneQuotaBytesV1(host:string,environment:Environment,capacityBytes:number):Promise<number>{return poolQuotaBytesV1(capacityBytes,await compilerLaneStoreBytesV1(host,environment));}

/** 🧪️ The environment of a Cargo process that compiles in one lane: the lane's target and build directories, the incremental mode its purpose sets in the policy (the one `CARGO_INCREMENTAL` entry, whatever the caller's environment says) and, unless switched off, the unit cache wrapper chain with the lane's crates as the focus compiled incrementally in the lane. Pure. */
export function compilerLaneEnvironmentV1(input:Readonly<{environment:Environment;cacheRoot:string;lane:Readonly<{id:string;base:string;target:string;build:string}>;toolchain:string;crates:readonly string[];unitCache:boolean;purpose?:LanePurposeV1}>):Environment{
 const lane={...input.environment,CARGO_TARGET_DIR:input.lane.target,CARGO_BUILD_BUILD_DIR:input.lane.build,...laneIncrementalEnvironmentV1(input.purpose)};
 if(!input.unitCache||input.environment.SEMIO_UNIT_CACHE==="off")return Object.freeze(lane);
 return Object.freeze({...lane,...unitCacheEnvironmentV1({cacheRoot:input.cacheRoot,lane:input.lane.id,laneRoot:input.lane.base,compiler:input.environment.RUSTC??"rustc",toolchain:input.toolchain,focus:input.crates,environment:input.environment,features:{buildScripts:true}})});
}

/** 🏊️ Runs `body` on a view of the compiler store whose build and target directories are a lane of the pool (see `acquirePooledLaneV1`) and whose environment routes the compiler through the unit cache, so the caller compiles beside every other Cargo process instead of queueing behind a custody of the shared directory. The view carries the same storage, control and capture directory as the store; the lane's provenance ledger and logs are published into the store's shared build directory and only then is the lane released, when `body` settles (see `withLaneRetentionV1`). */
export async function withCompilerLaneViewV1<T>(input:Readonly<{host:string;store:RepositoryCompilerStoreV1;control:ResourceLeaseControl;request:CompilerLaneRequestV1;register:(view:RepositoryCompilerStoreV1)=>void}>,body:(view:RepositoryCompilerStoreV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{return withCompilerWorkspaceViewV1(input,body);}

/** 🎯️ Holds the exact intended product workspace independently of transient execution-lane affinity. */
export async function withCompilerProductViewV1<T>(input:Readonly<{host:string;store:RepositoryCompilerStoreV1;control:ResourceLeaseControl;request:CompilerLaneRequestV1;product:string;yieldLane?:boolean;register:(view:RepositoryCompilerStoreV1)=>void}>,body:(view:RepositoryCompilerStoreV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{return withCompilerWorkspaceViewV1(input,body,input.product);}

async function withCompilerWorkspaceViewV1<T>(input:Readonly<{host:string;store:RepositoryCompilerStoreV1;control:ResourceLeaseControl;request:CompilerLaneRequestV1;yieldLane?:boolean;register:(view:RepositoryCompilerStoreV1)=>void}>,body:(view:RepositoryCompilerStoreV1,control:ResourceLeaseControl)=>Promise<T>,product?:string):Promise<T>{
 const {store,control,request}=input as typeof input&Readonly<{yieldLane?:boolean}>,space=readNativeStorageReservationPolicyV1(store.storage,store.control),cacheRoot=unitCacheRootV1(store.root),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],store.environment).language,session=currentAgentSessionV1({environment:store.environment});
 await store.storage.recheck();
 const capacityBytes=unitCacheCapacityBytesV1(space),quotaBytes=await compilerLaneQuotaBytesV1(input.host,store.environment,capacityBytes),flavour=request.flavour;
 const owner={session:agentSessionAddressV1(session),agent:session.agent.id},options={signal:control.signal,volume:()=>measureVolumeV1(cacheRoot,capacityBytes),report:(kind:Parameters<typeof laneMessageV1>[0],parameters:Readonly<Record<string,string|number>>)=>{process.stderr.write(laneMessageV1(kind,parameters,language)+"\n");}};
 const commitmentBytes=await compilerLaneStoreBytesV1(input.host,store.environment),commitment=commitmentBytes===null?{}:{commitmentBytes};
 const lane=await(product===undefined?acquirePooledLaneV1(cacheRoot,{...request.workspace===undefined?{}:{workspace:request.workspace},crates:request.crates,quotaBytes,...commitment,owner,...request.fresh===true?{fresh:true}:{},...laneIncrementalModeV1(request.purpose)==="off"?{share:"workspace"}:{},...flavour===undefined?{}:{flavour}},options):profilePhaseV1("cargo.product.claim",()=>acquireProductLaneV1(cacheRoot,{key:product,...request.workspace===undefined?{}:{workspace:request.workspace},crates:request.crates,quotaBytes,...commitment,owner,...flavour===undefined?{}:{flavour}},{...options,onHeld:input.yieldLane===true?"refuse":"wait"})));
 return withLaneRetentionV1({lane,shared:store.buildDirectory,language,report:line=>{process.stderr.write(line+"\n");}},async(registerRecipeTarget)=>{
  for(const path of[lane.paths.target,lane.paths.build])requireNativeStoragePathV1(store.storage.backing.root,path);
  await admitLaneGrowthV1({root:cacheRoot,lane:lane.paths.id,capacityBytes,incremental:laneIncrementalModeV1(request.purpose),language,report:line=>{process.stderr.write(line+"\n");},raw:measureVolumeV1,measure:(root,capacity)=>boundedLaneGrowthVolumeV1(measureVolumeV1(root,capacity),nativeDirectoryHostAvailableBytesV1(root)),signal:control.signal});
  const view:RepositoryCompilerStoreV1=Object.freeze({...store,buildDirectory:lane.paths.build,registerRecipeTarget,environment:Object.freeze({...compilerLaneEnvironmentV1({environment:store.environment,cacheRoot,lane:{id:lane.paths.id,base:lane.paths.base,target:lane.paths.target,build:lane.paths.build},toolchain:store.toolchain.digest,crates:request.crates,unitCache:request.unitCache??true,...request.purpose===undefined?{}:{purpose:request.purpose}}),[LANE_OWNER_VARIABLE_V1]:laneOwnerTextV1({lane:lane.paths.id,...ownProcessIdentityV1()})})});
  const refusal=view.environment.SEMIO_UNIT_CACHE_REFUSAL;if(refusal&&refusal!==store.environment.SEMIO_UNIT_CACHE_REFUSAL)process.stderr.write(refusal+"\n");
  input.register(view);
  const cold=coldLaneForecastV1(lane.paths.base);let completed=false;try{const result=await body(view,control);checkResourceLeaseControl(control);completed=cold&&!coldLaneForecastV1(lane.paths.base)&&(result===undefined||typeof result!=="number"&&!(typeof result==="object"&&result!==null&&("status" in result||"exitCode" in result)));return result;}finally{recordLaneGrowthV1(cacheRoot,lane.paths.id,Date.now(),completed);}
 });
}
