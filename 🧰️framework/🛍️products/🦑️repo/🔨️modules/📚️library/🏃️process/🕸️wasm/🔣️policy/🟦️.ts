import type {ArtifactPublicationOptions} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {recordPublishedWasmV1} from "./📤️publication/🟦️.ts";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{wasmPackageCargoConsumptionV1}from"../../../🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import {inputStoreV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/♻️input-store/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {withRepositoryCompilerStoreLaneV1,withRepositoryCompilerStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {repositoryCargoCompilerInputsV1,repositoryCargoNetworkV1} from "../../🦀️cargo/📥️dependencies/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withRepositoryArtifactDestinationV1,stageRepositoryArtifacts} from "../../../⚡️caching/📦️artifacts/🟦️.ts";
import {repositoryWasmPackageRequestV1} from "../../../⚡️caching/📦️artifacts/🕸️wasm/📋️contract/🟦️.ts";
import {wasmCompilerSelectionArgumentsV1,withProducedWasmPackageTaskV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🕸️wasm-build/🟦️.ts";
import {retryAfterOutOfSpaceV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {existsSync,readFileSync,realpathSync} from "node:fs";
import {join,resolve,relative,dirname,basename,isAbsolute,sep} from "node:path";
import {spawnSync} from "node:child_process";
import {getWorkspaceRoot} from "../../../🗂️workspaces/🟦️.ts";
import { cargoToolCommandV1, requireWasmBindgenSourceLockV1, wasmBindgenVersion, wasmBindgenCargoCommandV1, wasmBindgenCommandMatchesV1 } from "../../../⚡️caching/🦀️cargo/🕸️wasm-bindgen/🟦️.ts";
import { cargoDirectories } from "../../../⚡️caching/🦀️cargo/🗂️directories/🟦️.ts";
import {prepareCargoWorkspaceInvocation} from "../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {repositoryCargoPreparationStorageV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🟦️.ts";
import {prepareRepositoryCargoSchedulerV1} from "../../🦀️cargo/🧰️native-helpers/🟦️.ts";
import {preparedBinaryen} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts";
import {resolveWorkspaceBin} from "../../🟦️.ts";
import {toolPinValueV1} from "../../../🏗️build/🧰️tool-setup/🟦️.ts";
import {readBuildMode} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {requestedCompilerAdmissionControlV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {buildBudgetMs} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import {buildWasmWebV1,type WasmPackWebBuildOptions,type WasmBuildPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🕸️wasm-build/🟦️.ts";
import { runtimeSupportsV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import { runtimeWhichV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import {holdOwnedRunSourceV1,holdRunSourceV1,runSourceOfEnvironmentV1,runSourcePathV1,type RunSourceV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import {ownedSourceProductsRootV1} from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import {snapshotOriginOfRootV1} from "../../../🏗️build/📸️snapshot/🧷️origin/🟨️.mjs";
import {managedBrowserEngineSourceV1} from "../../../🎛️commands/🛠️dev/🌐️browser-tools/📸️managed/🟦️.ts";
/** 🔌️ Observes only owned lock data, candidate executables and their finite native identity. */
export interface WasmBindgenToolPortV1{
 lock(workspace:string):string;prepared(workspace:string):string;exists(command:string):boolean;lookup(environment:Readonly<Record<string,string|undefined>>):string|null;probe(command:string,environment:Readonly<Record<string,string|undefined>>):Readonly<{status:number|null;stdout:string}>;
}
const WASM_BINDGEN_TOOL_PORT_V1:WasmBindgenToolPortV1={
 lock:workspace=>readFileSync(join(workspace,"Cargo.lock"),"utf8"),
 prepared:workspace=>wasmBindgenCargoCommandV1(join(repositoryCachePartitionRootV1(workspace,"rust"),"cargo","home")),
 exists:existsSync,
 lookup:environment=>runtimeSupportsV1("which")?runtimeWhichV1("wasm-bindgen",{PATH:environment.PATH}):null,
 probe:(command,environment)=>{const result=spawnSync(command,["--version"],{windowsHide:true,env:environment,encoding:"utf8",timeout:10000});return{status:result.status,stdout:result.stdout??""};},
};
/** 📦️ Resolves the exact locked owned generator before an ambient executable. */
export function resolveWasmBindgenBin(repoRoot=getWorkspaceRoot(),env:Readonly<Record<string,string|undefined>>=process.env,port:WasmBindgenToolPortV1=WASM_BINDGEN_TOOL_PORT_V1,toolRoot:string=repoRoot):string{
 const version=wasmBindgenVersion(port.lock(repoRoot));if(env.WASM_BINDGEN_VERSION&&env.WASM_BINDGEN_VERSION!==version)throw Error("WASM_BINDGEN_VERSION disagrees with Cargo.lock");
 const explicit=env.SEMIO_TOOL_WASM_BINDGEN,candidates:readonly (readonly [string,string|null])[]=explicit?[["SEMIO_TOOL_WASM_BINDGEN",resolve(toolRoot,explicit)]]:[...(env.CARGO_HOME?[["CARGO_HOME",wasmBindgenCargoCommandV1(env.CARGO_HOME)] as const]:[]),["prepared / vorbereitet",port.prepared(toolRoot)],["PATH",port.lookup(env)]],seen=new Map<string,string>(),details:string[]=[];
 for(const [source,command] of candidates){if(!command){details.push(source+": unavailable / nicht vorhanden");continue;}let outcome=seen.get(command);if(outcome===undefined){if(!port.exists(command))outcome="unavailable / nicht vorhanden";else{const observed=port.probe(command,env);if(observed.status===0&&wasmBindgenCommandMatchesV1(observed.stdout,version))return command;outcome=observed.status===0?"version mismatch / Versionsabweichung: "+JSON.stringify(observed.stdout.trim().replace(/[\u0000-\u001f\u007f]/g," ").slice(0,160)).slice(1,-1):"probe failed / Prüfung fehlgeschlagen ("+(observed.status??"no exit status / kein Exitstatus")+")";}seen.set(command,outcome);}details.push(source+": "+command+" — "+outcome);}
 throw Error("wasm-bindgen "+version+" is required; run repo run workspace:deps-wasm / wasm-bindgen "+version+" ist erforderlich; repo run workspace:deps-wasm ausführen\n"+details.join("\n"));
}

/** 🧰️ Resolves the managed pinned wasm-pack independently of the selected binding generator. */
export function resolveManagedWasmPackV1(workspace:string,environment:Readonly<Record<string,string|undefined>>,port:{prepared:(workspace:string)=>string;exists:(path:string)=>boolean;probe:(path:string,environment:Readonly<Record<string,string|undefined>>)=>Readonly<{status:number|null;stdout:string}>;version:()=>string}=WASM_PACK_TOOL_PORT_V1):string|undefined {
 const command=port.prepared(workspace);if(!port.exists(command))return undefined;
 const result=port.probe(command,environment),version=port.version();
 if(result.status!==0||!result.stdout.trim().split(/\s+/u).includes(version))throw Error("Prepared wasm-pack must match its pin: "+version);
 return command;
}
const WASM_PACK_TOOL_PORT_V1={prepared:(workspace:string)=>cargoToolCommandV1(join(repositoryCachePartitionRootV1(workspace,"rust"),"cargo","home"),"wasm-pack"),exists:existsSync,probe:WASM_BINDGEN_TOOL_PORT_V1.probe,version:()=>toolPinValueV1("wasm-pack")};

/** 🏗️ Preserves the caller-selected browser compiler environment. */
export function wasmBuildEnvironment(repoRoot: string, env: NodeJS.ProcessEnv = process.env): NodeJS.ProcessEnv {
  return { ...env };
}

/** 🧭️ Selects optimizer lookup while preserving the pinned generator. */
export function wasmPackEnvironment(repoRoot: string, bindgen: string, env: Readonly<Record<string,string|undefined>>): Record<string,string|undefined> {
  const expectedBindgen=process.platform === "win32" ? "wasm-bindgen.exe" : "wasm-bindgen", name=basename(bindgen);
  if ((process.platform === "win32" ? name.toLowerCase() : name) !== expectedBindgen) throw Error("wasm-pack requires the selected wasm-bindgen executable to be named " + expectedBindgen + "; set SEMIO_TOOL_WASM_BINDGEN to that named executable");
  const optimizer = env.SEMIO_WASM_OPT_BIN ? resolve(repoRoot, env.SEMIO_WASM_OPT_BIN) : preparedBinaryen(repoRoot);
  if (optimizer && basename(optimizer) !== (process.platform === "win32" ? "wasm-opt.exe" : "wasm-opt")) throw new Error("SEMIO_WASM_OPT_BIN must name a wasm-opt executable");
  const inheritedPath=env.PATH??Object.entries(env).find(([key])=>key.toUpperCase()==="PATH")?.[1],environment:Record<string,string|undefined>={...env,SEMIO_TOOL_WASM_BINDGEN:bindgen};
  for(const key of Object.keys(environment))if(key.toUpperCase()==="PATH")delete environment[key];
  environment.PATH=[dirname(bindgen),...(optimizer?[dirname(optimizer)]:[]),inheritedPath].filter(Boolean).join(process.platform==="win32"?";":":");
  if (optimizer) {
    const selected = runtimeWhichV1("wasm-opt", { PATH: environment.PATH });
    if (!selected || realpathSync(selected) !== realpathSync(optimizer)) throw new Error("Selected wasm-opt is missing or shadowed by another tool");
  }
  return environment;
}

/** 🔨️ Authors tools and compiler stores from one explicit child environment. */
export function repositoryWasmBuildPolicyV1(cwd: string, compilerEnvironment: Readonly<Record<string,string|undefined>> = process.env, sourceRoot?:string): WasmBuildPolicyV1 {
  const mode=readBuildMode(compilerEnvironment.SEMIO_BUILD_MODE),workspace=getWorkspaceRoot(compilerEnvironment),root=sourceRoot===undefined?workspace:resolve(sourceRoot),owner=relative(root,resolve(cwd));
  if(!owner||isAbsolute(owner)||owner===".."||owner.startsWith(".."+sep))throw Error("Contained WASM source owner required");
  requireWasmBindgenSourceLockV1(root,owner.replaceAll("\\","/"));
  const bindgen=resolveWasmBindgenBin(root,compilerEnvironment,undefined,workspace),environment=wasmPackEnvironment(workspace,bindgen,compilerEnvironment),local=resolveWorkspaceBin("wasm-pack",cwd),managed=resolveManagedWasmPackV1(workspace,compilerEnvironment);
  const cargo=runtimeParseTomlV1(readFileSync(join(cwd,"Cargo.toml"),"utf8")) as {package?:{name?:string}};
  if(!cargo.package?.name)throw Error("WASM source owner requires an authored Cargo package name");
  return {version:1,workspaceRoot:root,sourceBoundary:repositoryStrictStorageV1(workspace).sourceBoundary,compilerConfiguration:join(root,".cargo/config.toml"),cwd:resolve(cwd),sourceOwner:owner.replaceAll("\\","/"),mode,artifactDirectory:compilerEnvironment.SEMIO_TEST_ARTIFACT_DIR?resolve(compilerEnvironment.SEMIO_TEST_ARTIFACT_DIR):join(cwd,"dist"),buildDirectory:cargoDirectories(workspace,compilerEnvironment).build,leaseDirectory:machinePathV1(workspace,".cache","b","l","m","data"),budgetMs:buildBudgetMs(),packageName:cargo.package.name,searchPath:environment.PATH??"",bindgen:{command:bindgen,args:[]},wasmPack:managed?{command:managed,args:[]}:local?{command:process.execPath,args:[local]}:{command:"wasm-pack",args:[]}};
}

export type RepositoryWasmBuildOptionsV1=Omit<WasmPackWebBuildOptions,"postLink"|"storage"|"environment"|"cargoConfigurationSelectors"|"withCargoInputs">&Readonly<{invocation:ScriptInvocation;producer:"browser-canvas"|"browser-module";onPublished?:ArtifactPublicationOptions["onPublished"]}>;
export type WasmSourcePortV1=Readonly<{read:(environment:Readonly<Record<string,string|undefined>>,workspace:string)=>RunSourceV1|undefined|Promise<RunSourceV1|undefined>;hold:(root:string,origin:string)=>Promise<RunSourceV1>;physical:(path:string)=>string}>;
const WASM_SOURCE_PORT_V1:WasmSourcePortV1={read:async(environment,workspace)=>runSourceOfEnvironmentV1(environment,workspace)??await holdOwnedRunSourceV1(environment,workspace),hold:holdRunSourceV1,physical:realpathSync};
/** 📸️ Admits the issued owner and its component within the verified, retained run source. */
export async function resolveRepositoryWasmSourceV1(authority:ReturnType<typeof readNativeCallerAuthorityV1>,rsDir:string,componentDir:string,environment:Readonly<Record<string,string|undefined>>,port:WasmSourcePortV1=WASM_SOURCE_PORT_V1,managed?:RunSourceV1):Promise<Readonly<{root:string;owner:string;rsDir:string;componentDir:string;snapshot:Readonly<Record<string,string>>}>>{
 const workspace=resolve(authority.repositoryRoot),environmentSource=await port.read(environment,workspace);if(managed&&environmentSource&&(managed.digest!==environmentSource.digest||resolve(managed.root)!==resolve(environmentSource.root)))throw Error("Conflicting WASM source authorities");const pinned=managed??environmentSource,source=pinned?await port.hold(pinned.root,workspace):undefined;
 if(pinned&&(!source||source.digest!==pinned.digest||resolve(source.root)!==resolve(pinned.root)||resolve(source.origin)!==workspace))throw Error("Verified WASM run source required / Verifizierte WASM-Laufquelle erforderlich");
 const root=resolve(source?.root??workspace),same=(a:string,b:string)=>process.platform==="win32"?a.toLowerCase()===b.toLowerCase():a===b,inside=(base:string,path:string)=>{const tail=relative(base,resolve(path));if(!tail||isAbsolute(tail)||tail===".."||tail.startsWith(".."+sep)||!same(relative(port.physical(base),port.physical(resolve(path))),tail))throw Error("Contained WASM source required / Enthaltene WASM-Quelle erforderlich");return tail;};
 if(source&&"command" in authority.original){
  const command=authority.original.command,declared=relative(workspace,resolve(workspace,command.workingDirectory));
  if(declared&&!isAbsolute(declared)&&declared!==".."&&!declared.startsWith(".."+sep)){
   const outer=resolve(rsDir,...declared.split(sep).map(()=>"..")),view=snapshotOriginOfRootV1(outer);
   if(view&&same(relative(resolve(view.liveRoot),workspace),"")&&environment.SEMIO_SOURCE_SNAPSHOT===view.digest&&environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT!==undefined&&same(relative(resolve(view.receiptFile),resolve(environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT)),"")&&command.arguments.some(argument=>isAbsolute(argument)&&same(relative(dirname(resolve(argument)),resolve(rsDir)),""))){
    const receipt=JSON.parse(readFileSync(view.receiptFile,"utf8")) as {consistent?:boolean};if(receipt.consistent!==true)throw Error("Consistent outer WASM snapshot required / Konsistenter äußerer WASM-Snapshot erforderlich");
    const outerOwner=inside(outer,rsDir),outerComponent=inside(outer,componentDir);if(!same(outerOwner,declared))throw Error("Original declared WASM owner required / Ursprünglicher deklarierter WASM-Eigentümer erforderlich");
    rsDir=resolve(root,outerOwner);componentDir=resolve(root,outerComponent);
   }
  }
 }
 if(source){rsDir=runSourcePathV1(source,resolve(rsDir));componentDir=runSourcePathV1(source,resolve(componentDir));}
 const owner=inside(root,rsDir).replaceAll("\\","/");inside(root,componentDir);
 if("command" in authority.original&&!same(relative(workspace,resolve(workspace,authority.original.command.workingDirectory)).replaceAll("\\","/"),owner))throw Error("Original declared WASM owner required / Ursprünglicher deklarierter WASM-Eigentümer erforderlich");
 return{root,owner,rsDir:resolve(rsDir),componentDir:resolve(componentDir),snapshot:source?{SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:root,SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN:workspace,SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:source.digest}:{}};
}
/** 🧭️ Selects the broker's admitted tool root only for the exact issued held source. */
export function wasmHeldSchedulerRootV1(workspace:string,sourceRoot:string,authority:Readonly<{repositoryRoot:string;codeRoot:string}>,cut:unknown,invocation:ScriptInvocation,control:Parameters<typeof prepareRepositoryCargoSchedulerV1>[1],verify:(invocation:ScriptInvocation,cut:unknown,control:Parameters<typeof prepareRepositoryCargoSchedulerV1>[1])=>Readonly<{sourceRoot:string}>):string{
 if(cut===undefined)return sourceRoot;const source=resolve(sourceRoot),root=resolve(workspace);if(resolve(verify(invocation,cut,control).sourceRoot)!==source||source===root)throw Error("Exact distinct held Wasm source cut required");return resolve(authority.repositoryRoot)===root&&resolve(authority.codeRoot)===root?root:sourceRoot;
}
/** 🎟️ Prepares the scheduler and exact post-link tools for one issued Wasm compiler lane. */
export async function prepareRepositoryWasmAdmissionV1(invocation:ScriptInvocation,control:Parameters<typeof prepareRepositoryCargoSchedulerV1>[1],workspace:string,store:Parameters<typeof prepareRepositoryCargoSchedulerV1>[3],sourceRoot:string,policy:WasmBuildPolicyV1,ports:Readonly<{scheduler:typeof prepareRepositoryCargoSchedulerV1;which:typeof runtimeWhichV1}>={scheduler:prepareRepositoryCargoSchedulerV1,which:runtimeWhichV1},heldCut?:unknown){
 const optional=(name:string):Record<string,string>=>{const found=ports.which(name,{PATH:policy.searchPath});return found?{[name]:found}:{}};
 let schedulerRoot=sourceRoot;if(heldCut!==undefined){const {requireOwnedPlaygroundSourceCutControlV1}=await import("../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts");schedulerRoot=wasmHeldSchedulerRootV1(workspace,sourceRoot,readNativeCallerAuthorityV1(invocation.capabilities),heldCut,invocation,control,requireOwnedPlaygroundSourceCutControlV1);}
 return {scheduler:await ports.scheduler(invocation,control,workspace,store,schedulerRoot),historyRoot:join(store.root,"components"),shimDirectory:join(store.buildDirectory,"post-link-tools"),tools:{"wasm-bindgen":policy.bindgen.command,...optional("wasm-opt"),...optional("wasm-tools")}};
}
const WASM_BUILD_PORTS_V1=Object.freeze({CATALOG_LANGUAGES_V1,buildWasmWebV1,checkResourceLeaseControl,prepareCargoWorkspaceInvocation,prepareRepositoryCargoSchedulerV1,readNativeCallerAuthorityV1,repositoryCargoCompilerInputsV1,repositoryCargoNetworkV1,repositoryWasmBuildPolicyV1,repositoryWasmPackageRequestV1,requireIssuedResourceControlInvocationV1,requireNativeStoragePathV1,resolveLanguageV1,resolveRepositoryWasmSourceV1,retryAfterOutOfSpaceV1,runtimeWhichV1,scriptInvocationEnvironment,stageRepositoryArtifacts,wasmCompilerSelectionArgumentsV1,withProducedWasmPackageTaskV1,withRepositoryArtifactDestinationV1,withRepositoryCacheStoreV1,withRepositoryCompilerStoreLaneV1,withRepositoryCompilerStoreV1,repositoryCargoPreparationStorageV1,wasmPackageCargoConsumptionV1});
export type BuildRepositoryWasmWebPortsV1=Partial<typeof WASM_BUILD_PORTS_V1>;
const WASM_PUBLICATION_PORTS_V1={ownedSourceProductsRootV1,repositoryWasmPackageRequestV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts,recordPublishedWasmV1};
type WasmDestinationOptions=Parameters<typeof withRepositoryArtifactDestinationV1>[0];
/** 📦️ Publishes the package at its selected owned-source root and forwards live publication custody. */
export async function publishRepositoryWasmPackageV1(value:Readonly<{workspace:string;products:{root:string;storage:WasmDestinationOptions["storage"];control:WasmDestinationOptions["control"]};phase:WasmDestinationOptions["phaseControl"];invocation:ScriptInvocation;environment:Readonly<Record<string,string|undefined>>;packageOwner:Parameters<typeof repositoryWasmPackageRequestV1>[1];files:ReadonlyMap<string,string>;onPublished?:ArtifactPublicationOptions["onPublished"]}>,ports:Partial<typeof WASM_PUBLICATION_PORTS_V1>={}):Promise<void>{
 const {ownedSourceProductsRootV1,repositoryWasmPackageRequestV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts,recordPublishedWasmV1}={...WASM_PUBLICATION_PORTS_V1,...ports},request=repositoryWasmPackageRequestV1(await ownedSourceProductsRootV1(value.products.root,value.workspace,value.environment),value.packageOwner);
 await withRepositoryArtifactDestinationV1({workspace:value.workspace,invocation:value.invocation,storage:value.products.storage,control:value.products.control,phaseControl:value.phase,directory:request.path},destination=>stageRepositoryArtifacts(destination,request.owner,value.files,value.onPublished?{onPublished:value.onPublished}:undefined));
 await recordPublishedWasmV1(value.invocation.capabilities,value.workspace,request.path,value.environment);
}
/** 🏠️ Binds fleet discovery to the caller's issued original checkout while retaining the selected source cut. */
export function wasmCompilerWorkspaceEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,originalRoot:string):Readonly<Record<string,string|undefined>>{
 if(!isAbsolute(originalRoot)||resolve(originalRoot)!==originalRoot)throw Error("Canonical original WASM workspace required");
 return {...environment,SEMIO_WORKSPACE_ROOT:originalRoot};
}

/** 🦀️ Retains real dependencies, toolchain, compiler writer and finite package through selected-mode publication and callback drainage. */
export async function buildRepositoryWasmWebV1(options:RepositoryWasmBuildOptionsV1,ports:BuildRepositoryWasmWebPortsV1={}):Promise<void>{const {CATALOG_LANGUAGES_V1,buildWasmWebV1,checkResourceLeaseControl,prepareCargoWorkspaceInvocation,prepareRepositoryCargoSchedulerV1,readNativeCallerAuthorityV1,repositoryCargoCompilerInputsV1,repositoryCargoNetworkV1,repositoryWasmBuildPolicyV1,repositoryWasmPackageRequestV1,requireIssuedResourceControlInvocationV1,requireNativeStoragePathV1,resolveLanguageV1,resolveRepositoryWasmSourceV1,retryAfterOutOfSpaceV1,runtimeWhichV1,scriptInvocationEnvironment,stageRepositoryArtifacts,wasmCompilerSelectionArgumentsV1,withProducedWasmPackageTaskV1,withRepositoryArtifactDestinationV1,withRepositoryCacheStoreV1,withRepositoryCompilerStoreLaneV1,withRepositoryCompilerStoreV1,repositoryCargoPreparationStorageV1,wasmPackageCargoConsumptionV1}={...WASM_BUILD_PORTS_V1,...ports};
 options=Object.freeze({...options,pkg:Object.freeze({...options.pkg,files:Object.freeze([...options.pkg.files])}),cargoFeatures:Object.freeze([...(options.cargoFeatures??[])])});requireIssuedResourceControlInvocationV1(options.control,options.invocation);const authority=readNativeCallerAuthorityV1(options.invocation.capabilities),workspace=authority.repositoryRoot,mode=authority.original.buildMode,control=options.control,environment=scriptInvocationEnvironment(options.invocation,{...process.env,SEMIO_BUILD_MODE:mode});if(typeof options.consume!=="function")throw Error("Actual WASM consumer required / Tatsächlicher WASM-Empfänger erforderlich");const managed=managedBrowserEngineSourceV1(options.invocation,control,workspace,options.rsDir),source=await resolveRepositoryWasmSourceV1(authority,options.rsDir,options.componentDir,environment,undefined,managed),owner=source.owner,consumption=wasmPackageCargoConsumptionV1(options.producer);options=Object.freeze({...options,rsDir:source.rsDir,componentDir:source.componentDir});
 const configuration=join(source.root,".cargo/config.toml"),selectors:readonly string[]=[];
 const selection=wasmCompilerSelectionArgumentsV1({mode,manifest:join(options.componentDir,"Cargo.toml"),configuration,selectors,threads:options.threads??false,features:options.cargoFeatures??[],noDefaultFeatures:options.noDefaultFeatures??false});
 await withRepositoryCompilerStoreV1(workspace,mode,control,environment,async(store,control)=>{
  const preparation={...repositoryCargoPreparationStorageV1(workspace),directory:requireNativeStoragePathV1(store.root,join(store.buildDirectory,"preparation"))};
  if(source.root===resolve(workspace))await prepareCargoWorkspaceInvocation(preparation,workspace,selection.cargo,options.componentDir,store.environment,control);
  const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],store.environment).language,report=options.report??(line=>process.stderr.write(line+"\n"));
  await retryAfterOutOfSpaceV1({store:store.root,language,report,check:()=>checkResourceLeaseControl(control)},()=>withRepositoryCompilerStoreLaneV1(store,control,{crates:[owner],unitCache:false},async(store,control)=>{
   try{
   const inheritedCompilerEnvironment={...store.environment,...source.snapshot},selected=repositoryWasmBuildPolicyV1(options.rsDir,inheritedCompilerEnvironment,source.root),compilerEnvironment=wasmCompilerWorkspaceEnvironmentV1(inheritedCompilerEnvironment,authority.originalRoot),policy={...selected,workspaceRoot:source.root,mode,sourceOwner:owner,compilerConfiguration:configuration,artifactDirectory:store.captureDirectory,buildDirectory:store.buildDirectory,sourceBoundary:store.sourceBoundary};await store.storage.recheck();
   const postLink=await prepareRepositoryWasmAdmissionV1(options.invocation,control,workspace,store,source.root,policy,{scheduler:prepareRepositoryCargoSchedulerV1,which:runtimeWhichV1});
   await buildWasmWebV1({...options,postLink,reuse:{store:inputStoreV1(workspace)},cargoConfigurationSelectors:selectors,storage:store.storage,environment:compilerEnvironment,control,withCargoInputs:repositoryCargoCompilerInputsV1({workspace,sourceRoot:source.root,invocation:options.invocation,consumption,network:repositoryCargoNetworkV1(options.invocation,workspace),control,storage:store.storage}),consume:capture=>withProducedWasmPackageTaskV1(capture,async package_=>{await withRepositoryCacheStoreV1(workspace,"products",options.invocation,package_.control,async(products,productsPhase)=>{await publishRepositoryWasmPackageV1({workspace,products,phase:productsPhase,invocation:options.invocation,environment,packageOwner:package_.owner,files:package_.files,onPublished:options.onPublished},{repositoryWasmPackageRequestV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts});});await package_.recheck();await options.consume(capture);})},policy);await store.storage.recheck();
   }catch(error){
    checkResourceLeaseControl(control);
    throw error;
   }
  }));
 });
}
