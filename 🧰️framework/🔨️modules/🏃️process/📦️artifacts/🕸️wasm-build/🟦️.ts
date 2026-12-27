import {AdmissionTempfailErrorV1,TempfailFactsV1,recordFinishedUnitsV1} from "../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import{appendCargoProfileConfigurationArgumentsV1}from"../../🏗️build/🎚️mode/⚙️cargo/🟦️.ts";
import {requireIssuedResourceControlV1,scriptResourceProcessEnvironmentV1,withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1} from "../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {checkResourceLeaseControl} from "../../🔒️leases/🟦️.ts";
import {withArtifactDescriptorSlotV1} from "../📤️publication/📥️sources/🟦️.ts";
import {FileObservationErrorV1,observePhysicalFileV1} from "../../../📁️filesystem/🧾️observation/🟦️.ts";
import {concurrentEditV1,ConcurrentEditErrorV1} from "../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {retryWasmSourceProofV1,createWasmCaptureDirectoriesV1} from "./🔁️proof/🟦️.ts";
import sourceSchema from "../📤️publication/📥️sources/🧬️schema/🔣️.json" with {type:"json"};
import cargoSourceSchema from "../🏗️native-build/📥️source/🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
import {lstat} from "node:fs/promises";
import {availableParallelism} from "node:os";
import { progressDeadlinePolicyV1 } from "../../⏱️budget/🟦️.ts";
import { acquireCompilerCapacityLeaseV1, renewableCompilerAdmissionControlV1, requestedCompilerAdmissionControlV1, type CompilerAdmissionControl } from "../../🏗️build/🎟️capacity/🟦️.ts";
import { readBuildMode,buildModePolicy, type BuildMode } from "../../🏗️build/🎚️mode/🟦️.ts";
import { acquireCargoBuildLeaseV1 } from "../🏗️native-build/🔒️lease/🟦️.ts";
import { cargoJobsV1 } from "../🏗️native-build/🎰️jobserver/🟦️.ts";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, realpathSync, writeFileSync } from "node:fs";
import { join, resolve,relative,isAbsolute,dirname } from "node:path";
import { validateJsonSchemaSubset } from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { collectArtifactFiles } from "../🗂️files/🟦️.ts";
import {runOwnedCommand,isOwnedCommandFailureV1} from "../../🎛️owned-execution/🟦️.ts";
import { admitCargoSelectionV1, thinAdmittedCargoSelectionV1, type AdmittedCargoSourceRosterV1, type CargoSourceBoundaryPolicyV1 } from "../🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import {RetainedCargoSourcesV1,type CargoSourceProvenanceV1} from "../🏗️native-build/📥️source/📎️retained/🟦️.ts";
import {publishCargoSourceDriftV1,watchCargoSourceDriftV1} from "../🏗️native-build/📥️source/👁️drift/🟦️.ts";
import{withCargoCompilerInputsV1,type CargoCompilerInputsPortV1}from"../🏗️native-build/📥️inputs/🟦️.ts";
import {withArtifactCompilerAdmissionV1} from "../🏗️native-build/🎟️admission/🏗️artifact/🟦️.ts";
import admissionSchema from "./🧬️schema/admission.json" with {type:"json"};
import {postLinkShimEnvironmentV1} from "../🏗️native-build/🎟️admission/🛠️post-link/🟦️.ts";
import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";
import {keepWasmPackageV1,reuseWasmPackageV1,wasmInputManifestV1,writeWasmPackageManifestV1} from "./♻️reuse/🟦️.ts";
import {createHash} from "node:crypto";
import {cargoJobserverInheritedV1,openCargoJobPoolV1,type CargoJobPoolV1} from "../🏗️native-build/🌱️growth/🟦️.ts";

export type WasmPackWebPkg = {
  name: string;
  version?: string;
  files: readonly string[];
  main: string;
  module: string;
  types: string;
  sideEffects?: string[];
};

/** 🪪️ Identifies canonical mode artifacts from any package projection without relying on its link location. */
export type WasmPackageOwnerV1=Readonly<{version:1;sourceOwner:string;mode:BuildMode}>;

/** 🕸️ Binds the exact source owner, tools, mode, compiler storage and deadline. */
export type WasmBuildPolicyV1 = Readonly<{ version: 1; cwd: string; workspaceRoot: string; sourceBoundary: CargoSourceBoundaryPolicyV1; compilerConfiguration?: string; sourceOwner: string; mode: BuildMode; artifactDirectory: string; buildDirectory: string; leaseDirectory: string; budgetMs: number; packageName: string; searchPath: string; bindgen: Readonly<{ command: string; args: readonly string[] }>; wasmPack: Readonly<{ command: string; args: readonly string[] }> }>;
/** 📦️ Selects one owned browser package publication without discovering repository policy: `rsDir` owns the published package,
 * `componentDir` is the `🧩️component` cdylib crate wasm-bindgen links (a library crate is never a cdylib). */
