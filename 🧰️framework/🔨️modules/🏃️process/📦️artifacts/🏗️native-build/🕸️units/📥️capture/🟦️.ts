import {withIssuedResourceOperationV1,scriptResourceProcessEnvironmentV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {readCargoObjectStreamV1} from "../../⚙️configuration/📥️capture/🟦️.ts";
import{rustCompilerExecutionEnvironmentV1}from"../📦️package/🌱️environment/🟦️.ts";
import {readCargoCompilerConfigurationV1} from "./../../⚙️configuration/🎟️admission/🟦️.ts";
import projectionPolicy from "./🔣️policy.json" with {type:"json"};
import cargoInvocationSchema from "../../../../🏗️build/🎚️mode/⚙️cargo/🧬️schema/🔣️.json" with {type:"json"};
import projectionSchema from "./🧬️schema/📋️projection.json" with {type:"json"};
import {createHash} from "node:crypto";
import {cargoGrantLineageV1,writeCargoUnitsHintV1} from "../../../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {dirname,join} from "node:path";
import {readdir,open,lstat} from "node:fs/promises";
import {captureOwnedCommandV1,runOwnedCommand,OwnedCommandFailure} from "../../../../🎛️owned-execution/🟦️.ts";
import {checkResourceLeaseControl,requireMaterializedPathV1,type ResourceLeaseControl} from "../../../../🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import {rustCfgMatchesV1} from "../../📥️source/🟦️.ts";
import {readCargoCompilationGraphV1,type CargoCompilationGraphV1} from "../🟦️.ts";
import {closeCargoPlanningV1,ensureCargoLockCurrentV1,cargoLockStaleFailureV1,type CargoClosedPlanningV1} from "../../../../🦀️cargo-workspace/🟦️.ts";
import {concurrentEditV1,type ConcurrentEditErrorV1} from "../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {cargoPlanKeyV1,cargoToolIdentityV1,type CargoPlanMemoV1} from "./🧠️memo/🟦️.ts";
import {cargoResolverLockPathV1,cargoResolverLockViewV1,recheckCargoResolverLockV1,type CargoResolverLockV1} from "../../🎯️recipe/🔒️resolver-lock/🟦️.ts";
import planningOutputSchema from "./🧬️schema/📬️output.json" with {type:"json"};
import {cargoPlanningWardenCancelsV1} from "../../🧯️warden-retry/🟦️.ts";
import {HostWardenCancelledErrorV1,readHostWardenCancelsSinceV1,wardenProcessStartV1} from "../../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
/** 📏️ Bounds one complete Cargo planning capture: the resolved metadata of the whole root workspace exceeds 16 MiB. */
const planningLimits=planningOutputSchema.definitions.Limits.const;
export const cargoPlanningOutputBytesV1=planningLimits.maximumBytes;
export interface CargoCompilerPlanningRequestV1 {readonly workspaceRoot:string;readonly cwd:string;readonly program:string;readonly prefix:readonly string[];readonly args:readonly string[];readonly environment:Readonly<Record<string,string|undefined>>;readonly maximumOutputBytes:number;readonly resolverLock?:CargoResolverLockV1;readonly lockCustody?:Readonly<{leaseDirectory:string;receiptWorkspace:string;immutable:boolean}>;readonly closing?:CargoClosedPlanningV1;readonly purpose?:"authored-inspect"}
export interface CargoCompilerPlanningPortV1 {cfg(program:string,target:string|null,environment:Readonly<Record<string,string|undefined>>,cwd:string,control:ResourceLeaseControl):Promise<readonly string[]>;sourceInputs(manifest:string,control:ResourceLeaseControl):Promise<{path:string;digest:string;bytes:number}[]>;compiler(environment:Readonly<Record<string,string|undefined>>,cwd:string,control:ResourceLeaseControl):Promise<{program:string;digest:string;hostTriple:string;cargoProgram:string}>;capture(program:string,args:readonly string[],cwd:string,environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl,maximumBytes:number):Promise<unknown>;readonly plans?:CargoPlanMemoV1}

/** 🗃️ Keeps the actual child outcome and cause beside its bounded planning diagnostic. */
class CargoPlanningFailureV1 extends OwnedCommandFailure {
 override readonly cause:OwnedCommandFailure;
 constructor(original:OwnedCommandFailure,diagnostic:Uint8Array){
  super("cargo:planning-capture",original.outcome);
  this.cause=original;
  this.message=original.message+"\n"+new TextDecoder().decode(diagnostic);
 }
}

type CargoPlanningCaptureV1=Readonly<{value:Record<string,unknown>}>|Readonly<{failure:OwnedCommandFailure|HostWardenCancelledErrorV1}>;

/** 🧵️ Reads finite planning data through the real owned runner and the same Original custody. */
async function captureCargoPlanningObjectV1(program:string,args:readonly string[],cwd:string,environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl,maximumBytes:number):Promise<Record<string,unknown>>{
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<1||maximumBytes>planningLimits.maximumBytes)throw Error("Closed Cargo planning output bound required");
 const result=await withIssuedResourceOperationV1<CargoPlanningCaptureV1>(control,async()=>{
  let controlRefused=false;
  const started=performance.now(),check=()=>{try{return checkResourceLeaseControl(control);}catch(error){controlRefused=true;throw error;}},publish=async()=>{try{check();await control.publish({resource:"cargo:planning-capture",mode:"shared",elapsedMs:Math.max(0,Math.floor(performance.now()-started))});await control.yieldContinuation();check();}catch(error){controlRefused=true;throw error;}};
  await publish();
  const childEnvironment=scriptResourceProcessEnvironmentV1(control,environment),remaining=check();
  if(remaining!==null&&remaining<1)throw Error("Original Cargo planning deadline exhausted");
  let diagnostic=new Uint8Array(0),value:Record<string,unknown>|undefined,child:Readonly<{pid:number;start:string}>|undefined;const startedMs=Date.now();
  try{value=await readCargoObjectStreamV1(async accept=>{
   await runOwnedCommand(program,[...args],cwd,"cargo:planning-capture",remaining===null?0:Math.floor(remaining),{env:childEnvironment,control,signal:control.signal,stdout:"ignore",onSpawn:pid=>{child={pid,start:wardenProcessStartV1(pid)};},output:{maximumBytes,maximumLines:planningLimits.maximumLines},outputConsumer:(bytes,stream)=>{
    check();
    if(stream==="stderr"){const kept=bytes.subarray(Math.max(0,bytes.length-planningLimits.diagnosticMaximumBytes)),previous=Math.min(diagnostic.length,planningLimits.diagnosticMaximumBytes-kept.length),next=new Uint8Array(previous+kept.length);next.set(diagnostic.subarray(diagnostic.length-previous));next.set(kept,previous);diagnostic=next;}
    accept(bytes,stream);
   },onProgress:publish});
   await publish();
  });}catch(error){if(!controlRefused&&!control.signal.aborted&&error instanceof OwnedCommandFailure){const cancels=cargoPlanningWardenCancelsV1(child,startedMs,error.outcome.signal,false,readHostWardenCancelsSinceV1(startedMs));if(cancels.length)return{failure:new HostWardenCancelledErrorV1(cancels)};return{failure:diagnostic.length?new CargoPlanningFailureV1(error,diagnostic):error};}throw error;}
  if(value===undefined)throw Error("One complete original Cargo planning response required");
  return{value};
 });
 if("failure"in result)throw result.failure;
 return result.value;
}

/** 📬️ Captures complete bounded Cargo data under the unchanged original child control. */
export function actualCargoCompilerPlanningPortV1(options:Readonly<{digests?:FileDigestMemoV1;plans?:CargoPlanMemoV1}>={}):CargoCompilerPlanningPortV1{return{...(options.plans?{plans:options.plans}:{}),async cfg(program,target,environment,cwd,control){const text=await captureOwnedCommandV1(program,["--print","cfg",...(target?["--target",target]:[])],cwd,{env:rustCompilerExecutionEnvironmentV1(environment),control,output:{maximumBytes:1048576,maximumLines:65536}});return text.trim().split("\n").map(value=>value.replace(/=(".*")$/u,(_,quoted)=>"="+JSON.parse(quoted)));},async sourceInputs(manifest,control){let files=0;return foreignSourceInventoryV1(dirname(manifest),options.digests,{check:()=>checkResourceLeaseControl(control),tick:async()=>{if(++files%64===0){await control.publish({resource:"cargo:foreign-source",mode:"shared",elapsedMs:0});await control.yieldContinuation();}}});},async compiler(environment,cwd,control){const program=(await captureOwnedCommandV1("rustup",["which","rustc"],cwd,{env:environment,control})).trim(),file=await open(requireMaterializedPathV1(program),"r"),hash=createHash("sha256"),buffer=Buffer.alloc(65536);try{for(;;){checkResourceLeaseControl(control);const part=await file.read(buffer,0,buffer.length,null);if(!part.bytesRead)break;hash.update(buffer.subarray(0,part.bytesRead));}}finally{await file.close();}const version=await captureOwnedCommandV1(program,["-vV"],cwd,{env:rustCompilerExecutionEnvironmentV1(environment),control}),hostTriple=version.match(/^host: (.+)$/mu)?.[1];if(!hostTriple)throw Error("Original compiler host triple required");const cargoProgram=environment.CARGO??(await captureOwnedCommandV1("rustup",["which","cargo"],cwd,{env:environment,control})).trim();if(!cargoProgram)throw Error("Original actual Cargo compiler environment required");return{program,digest:hash.digest("hex"),hostTriple,cargoProgram};},async capture(program,args,cwd,environment,control,maximumBytes){return captureCargoPlanningObjectV1(program,args,cwd,environment,control,maximumBytes);}};}
/** 🧭️ Projects Cargo run to its exact binary build without forwarding runtime arguments into planning. */
export function projectCargoCompilerPlanningArgumentsV1(args:readonly string[],metadata:unknown):string[]{
 const limits=cargoInvocationSchema.definitions.Protocol.const,reason=validateJsonSchemaSubset(projectionSchema,projectionPolicy).length?"policy":!args.length?"empty":args.length>limits.maximumInvocationArguments?"count":args.some(arg=>typeof arg!=="string")?"type":args.some(arg=>Buffer.byteLength(arg)>limits.maximumArgumentBytes)?"length":args.some(arg=>arg.includes("\0"))?"nul":Buffer.byteLength(JSON.stringify(args))>limits.maximumSerializedBytes?"bytes":undefined;
 if(reason){const maximum=args.reduce((max,arg)=>typeof arg==="string"?Math.max(max,arg.length):max,0);throw Error(`Closed compiler planning projection required: reason=${reason} count=${args.length} maxLength=${maximum}`);}
 if(args[0]!==projectionPolicy.execution)return[...args];
 const boundary=args.indexOf("--"),selected=boundary<0?[...args]:args.slice(0,boundary);selected[0]=projectionPolicy.planning;
 if(selected.some(arg=>arg==="--bin"||arg.startsWith("--bin=")||arg==="--example"||arg.startsWith("--example=")))return selected;
 const facts=metadata as {packages?:{id:string;name:string;default_run?:string|null;targets:{name:string;kind:string[]}[]}[];resolve?:{root?:string|null};workspace_default_members?:string[]};
 if(!facts||typeof facts!=="object"||!Array.isArray(facts.packages)||facts.packages.length>65536)throw Error("Actual Cargo default binary metadata required");
 const packages:string[]=[];for(let index=1;index<selected.length;index++){const arg=selected[index]!;if(arg==="-p"||arg==="--package"){const name=selected[++index];if(!name)throw Error("Actual Cargo package selector required");packages.push(name);}else if(arg.startsWith("--package="))packages.push(arg.slice(10));else if(arg.startsWith("-p")&&arg.length>2)packages.push(arg.slice(2));}
 const owners=packages.length?facts.packages.filter(row=>packages.includes(row.name)):facts.resolve?.root?facts.packages.filter(row=>row.id===facts.resolve!.root):facts.packages.filter(row=>facts.workspace_default_members?.includes(row.id));
 if(owners.length!==1||packages.length>1)throw Error("Cargo run planning requires one actual selected package");
 const owner=owners[0]!;if(!Array.isArray(owner.targets))throw Error("Actual Cargo binary targets required");const binaries=owner.targets.filter(target=>Array.isArray(target.kind)&&target.kind.includes("bin")),binary=owner.default_run?binaries.find(target=>target.name===owner.default_run):binaries.length===1?binaries[0]:undefined;
 if(!binary||typeof binary.name!=="string"||!/^[A-Za-z0-9_-]+$/u.test(binary.name))throw Error("Cargo run default binary is ambiguous or unsupported");
 return[...selected,"--bin",binary.name];
}