/** 🛠️ Where the post-link wasm tools (`wasm-bindgen`, `wasm-opt`, `wasm-tools`) take their capacity admission: the memory-admitting `scheduler`, the `historyRoot` that records their measured peaks, the `shimDirectory` that holds the scheduler copies named like the tools and the real executable of every tool the build uses.
 * @see ../🏗️native-build/🎟️admission/🛠️post-link/🟦️.ts */
export type WasmPostLinkAdmissionV1 = Readonly<{ scheduler: string; historyRoot: string; shimDirectory: string; tools: Readonly<Record<string, string>> }>;
export type WasmPackWebBuildOptions = Readonly<{ reuse?:Readonly<{store:string}>; postLink: WasmPostLinkAdmissionV1; storage:NativeStorageReservationV1;consume:(capture:ProducedWasmPackageV1)=>Promise<void>;environment:Readonly<Record<string,string|undefined>>; control: CompilerAdmissionControl;withCargoInputs?:CargoCompilerInputsPortV1; rsDir: string; componentDir: string; logPrefix: string; pkg: WasmPackWebPkg; wasmBaseName: string; threads?: boolean; cargoFeatures?: readonly string[]; noDefaultFeatures?: boolean; cargoConfigurationSelectors: readonly string[]; report?: (line: string) => void }>;
/** 🔌️ Executes an explicitly selected compiler with bounded cancellation; `admit` refuses the exact Cargo selection before it compiles. */
export type WasmBuildExecutionPortV1 = Readonly<{ run: (command: string, args: readonly string[], options: Readonly<{ cwd: string; environment: Readonly<Record<string,string|undefined>>; label: string; signal: AbortSignal;control:CompilerAdmissionControl;compilerBuildDirectory?:string }>) => Promise<void>; admit: (args: readonly string[], options: Readonly<{ cwd: string; environment: Readonly<Record<string,string|undefined>>; policy: WasmBuildPolicyV1; storage:NativeStorageReservationV1;control: CompilerAdmissionControl }>) => Promise<AdmittedCargoSourceRosterV1&Readonly<{cargoWorkspace?:string}>> }>;

/** 📏️ Admits one wasm-bindgen Cargo selection through the one Source admission owner, keyed by the policy's repository root.
 * @see ../🏗️native-build/📥️source/🎟️admission/🟦️.ts */
export async function admitWasmCargoSourcesV1(args: readonly string[], options: Readonly<{ cwd: string; environment: Readonly<Record<string,string|undefined>>; policy: WasmBuildPolicyV1; storage:NativeStorageReservationV1;control: CompilerAdmissionControl }>): Promise<AdmittedCargoSourceRosterV1> {
  if(!options.storage)throw Error("Original enforcing WASM compiler store required");return thinAdmittedCargoSelectionV1(await admitCargoSelectionV1({ workspaceRoot: options.policy.workspaceRoot, cwd: options.cwd, args, environment: options.environment, sourceBoundary: options.policy.sourceBoundary,storage:options.storage }, options.control),options.control);
}
const wasmPolicySchema = JSON.parse(readFileSync(new URL("./🧬️schema/🔣️.json", import.meta.url), "utf8"));
function admitWasmPolicy(value: unknown): WasmBuildPolicyV1 {
  const errors = validateJsonSchemaSubset(wasmPolicySchema, value, wasmPolicySchema, [cargoSourceSchema]);
  if (errors.length) throw Error(`Invalid WASM compiler policy: ${errors.join("; ")}`);
  return value as WasmBuildPolicyV1;
}
/** 📍️ Admits one portable package's declared compiler owner and mode-qualified canonical output. */
export function readWasmPackageOwnerV1(value:unknown):WasmPackageOwnerV1 {
 const errors=validateJsonSchemaSubset(wasmPolicySchema.definitions.PackageOwner,value);
 const owner=value as WasmPackageOwnerV1;
 if(errors.length)throw Error("Invalid WASM package owner");
 return owner;
}

/** 🔐️ Refuses missing compiler policy or a policy belonging to a different source owner. */
export function readWasmBuildPolicyV1(environment: Readonly<Record<string,string|undefined>>, cwd: string): WasmBuildPolicyV1 {
  if (!environment.SEMIO_WASM_BUILD_POLICY) throw Error("Explicit WASM compiler policy required");
  const policy = admitWasmPolicy(JSON.parse(environment.SEMIO_WASM_BUILD_POLICY));
  if (resolve(policy.cwd) !== resolve(cwd)) throw Error("WASM compiler policy belongs to a different owner");
  return policy;
}