/** 🗂️ The no-follow stamp of one file: device, inode, size, mtime and ctime. */
export type FileStampV1=Readonly<{dev:string;ino:string;size:string;mtimeNs:string;ctimeNs:string}>;
/** 📚️ Remembers file digests across invocations by stamp; the memo alone decides which stamps are too young to trust. @see ../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📖️admission/📚️foreign/🟦️.ts */
export interface FileDigestMemoV1 {open(directory:string,startedMs:number):Readonly<{recall(path:string,stamp:FileStampV1):string|undefined;remember(path:string,stamp:FileStampV1,digest:string):void;close():void}>}
const stampOfV1=(row:import("node:fs").BigIntStats):FileStampV1=>Object.freeze({dev:String(row.dev),ino:String(row.ino),size:String(row.size),mtimeNs:String(row.mtimeNs),ctimeNs:String(row.ctimeNs)});
/** 🧾️ Inventories every file of one foreign crate directory with its sha-256 and size: a file whose stamp the memo knows is not read, a file that changed while it was hashed is not remembered, a symlink refuses the walk. */
export async function foreignSourceInventoryV1(root:string,memo:FileDigestMemoV1|undefined,hooks:Readonly<{check():void;tick():Promise<void>}>,now:()=>number=Date.now):Promise<{path:string;digest:string;bytes:number}[]>{
 const book=memo?.open(root,now()),result:{path:string;digest:string;bytes:number}[]=[];
 try{
  const walk=async(directory:string):Promise<void>=>{hooks.check();for(const row of await readdir(requireMaterializedPathV1(directory),{withFileTypes:true})){
   if([".git","target","node_modules","dist","🗑️generated"].includes(row.name))continue;
   const path=requireMaterializedPathV1(join(directory,row.name));
   if(row.isSymbolicLink())throw Error("Foreign Cargo Source symlink cannot qualify immutable input");
   if(row.isDirectory()){await walk(path);continue;}
   if(!row.isFile())continue;
   const before=stampOfV1(await lstat(path,{bigint:true}));let digest=book?.recall(path,before),bytes=Number(before.size);
   if(digest===undefined){const file=await open(path,"r"),hash=createHash("sha256"),buffer=Buffer.alloc(65536);bytes=0;try{for(;;){hooks.check();const part=await file.read(buffer,0,buffer.length,null);if(!part.bytesRead)break;hash.update(buffer.subarray(0,part.bytesRead));bytes+=part.bytesRead;}}finally{await file.close();}digest=hash.digest("hex");const after=stampOfV1(await lstat(path,{bigint:true}));if(after.ino===before.ino&&after.size===before.size&&after.mtimeNs===before.mtimeNs&&after.ctimeNs===before.ctimeNs)book?.remember(path,before,digest);}
   result.push({path,digest,bytes});if(result.length>65536)throw Error("Foreign Cargo Source input inventory limit exceeded");await hooks.tick();
  }};
  await walk(root);
 }finally{book?.close();}
 return result.sort((left,right)=>left.path.localeCompare(right.path));
}