/** 📂️ Validates one portable compiler output owner without executing a compiler. */
export function wasmOutputDirectory(rsDir: string, outputDirectory: string): string {
  if (!outputDirectory || /[/\\:*?"<>|\u0000]|[. ]$/u.test(outputDirectory)) throw new Error("WASM outputDirectory must be one portable literal directory name");
  return join(rsDir, outputDirectory);
}

/** 🎚️ Keeps wasm-pack profile flags separate from Cargo's explicit profile selection. */
export function wasmBuildArguments(profile: BuildMode): { pack: string[]; cargo: string[] } {profile=readBuildMode(profile);return{pack:["--profile",profile],cargo:["--profile",profile]};}

export interface WasmCompilerSelectionV1{readonly mode:BuildMode;readonly manifest:string;readonly configuration:string|null;readonly selectors:readonly string[];readonly threads:boolean;readonly features:readonly string[];readonly noDefaultFeatures:boolean}
/** 📐️ Binds both compiler entrypoints to one closed finite selection; this DATA issues no runtime authority. */
export function wasmCompilerSelectionArgumentsV1(value:unknown):Readonly<{cargo:readonly string[];wasmPackCargo:readonly string[]}>{
 if(validateJsonSchemaSubset(wasmPolicySchema.definitions.CompilerSelection,value,wasmPolicySchema).length)throw Error("Closed finite WASM compiler selection required");const row=value as WasmCompilerSelectionV1,flags=[...(row.configuration?["--config",row.configuration]:[]),...(row.noDefaultFeatures?["--no-default-features"]:[]),...row.features.flatMap(value=>["--features",value])],cargo=appendCargoProfileConfigurationArgumentsV1(["build","--locked","--lib","--manifest-path",row.manifest,"--profile",row.mode,"--target","wasm32-unknown-unknown",...(row.threads?["-Z","build-std=std,panic_abort"]:[]),...flags],row.mode,row.selectors),wasmPackCargo=appendCargoProfileConfigurationArgumentsV1(["--locked","--manifest-path",row.manifest,"--target","wasm32-unknown-unknown",...flags],row.mode,row.selectors);return Object.freeze({cargo,wasmPackCargo});
}

/** 💽️ Recognizes only rustc's failed write within the selected lane, never an unrelated diagnostic or path. */
export function wasmLaneFullDiagnosticV1(line:string,lane:string):string|undefined{
 const match=/^error: failed to write to `([^`]+)`: (?:No space left on device \(os error 28\)|Disk quota exceeded \(os error \d+\)|There is not enough space on the disk\. \(os error 112\))$/u.exec(line),path=match?.[1];
 if(!path||!isAbsolute(path)||!isAbsolute(lane))return;
 const part=relative(resolve(lane),resolve(path));return part&&!part.startsWith("..")&&!isAbsolute(part)?resolve(path):undefined;
}
function wasmLaneOwnsFullPathV1(path:string,lane:string):boolean{
 try{
  const root=realpathSync(lane),device=statSync(root).dev;let current=dirname(path);
  for(;;){try{const physical=realpathSync(current),part=relative(root,physical);return (part===""||!part.startsWith("..")&&!isAbsolute(part))&&statSync(physical).dev===device;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return false;const parent=dirname(current);if(parent===current)return false;current=parent;}}
 }catch{return false;}
}
const wasmLaneFullFailuresV1=new WeakSet<object>();
/** 🧾️ A failed compiler child reported a full write in its actual selected lane. */
class WasmCompilerLaneFullV1 extends Error{
 readonly code="ENOSPC";
 readonly path:string;
 constructor(path:string,cause:unknown){super(`WASM compiler lane is full: ${path}`,{cause});this.path=path;this.name="WasmCompilerLaneFullV1";wasmLaneFullFailuresV1.add(this);}
}
/** 🔐️ Accepts only a failure issued by the actual owned compiler command. */
export function isWasmCompilerLaneFullV1(error:unknown):boolean{return typeof error==="object"&&error!==null&&wasmLaneFullFailuresV1.has(error);}
/** 🗣️ Streams compiler diagnostics into the owning process's bounded job log under the original compiler deadline itself: the caller's remaining time is never snapshotted into a fixed child budget, so a renewable progress window keeps renewing for the whole compile. */
export const runWasmBuildCommandV1:WasmBuildExecutionPortV1["run"]=async(command,args,options)=>{
  const control=requestedCompilerAdmissionControlV1(options.control,0);
  const env=scriptResourceProcessEnvironmentV1(control,options.environment),facts=new TempfailFactsV1();
  let full:string|undefined;
  try{
    await runOwnedCommand(command,[...args],options.cwd,options.label,0,{env,control,signal:control.signal,deadline:control,stdout:"stderr",output:wasmPolicySchema.definitions.CompilerOutput.const,onLine:(line,stream)=>{facts.line(line);if(stream==="stderr"&&options.compilerBuildDirectory)full??=wasmLaneFullDiagnosticV1(line,options.compilerBuildDirectory);}});
  }catch(error){
    control.signal.throwIfAborted();
    if(full&&options.compilerBuildDirectory&&isOwnedCommandFailureV1(error)&&error.outcome.status!==0&&error.outcome.signal===null&&wasmLaneOwnsFullPathV1(full,options.compilerBuildDirectory))throw new WasmCompilerLaneFullV1(full,error);
    if(facts.only&&isOwnedCommandFailureV1(error)&&error.outcome.status!==0&&error.outcome.signal===null)throw new AdmissionTempfailErrorV1(error.message,error);
    throw error;
  }finally{recordFinishedUnitsV1(facts.finished);}
};

/** 👁️ Watches the admitted Rust inputs through one owned compiler command and drains it before propagating proven churn.
 * With `retained`, an edit to a file whose admitted body is held is deferred to the post-compile proof instead of cancelling the command.
 * @see ../🏗️native-build/📥️source/📎️retained/🟦️.ts */
export function runWasmCargoCommandV1(run:WasmBuildExecutionPortV1["run"],command:string,args:readonly string[],options:Parameters<WasmBuildExecutionPortV1["run"]>[2],sources:AdmittedCargoSourceRosterV1,retained?:RetainedCargoSourcesV1):Promise<Error|undefined>{
  if(options.signal!==options.control.signal)throw Error("Original WASM compiler signal required");
  const drift=new AbortController();
  return withRequestedIssuedResourceControlV1(options.control,0,async control=>{
    let driftDiagnostic:Promise<void>|undefined;
    const stop=watchCargoSourceDriftV1(sources.inputs,sources.startedMs,mismatch=>{
      if(control.signal.aborted||retained?.defer(mismatch,options.control))return false;
      driftDiagnostic=publishCargoSourceDriftV1(options.control,mismatch);
      drift.abort(concurrentEditV1("input",mismatch.path,"Running WASM Cargo Source differs from admission: "+JSON.stringify(mismatch),"build"));
    });
    const stopOnAbort=()=>{void stop();};
    control.signal.addEventListener("abort",stopOnAbort,{once:true});
    try{
      await run(command,args,{...options,control,signal:control.signal});
      control.signal.throwIfAborted();
    }catch(error){
      control.signal.throwIfAborted();
      if(isWasmCompilerLaneFullV1(error))return error as Error;
      throw error;
    }finally{
      control.signal.removeEventListener("abort",stopOnAbort);
      await stop();
      await driftDiagnostic;
    }
  },drift.signal);
}

/** 🧷️ Keeps the admitted Cargo flags when wasm-pack supplies the subcommand, library selector and profile. */
export function wasmPackBuildArgumentsV1(cargo:readonly string[],mode:BuildMode,outDir:string,wasmBaseName:string):string[]{
  const forwarded:string[]=[];
  for(let index=1;index<cargo.length;index++){
    const argument=cargo[index]!;
    if(argument==="--profile"){index++;continue;}
    if(argument!=="--lib")forwarded.push(argument);
  }
  return ["build","--mode","no-install",...wasmBuildArguments(mode).pack,"--target","web","--out-dir",outDir,"--out-name",wasmBaseName,"--no-pack",...(mode==="prototype"?["--no-opt"]:[]),"--",...forwarded];
}

/** 🎰️ Restricts an existing local or Cargo job count by a positive explicit Cargo ceiling. */
export function wasmCargoParallelismV1(maximum:number,environment:Readonly<Record<string,string|undefined>>):number{
 const raw=environment.CARGO_BUILD_JOBS,value=Number(raw);
 return raw&&/^[0-9]+$/u.test(raw)&&Number.isSafeInteger(value)&&value>0?Math.min(maximum,value):maximum;
}

/** 🔨️`wasm-pack build` for `--target web`, restores `pkg/package.json`, verifies wasm output. */
export async function buildWasmWebV1(opts: WasmPackWebBuildOptions, policy: WasmBuildPolicyV1, port: WasmBuildExecutionPortV1 = { run: runWasmBuildCommandV1, admit: admitWasmCargoSourcesV1 }): Promise<void> {
  if(validateJsonSchemaSubset(admissionSchema,opts.postLink).length)throw Error("WASM compiler memory admission required");
  requireIssuedResourceControlV1(opts.control);requireNativeStorageReservationV1(opts.storage,opts.control);if(opts.storage.allocation.kind!=="compiler-workspace"||typeof opts.consume!=="function")throw Error("Actual compiler store and completed WASM consumer required");policy=admitWasmPolicy(policy);opts=Object.freeze({...opts,pkg:Object.freeze({...opts.pkg,files:Object.freeze([...opts.pkg.files])}),cargoConfigurationSelectors:Object.freeze([...opts.cargoConfigurationSelectors]),cargoFeatures:Object.freeze([...(opts.cargoFeatures??[])])});for(const path of[policy.artifactDirectory,policy.buildDirectory])requireNativeStoragePathV1(opts.storage.backing.root,path);if(relative(policy.workspaceRoot,resolve(opts.rsDir)).replaceAll("\\","/")!==policy.sourceOwner)throw Error("Exact declared WASM source owner required");if(opts.pkg.files.length>sourceSchema.properties.maximumFiles.const||opts.pkg.files.some(name=>validateJsonSchemaSubset(sourceSchema.definitions.SourceName,name).length))throw Error("Finite canonical declared package files required");
  const control = policy.budgetMs === 0 ? requestedCompilerAdmissionControlV1(opts.control, 0) : renewableCompilerAdmissionControlV1(opts.control, progressDeadlinePolicyV1("native-child", 0, opts.environment ?? process.env, { maximumMilliseconds: policy.budgetMs }), 0), signal = control.signal;
  if (resolve(policy.cwd) !== resolve(opts.rsDir)) throw Error("WASM policy belongs to a different owner");
  const { rsDir, componentDir, logPrefix, report, pkg, wasmBaseName, threads = false, cargoFeatures = [], noDefaultFeatures = false } = opts;
  const selection=wasmCompilerSelectionArgumentsV1({mode:policy.mode,manifest:join(componentDir,"Cargo.toml"),configuration:policy.compilerConfiguration??null,selectors:opts.cargoConfigurationSelectors,threads,features:cargoFeatures,noDefaultFeatures});
  let laneFull:Error|undefined;
  await retryWasmSourceProofV1(control,async()=>{
  const captureRoot = policy.artifactDirectory;
  mkdirSync(captureRoot, { recursive: true });
  const {cargoOutput,packageOutput}=createWasmCaptureDirectoriesV1(captureRoot);
  let primaryFailed=false,leased:Awaited<ReturnType<typeof acquireCargoBuildLeaseV1>>|undefined,proof:ConcurrentEditErrorV1|undefined;
  try {
    const pkgDir=packageOutput;
    const profile = buildModePolicy(policy.mode).cargoProfile;
    signal.throwIfAborted();
    const wasmPath = join(pkgDir, `${wasmBaseName}_bg.wasm`);
    const { pack: packProfileArgs } = wasmBuildArguments(profile);
    const profileOutDir = profile;
    const buildEnv:Record<string,string|undefined> = { ...opts.environment, PATH: policy.searchPath, CARGO_TARGET_DIR: cargoOutput, CARGO_BUILD_BUILD_DIR: policy.buildDirectory };
    const buildLabel = threads ? "cargo build (threaded) + wasm-bindgen" : "wasm-pack build";
    report?.(`[${logPrefix}] ${buildLabel} ${packProfileArgs.join(" ")} --target web --out-dir ${pkgDir} --out-name ${wasmBaseName} --no-pack`);
    const t0 = Date.now();
    proof=await withCargoCompilerInputsV1({manifest:join(componentDir,"Cargo.toml"),cwd:componentDir,arguments:selection.cargo,environment:buildEnv,control},opts.withCargoInputs,async actual=>{
    leased=await acquireCargoBuildLeaseV1({directory:policy.leaseDirectory,buildDirectory:policy.buildDirectory,targetDirectory:cargoOutput,args:selection.cargo,signal:actual.control.signal,control:actual.control});
    const produced=await actual.withWriter(async control=>{
    let capacity: Awaited<ReturnType<typeof acquireCompilerCapacityLeaseV1>> | undefined,retained:RetainedCargoSourcesV1|undefined,pool:CargoJobPoolV1|undefined,bodyFailed=false;
    try{
    capacity=await acquireCompilerCapacityLeaseV1({request:{kind:"available",maximumParallelism:wasmCargoParallelismV1(Math.max(1,Math.min(availableParallelism(),4)),actual.environment)},directory:policy.leaseDirectory,control});checkResourceLeaseControl(control);
    const unpooled:Record<string,string|undefined>={...actual.environment,SEMIO_COMPILER_CAPACITY_HELD:"true",SEMIO_COMPILER_PARALLELISM:String(capacity.parallelism)};if(!cargoJobserverInheritedV1(unpooled))pool=await openCargoJobPoolV1({environment:unpooled,granted:cargoJobsV1(capacity.parallelism,unpooled),...report?{report}:{}});const environment:Record<string,string|undefined>=pool?{...pool.environment}:unpooled;
    const sources=await port.admit(actual.arguments,{cwd:componentDir,environment,policy,storage:opts.storage,control});
    const writeManifest=async()=>{const snippets=[...(await collectArtifactFiles(pkgDir,signal)).keys()].filter(name=>name.startsWith("snippets/"));await writeWasmPackageManifestV1(pkgDir,pkg,{version:1,sourceOwner:policy.sourceOwner,mode:policy.mode},snippets);};
    let inputs:Awaited<ReturnType<typeof wasmInputManifestV1>>|undefined;
    if(opts.reuse)try{
      inputs=await wasmInputManifestV1({root:policy.workspaceRoot,sourceOwner:policy.sourceOwner,mode:policy.mode,wasmBaseName,pkg,threads,arguments:actual.arguments,environment,commands:[[policy.wasmPack.command,...policy.wasmPack.args],[policy.bindgen.command,...policy.bindgen.args]],tools:opts.postLink.tools,sources:sources.inputs});
      mkdirSync(pkgDir,{recursive:true});
      const found=await reuseWasmPackageV1(opts.reuse.store,inputs,pkgDir);
      if(found.hit){
       const digest=createHash("sha256"),rows=[...new Map([...sources.inputs].map(row=>[row.path,row.digest]))].sort(([left],[right])=>left<right?-1:left>right?1:0);
       for(const [path,sha256] of rows)digest.update(path+"\0"+sha256+"\n");
       report?.(`[${logPrefix}] reused the stored package of the same inputs ${found.key}`);
       const files=await collectArtifactFiles(pkgDir,signal),sz=(statSync(wasmPath).size/(1024*1024)).toFixed(2);
       return {files,owner:readWasmPackageOwnerV1(JSON.parse(readFileSync(join(pkgDir,"package.json"),"utf8")).semioWasmOwner),sz,provenance:Object.freeze({version:1 as const,files:rows.length,sha256:digest.digest("hex"),proven:found.proven,deferred:Object.freeze([])})};
      }
      report?.(`[${logPrefix}] no stored package for these inputs (${found.why}); building`);
    }catch(error){checkResourceLeaseControl(control);report?.(`[${logPrefix}] no reuse for this package (${String((error as Error)?.message??error)}); building`);rmSync(pkgDir,{recursive:true,force:true});mkdirSync(pkgDir,{recursive:true});}
    retained=await RetainedCargoSourcesV1.admit(sources,{workspace:policy.workspaceRoot,directory:`${cargoOutput}-sources`,storage:opts.storage,control,maxSourceBytes:policy.sourceBoundary.maxSourceBytes});
    const post=opts.postLink,held=retained,withPostLinkAdmission=<T>(body:(environment:Readonly<Record<string,string|undefined>>,control:CompilerAdmissionControl)=>Promise<T>):Promise<T>=>withArtifactCompilerAdmissionV1({scheduler:post.scheduler,environment,parallelism:capacity!.parallelism,profile:policy.mode,target:"wasm32-unknown-unknown",leaseDirectory:policy.leaseDirectory,control,historyRoot:post.historyRoot},(admitted,admittedControl)=>body({...admitted,...postLinkShimEnvironmentV1(post.shimDirectory,post.scheduler,post.tools,admitted)},admittedControl));
    const runAdmittedCargo=(command:string,args:readonly string[])=>withPostLinkAdmission(async(admitted,admittedControl)=>{
      const monitor={cwd:componentDir,environment:admitted,label:logPrefix,signal:admittedControl.signal,control:admittedControl,compilerBuildDirectory:policy.buildDirectory};
      const failure=await runWasmCargoCommandV1(port.run,command,args,monitor,sources,held);checkResourceLeaseControl(admittedControl);return failure;
    });
    if (threads) {
      const crateName = readFileSync(join(componentDir, "Cargo.toml"), "utf8").match(/^name\s*=\s*"([^"]+)"/m)?.[1];
      if (!crateName) {
        throw new Error(`[${logPrefix}] missing package name in ${join(componentDir, "Cargo.toml")}`);
      }
      const cargoWasm = join(cargoOutput, `wasm32-unknown-unknown/${profileOutDir}`, `${crateName.replace(/-/g, "_")}.wasm`);
      const threadedCargoArgs = actual.arguments;
      const full=await runAdmittedCargo("cargo",threadedCargoArgs);if(full)return {laneFull:full};
      if (!existsSync(pkgDir)) mkdirSync(pkgDir, { recursive: true });
      const bindgenArguments=[...policy.bindgen.args, cargoWasm, "--out-dir", pkgDir, "--typescript", "--target", "web", "--out-name", wasmBaseName];
      await withPostLinkAdmission(async(admitted,admittedControl)=>{await port.run(post.scheduler,[policy.bindgen.command,...bindgenArguments],{cwd:componentDir,environment:admitted,label:logPrefix,signal:admittedControl.signal,control:admittedControl});checkResourceLeaseControl(admittedControl);});
    } else {
      const buildArgs=wasmPackBuildArgumentsV1(actual.arguments,profile,pkgDir,wasmBaseName);
      const full=await runAdmittedCargo(policy.wasmPack.command,[...policy.wasmPack.args,...buildArgs]);if(full)return {laneFull:full};
    }
    report?.(`[${logPrefix}] wasm build done in ${((Date.now() - t0) / 1000).toFixed(1)}s`);
    let provenance:CargoSourceProvenanceV1;
    try{provenance=await held.prove([cargoOutput,policy.buildDirectory],t0,control);}catch(error){if(error instanceof ConcurrentEditErrorV1&&error.rank===2)return {proof:error};throw error;}
    report?.(`[${logPrefix}] admitted sources ${provenance.sha256} files=${provenance.files} proven=${provenance.proven} deferred=${provenance.deferred.length}`);

    if (!existsSync(pkgDir)) mkdirSync(pkgDir, { recursive: true });
    await writeManifest();

    if (existsSync(wasmPath)) {
      const sz = (statSync(wasmPath).size / (1024 * 1024)).toFixed(2);
      const files = await collectArtifactFiles(pkgDir, signal);
      if(opts.reuse&&inputs&&!provenance.deferred.length)try{await keepWasmPackageV1(opts.reuse.store,inputs,files,provenance.proven);}catch(error){report?.(`[${logPrefix}] the package was not stored for reuse: ${String((error as Error)?.message??error)}`);}
      return {files,owner:readWasmPackageOwnerV1({version:1,sourceOwner:policy.sourceOwner,mode:policy.mode}),sz,provenance};
    } else {
      throw new Error(`[${logPrefix}] expected wasm output missing: ${wasmPath}`);
    }
    }catch(error){bodyFailed=true;throw error;}finally{
      let failed=false,failure:unknown;for(const cleanup of[async()=>{const held=retained;retained=undefined;await held?.close();},async()=>{const held=pool;pool=undefined;await held?.close();},async()=>{const held=capacity;capacity=undefined;held?.release();}])try{await cleanup();}catch(error){if(!failed){failed=true;failure=error;}}if(!bodyFailed&&failed)throw failure;
    }
    });
    if("laneFull" in produced){laneFull=produced.laneFull;return undefined;}
    if("proof" in produced)return produced.proof;
    await consumeProducedWasmPackageV1(produced.files,produced.owner,{...opts,control:actual.control},()=>undefined,produced.provenance);
    report?.(`[${logPrefix}] owned ${policy.mode}/${wasmBaseName}_bg.wasm consumed (${produced.sz} MiB)`);
    });
  }catch(error){primaryFailed=true;throw error;}finally{
    let failed=false,failure:unknown;for(const cleanup of[async()=>{const held=leased;leased=undefined;try{held?.release();}catch(error){try{await withIssuedResourceOperationV1(opts.control,async()=>{throw error;});}catch{}throw error;}},async()=>rmSync(cargoOutput,{recursive:true,force:true}),async()=>rmSync(packageOutput,{recursive:true,force:true})])try{await cleanup();}catch(error){if(!failed){failed=true;failure=error;}}if(!primaryFailed&&failed)throw failure;
  }
  return proof;
  });
  if(laneFull)throw laneFull;
}



declare const wasmPackageBrand:unique symbol;
export type ProducedWasmPackageV1=Readonly<{readonly[wasmPackageBrand]:true}>;
export interface ProducedWasmPackageViewV1{readonly files:ReadonlyMap<string,string>;readonly owner:WasmPackageOwnerV1;readonly sources:CargoSourceProvenanceV1;readonly control:CompilerAdmissionControl;recheck():Promise<void>}
type PackageScope={live:boolean;accepting:boolean;view:ProducedWasmPackageViewV1;pending:Set<Promise<unknown>>;failures:unknown[]};
const producedPackages=new WeakMap<ProducedWasmPackageV1,PackageScope>();
/** 📥️ Enrolls a task only against an actually issued finite package while its compiler store remains held. */
export function withProducedWasmPackageTaskV1<T>(token:ProducedWasmPackageV1,body:(view:ProducedWasmPackageViewV1)=>Promise<T>):Promise<T>{const scope=producedPackages.get(token);if(!scope)throw Error("Actual paid WASM package required");const admitted=scope.live&&scope.accepting&&typeof body==="function"&&scope.pending.size<sourceSchema.properties.maximumPendingOperations.const,task=withIssuedResourceOperationV1(scope.view.control,async()=>{await Promise.resolve();if(!admitted)throw Error("Live accepted WASM package task required");await scope.view.recheck();const value=await body(Object.freeze({...scope.view,files:new Map(scope.view.files)}));await scope.view.recheck();return value;});if(admitted){scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);scope.failures.push(error);});}return task;}
/** ✅️ Rechecks the actual retained package without exposing a compiler-state path after retirement. */
export function verifyProducedWasmPackageV1(token:ProducedWasmPackageV1):Promise<void>{return withProducedWasmPackageTaskV1(token,async view=>{checkResourceLeaseControl(view.control);await view.recheck();});}
class WasmPackageIdentityErrorV1 extends Error{
 readonly timestampsOnly:boolean;
 constructor(name:string,changes:readonly string[],timestampsOnly:boolean){
  super(`Actual WASM package identity changed: ${JSON.stringify(name)} (${changes.join(", ")||"file type"})`);
  this.timestampsOnly=timestampsOnly;
 }
}
async function readProducedWasmIdentityV1(name:string,path:string,before?:import("node:fs").BigIntStats):Promise<import("node:fs").BigIntStats>{
 const stat=await lstat(path,{bigint:true}).catch((error:NodeJS.ErrnoException)=>{
  if(before&&(error.code==="ENOENT"||error.code==="ENOTDIR"))throw Error(`Actual WASM package identity changed: ${JSON.stringify(name)} (missing)`,{cause:error});
  throw error;
 });
 const fields=["dev","ino","size","mode","mtimeNs","ctimeNs","nlink"] as const;
 const changes=before?fields.filter(field=>stat[field]!==before[field]):[];
 const regular=stat.isFile()&&!stat.isSymbolicLink()&&stat.nlink===1n;
 if(!regular||changes.length){
  if(!before)throw Error(`Finite single-link actual package file required: ${JSON.stringify(name)}`);
  throw new WasmPackageIdentityErrorV1(name,changes,regular&&changes.every(field=>field==="mtimeNs"||field==="ctimeNs"));
 }
 return stat;
}
async function consumeProducedWasmPackageV1(files:ReadonlyMap<string,string>,owner:WasmPackageOwnerV1,options:WasmPackWebBuildOptions,compilerStopped:()=>void,sources:CargoSourceProvenanceV1):Promise<void>{
 const limits=sourceSchema.properties;
 requireIssuedResourceControlV1(options.control);
 requireNativeStorageReservationV1(options.storage,options.control);
 if(!files.size||files.size>limits.maximumFiles.const)throw Error("Finite completed WASM package required");
 const facts=new Map<string,{path:string;sha256:string;byteLength:number;identity:import("node:fs").BigIntStats}>();
 const observe=(path:string,maximum:number)=>withArtifactDescriptorSlotV1(()=>observePhysicalFileV1(path,{maxBytes:maximum,maxWork:Math.ceil(maximum/limits.chunkBytes.const)+16,chunkBytes:limits.chunkBytes.const,cancelled:()=>options.control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(options.control)??Number.MAX_SAFE_INTEGER,onProgress:()=>checkResourceLeaseControl(options.control)}));
 const observeMember=async(name:string,path:string,identity:import("node:fs").BigIntStats,maximum:number)=>{
  const attempt=async()=>{
   checkResourceLeaseControl(options.control);
   await readProducedWasmIdentityV1(name,path,identity);
   const actual=await observe(path,maximum).catch(async error=>{
    if(error instanceof FileObservationErrorV1&&error.code==="changed")await readProducedWasmIdentityV1(name,path,identity);
    throw error;
   });
   await readProducedWasmIdentityV1(name,path,identity);
   return actual;
  };
  try{return await attempt();}catch(error){
   if(!(error instanceof WasmPackageIdentityErrorV1&&error.timestampsOnly)&&!(error instanceof FileObservationErrorV1&&error.code==="changed"))throw error;
  }
  try{return await attempt();}catch(error){
   if(error instanceof FileObservationErrorV1&&error.code==="changed")throw Error(`Actual WASM package changed during file observation: ${JSON.stringify(name)}`,{cause:error});
   throw error;
  }
 };
 let bytes=0;
 for(const[name,path]of files){
  requireNativeStoragePathV1(options.storage.backing.root,path);
  if(validateJsonSchemaSubset(sourceSchema.definitions.SourceName,name).length)throw Error("Canonical actual package file name required");
  const identity=await readProducedWasmIdentityV1(name,path),size=Number(identity.size);
  if(!Number.isSafeInteger(size)||size>limits.maximumBytes.const-bytes)throw Error(`Finite actual package byte extent required: ${JSON.stringify(name)}`);
  bytes+=size;
  const fact=await observeMember(name,path,identity,size);
  facts.set(name,{...fact,identity});
 }
 const recheck=async()=>{
  checkResourceLeaseControl(options.control);
  await options.storage.recheck();
  for(const[name,fact]of facts){
   requireNativeStoragePathV1(options.storage.backing.root,fact.path);
   const actual=await observeMember(name,fact.path,fact.identity,fact.byteLength);
   if(actual.sha256!==fact.sha256||actual.byteLength!==fact.byteLength)throw refuseProcessV1("failed","artifacts.actual-wasm-package-bytes-changed",{detail:JSON.stringify(name)});
  }
 };
 const token=Object.freeze({})as ProducedWasmPackageV1,scope:PackageScope={live:true,accepting:true,view:Object.freeze({files:new Map(files),owner:Object.freeze({...owner}),sources,control:options.control,recheck}),pending:new Set(),failures:[]};producedPackages.set(token,scope);let failed=false,failure:unknown;
 compilerStopped();try{try{await withIssuedResourceOperationV1(options.control,()=>options.consume(token));}catch(error){failed=true;failure=error;}scope.accepting=false;while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(failed)throw failure;if(scope.failures.length)throw scope.failures[0];await recheck();}finally{scope.accepting=false;scope.live=false;}
}