/** 🕸️ The compilation graph alone of {@link captureCargoCompilationPlanV1}. */
export async function captureCargoCompilationGraphV1(request:CargoCompilerPlanningRequestV1,control:ResourceLeaseControl,port:CargoCompilerPlanningPortV1):Promise<CargoCompilationGraphV1>{return(await captureCargoCompilationPlanV1(request,control,port)).graph;}
/** ⏺️ Plans the exact selected Cargo invocation without dispatching its compiler or test bodies, and returns the resolved `cargo metadata` it planned from beside the graph, so a later step need not ask Cargo again. */
export async function captureCargoCompilationPlanV1(request:CargoCompilerPlanningRequestV1,control:ResourceLeaseControl,port:CargoCompilerPlanningPortV1):Promise<Readonly<{graph:CargoCompilationGraphV1;metadata:unknown}>>{
 checkResourceLeaseControl(control);if(!request.program||!Number.isSafeInteger(request.maximumOutputBytes)||request.maximumOutputBytes<1||!["build","rustc","check","run","clippy","test","bench","doc"].includes(request.args[0]??""))throw Error("Closed original Cargo planning request required");
 const boundary=request.args.indexOf("--"),compile=boundary<0?[...request.args]:request.args.slice(0,boundary),metadata=["metadata","--format-version=1","--locked","--offline"];
 for(let index=1;index<compile.length;index++){const arg=compile[index]!;if(["--manifest-path","--features","--config"].includes(arg)){const value=compile[++index];if(!value)throw Error("Missing original Cargo planning selector");metadata.push(arg,value);}else if(["--all-features","--no-default-features"].includes(arg)||/^--(?:manifest-path|features|config)=/u.test(arg))metadata.push(arg);}
 
 const configArgs=["-Zunstable-options","config","get","--format=json"];for(let index=1;index<compile.length;index++)if(compile[index]==="--config"){const value=compile[++index];if(!value)throw Error("Missing exact Cargo configuration override");configArgs.push("--config",value);}else if(compile[index]?.startsWith("--config="))configArgs.push(compile[index]!);const configuration=await port.capture(request.program,[...request.prefix,...configArgs],request.cwd,request.environment,control,request.maximumOutputBytes),configurationDigest=createHash("sha256").update(JSON.stringify(configuration)).digest("hex"),configurationObject=configuration as Record<string,any>;if(!configurationObject||typeof configurationObject!=="object"||Array.isArray(configurationObject))throw Error("Complete effective Cargo configuration required");if(configurationObject.host||configurationObject.unstable?.["host-config"]||configurationObject.unstable?.["target-applies-to-host"])throw Error("Effective Cargo host configuration adapter unavailable");readCargoCompilerConfigurationV1(JSON.stringify(configurationObject));
 const ownedLock=request.resolverLock,effectiveLock=configurationObject.resolver?.["lockfile-path"],authored=request.purpose==="authored-inspect";if(authored&&(!request.lockCustody?.immutable||ownedLock||request.closing||request.environment.CARGO_NET_OFFLINE!=="true"))throw Error("Immutable offline authored inspection required");
 if(ownedLock){
  const selected=cargoResolverLockViewV1(ownedLock,control);
  if(join(request.workspaceRoot,"Cargo.lock")!==selected.source||cargoResolverLockPathV1(request.args)!==selected.path||effectiveLock!==selected.path)throw Error("Exact owned Cargo resolver lock was not selected");
  await recheckCargoResolverLockV1(ownedLock,control);
 }else if(effectiveLock!==undefined)throw Error("Cargo resolver lock selection belongs to original compiler admission");
 const lock=(force:boolean)=>ensureCargoLockCurrentV1({workspaceRoot:request.workspaceRoot,cwd:request.cwd,program:request.program,prefix:request.prefix,args:request.args,environment:request.environment,control,force,lockCustody:request.lockCustody}),closed=ownedLock||authored?undefined:request.closing??closeCargoPlanningV1({root:request.workspaceRoot,cwd:request.cwd,args:request.args,environment:request.environment,signal:control.signal});let closing=closed;const captured=async(args:readonly string[]):Promise<unknown>=>{const swapped=closing?.arguments(args);const value=await port.capture(request.program,[...request.prefix,...swapped??args],request.cwd,request.environment,control,request.maximumOutputBytes);return swapped?closing!.value(value):value;},locked=async<T>(run:()=>Promise<T>):Promise<T>=>{try{return await run();}catch(error){if(ownedLock&&cargoLockStaleFailureV1(error))throw cargoOwnedLockStaleEditV1(error,cargoResolverLockViewV1(ownedLock,control).source);if(ownedLock||authored||!cargoLockStaleFailureV1(error))throw error;closing=undefined;if(await lock(true)==="absent")throw error;return run();}};if(!ownedLock&&!authored&&!closing)await lock(false);
 const startedMs=Date.now(),early=port.plans?await port.compiler(request.environment,request.cwd,control):undefined,planKey=early&&!ownedLock&&!authored?cargoPlanKeyV1({program:request.program,prefix:request.prefix,args:request.args,cwd:request.cwd,workspaceRoot:request.workspaceRoot,configurationDigest,compiler:early,cargo:await cargoToolIdentityV1(early.cargoProgram),environment:request.environment}):undefined,recalled=planKey?await port.plans!.recall(planKey,control):undefined;
 const packageFacts=recalled?recalled.metadata:await locked(()=>captured(metadata));compile.splice(0,compile.length,...projectCargoCompilerPlanningArgumentsV1(request.args,packageFacts));const planningBoundary=compile.indexOf("--"),forwarded=planningBoundary<0?[]:compile.splice(planningBoundary);if(!compile.includes("--locked"))compile.push("--locked");if(!compile.includes("--offline"))compile.push("--offline");if(!compile.includes("--unit-graph"))compile.push("--unit-graph");compile.push("-Zunstable-options",...forwarded);checkResourceLeaseControl(control);await control.publish({resource:"cargo:unit-metadata",mode:"shared",elapsedMs:0});await control.yieldContinuation();checkResourceLeaseControl(control);
 const units=recalled?recalled.units:await locked(()=>captured(lockedCargoArgumentsV1(compile)));checkResourceLeaseControl(control);if(planKey&&!recalled)await port.plans!.remember(planKey,{metadata:packageFacts,units},startedMs,control);checkResourceLeaseControl(control);await control.publish({resource:"cargo:unit-graph",mode:"shared",elapsedMs:0});await control.yieldContinuation();checkResourceLeaseControl(control);const graph=readCargoCompilationGraphV1(units,packageFacts,request.workspaceRoot);if(!authored)writeCargoUnitsHintV1(hostCapacityDirectoryV1(request.environment),cargoGrantLineageV1(request.args),graph.units.length);const compiler=early??await port.compiler(request.environment,request.cwd,control),observed=new Map<string,CargoCompilationGraphV1["units"][number]["sourceInputs"]>(),baselines=new Map<string,readonly string[]>();for(const unit of graph.units){const{cargoProgram,...identity}=compiler;unit.compiler=identity;const owner=(packageFacts as any).packages.find((row:any)=>row.id===unit.packageId);if(!owner)throw Error("Actual Cargo environment owner required");unit.compilerEnvironment={...cargoPackageCompileEnvironmentV1(owner,unit.name,graph.roots.includes(unit.id),cargoProgram),...Object.fromEntries(["PATH","SystemRoot","WINDIR","PATHEXT","RUSTUP_HOME","RUSTC_BOOTSTRAP","RUST_MIN_STACK","SEMIO_BUILD_MODE"].map(name=>[name,request.environment[name]??null]))};unit.configurationDigest=configurationDigest;const cfgKey=unit.platform??compiler.hostTriple;let baseline=baselines.get(cfgKey);if(!baseline){baseline=await port.cfg(compiler.program,unit.platform,request.environment,request.cwd,control);baselines.set(cfgKey,baseline);}const explicitTarget=compile.some(arg=>arg==="--target"||arg.startsWith("--target="));unit.compilerFlags=explicitTarget&&unit.roles.length===1&&unit.roles[0]==="host"?[]:cargoEffectiveRustFlagsV1(configurationObject,request.environment,unit.platform??compiler.hostTriple,baseline);if(boundary>=0&&compile[0]==="rustc"&&graph.roots.includes(unit.id))unit.compilerFlags.push(...request.args.slice(boundary+1));if(unit.provenance.kind!=="workspace"){let inputs=observed.get(unit.packageId);if(!inputs){inputs=await port.sourceInputs(unit.manifest,control);observed.set(unit.packageId,inputs);}unit.sourceInputs=inputs;}}checkResourceLeaseControl(control);if(validateJsonSchemaSubset(schema,graph).length)throw refuseNativeBuildV1("failed","units.original-complete-cargo-compiler-evidence-refused");return Object.freeze({graph,metadata:packageFacts});
}

/** 🔁️ Classifies a stale failure of the private resolver lock copy as a concurrent edit of the shared manifests, so the build retry re-settles the lock and copies it again from one fresh snapshot. */
export function cargoOwnedLockStaleEditV1(error:unknown,source:string):ConcurrentEditErrorV1{return concurrentEditV1("input",source,"Cargo manifests changed after the pinned Cargo.lock was settled: "+(error instanceof Error?error.message:String(error)).split("\n")[0],"build");}

/** 🎯️ Selects Cargo's effective flag precedence from actual merged configuration and compiler predicates. */
export function cargoEffectiveRustFlagsV1(configuration:Readonly<Record<string,any>>,environment:Readonly<Record<string,string|undefined>>,target:string|null,cfg:readonly string[]):string[]{
 const flags=(value:unknown):string[]=>{if(value===undefined)return[];if(typeof value==="string")return value.trim()?value.trim().split(/\s+/u):[];if(!Array.isArray(value)||!value.every(flag=>typeof flag==="string"))throw refuseNativeBuildV1("invalid","units.closed-effective-cargo-rustflags-required");return[...value];};
 if(environment.CARGO_ENCODED_RUSTFLAGS!==undefined)return environment.CARGO_ENCODED_RUSTFLAGS?environment.CARGO_ENCODED_RUSTFLAGS.split("\x1f"):[];if(environment.RUSTFLAGS!==undefined)return flags(environment.RUSTFLAGS);const matched:{name:string;flags:string[]}[]=[];for(const[name,row]of Object.entries(configuration.target??{})){if(!row||typeof row!=="object"||Array.isArray(row))throw refuseNativeBuildV1("invalid","units.closed-cargo-target-flag-configuration-required");if(name===target||name.startsWith("cfg(")&&name.endsWith(")")&&rustCfgMatchesV1(name.slice(4,-1),cfg))if((row as Record<string,unknown>).rustflags!==undefined)matched.push({name,flags:flags((row as Record<string,unknown>).rustflags)});}if(matched.length>1)throw refuseNativeBuildV1("failed","units.multiple-matching-cargo-rustflag-target-order-requires");return matched.length?matched[0]!.flags:flags(configuration.build?.rustflags);
}

import {cargoPackageCompileEnvironmentV1} from "../📦️package/🌱️environment/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";
import{lockedCargoArgumentsV1}from"../../../../🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts";
