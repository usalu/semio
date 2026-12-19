import {createHash} from "node:crypto";
import {chmod,copyFile,mkdir} from "node:fs/promises";
import {availableParallelism,homedir} from "node:os";
import {join} from "node:path";
import {captureOwnedCommandResultV1,runOwnedCommand} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,scriptInvocationBudget,scriptInvocationEnvironment,scriptResourceProcessEnvironmentV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {compilerAdmissionBudgetV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {AdmissionTempfailErrorV1,retryArtifactCompilerTempfailV1,TempfailFactsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import {privatePoolV1} from "../../../../../📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🎰️jobserver/🟦️.ts";
import {closeCargoInvocationV1} from "../../../../../📚️library/🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts";
import {unitCacheEnvironmentV1} from "../../../../../📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const,chain=policy.chain;

/** 🛟️ Whether a compile refusal is the declared case-capability refusal of the Darwin compiler partition or one of its declared custody-absent refusals (no compiler partition and no lease database was ever provisioned on this host), so the release is built by the native cargo fallback instead; every other failure, every other platform and the switched-off fallback stay failures.
 * @see ./🧬️schema/🔣️.json `Protocol` */
export function nativeFallbackDecisionV1(platform:string,error:unknown,environment:Readonly<Record<string,string|undefined>>,refusals:readonly string[]=[nativeDirectoryProtocolV1().refusals.caseInsensitive,...policy.custodyAbsent]):boolean{
 const message=String((error as Error)?.message??error);
 return platform===policy.platform&&refusals.some(refusal=>message.includes(refusal))&&environment[policy.environment]!==policy.disabledValue;
}

/** 📣️ The bilingual notice that names the fallback before it starts. */
export function nativeFallbackNoticeV1():string{return `${policy.notice.en} / ${policy.notice.de}`;}

/** 📁️ The machine-local, content-keyed build directory below the user cache (never inside the worktree). */
export function nativeFallbackDirectoryV1(home:string,digest:string):string{return join(home,...policy.cacheSegments,digest.slice(0,12));}

/** 🧾️ The cargo arguments of the fallback build of one manifest. */
export function nativeFallbackArgumentsV1(manifest:string):readonly string[]{return [...policy.arguments,manifest];}

/** 🌱️ The process environment of the fallback: the plain compiler without any wrapper and the build directories under the fallback directory. */
export function nativeFallbackEnvironmentV1(base:NodeJS.ProcessEnv,directory:string):NodeJS.ProcessEnv{
 return {...base,...Object.fromEntries(policy.unset.map(key=>[key,""])),...policy.compiler,[policy.targetVariable]:join(directory,"t"),[policy.buildVariable]:join(directory,"b")};
}

/** 🗃️ The machine-local unit cache root of every fallback build: one root for all source digests (a unit key is content addressed and independent of the frozen checkout it was compiled in), so a later attempt of another digest reuses what an earlier one compiled. */
export function nativeFallbackCacheRootV1(home:string):string{return join(home,...chain.cacheSegments);}

/** 🔗️ The environment block that routes every compiler call of the fallback through the unit cache wrapper: the sealed stand-in, the machine-local cache and lane, the fleet remote cache of `workspace` and its offload to idle remote-execution workers (a miss compiles directly with `rustc`). The wrapper is the sealed script of the running repository tooling, never the `repo` binary that this build produces, so there is no bootstrap cycle. Empty when switched off (`SEMIO_REPO_NATIVE_FALLBACK_CHAIN=off`, `SEMIO_UNIT_CACHE=off`) or when no wrapper could be sealed (the build then compiles plain, see {@link nativeFallbackChainRefusalV1}).
 * @see ../../../../../📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts */
export function nativeFallbackChainV1(input:Readonly<{directory:string;home:string;workspace?:string;environment:Readonly<Record<string,string|undefined>>;frame?:Readonly<Record<string,string>>;jobs?:number;wrap?:typeof unitCacheEnvironmentV1}>):Record<string,string>{
 const {environment}=input;
 if(environment[chain.environment]===chain.disabledValue||environment.SEMIO_UNIT_CACHE==="off")return{};
 const block=(input.wrap??unitCacheEnvironmentV1)({cacheRoot:nativeFallbackCacheRootV1(input.home),lane:chain.lane,laneRoot:join(input.directory,...chain.laneSegments),compiler:policy.compiler.RUSTC,focus:[],...input.workspace===undefined?{}:{workspaceRoot:input.workspace},environment,features:{buildScripts:true}});
 return block.RUSTC_WRAPPER?{...block,...input.frame,CARGO_BUILD_JOBS:String(input.jobs??chain.jobs)}:block;
}

/** 🧮️ How many units Cargo keeps in flight: the authored floor, raised to the compile cores of this machine plus the idle worker slots the scheduler counts now (`fleetIdleSlots`, `null` when none answers), at most `jobsMaximum`; Cargo's parallelism follows the fleet's free slots, the wrapper keeps only what must compile here in its local slots.
 * @see ./🧪️tests/🔣️.json `jobs` */
export const nativeFallbackJobsV1=(fleetIdleSlots:number|null,cores:number):number=>Math.min(chain.jobsMaximum,Math.max(chain.jobs,Math.max(1,cores)+(fleetIdleSlots!==null&&fleetIdleSlots>0?fleetIdleSlots:0)));

/** 🎰️ The job-token pool Cargo works from as a client: a named fifo (`fifo:PATH`), never the anonymous pipe Cargo makes itself, because the wrapper hands a pipe to its compiler by descriptor number and a runtime that opened its own descriptors below them cannot (`posix_spawn` fails with `EBADF`); a fifo is reached by path in every process of the build.
 * @see https://www.gnu.org/software/make/manual/html_node/POSIX-Jobserver.html */
export function nativeFallbackJobserverV1(path:string):Record<string,string>{
 return Object.fromEntries(chain.jobserver.variables.map(name=>[name,`${chain.jobserver.flags} --jobserver-auth=fifo:${path}`]));
}

/** 🚫️ The bilingual refusal of a chain that could not be sealed, `undefined` when the chain is on or switched off. */
export function nativeFallbackChainRefusalV1(block:Readonly<Record<string,string>>):string|undefined{return block.SEMIO_UNIT_CACHE==="off"?block.SEMIO_UNIT_CACHE_REFUSAL??`${chain.refusedNotice.en} / ${chain.refusedNotice.de}`:undefined;}

/** 🧮️ What the output lines of one Cargo run say about its failure: whether units only waited too long for local admission (`tempfail`, the wrapper ended them so that Cargo frees its unit locks, see {@link TempfailFactsV1}), how many units Cargo finished, and whether rustc itself printed an error with its source location (`error[E…]:` followed by `--> file:line`, or a failed link): the one fact that no wrapper or cache failure ever produces. */
export class NativeFallbackFactsV1{
 readonly tempfail=new TempfailFactsV1();
 diagnostic=false;
 private error=false;
 line(raw:string):void{
  const text=raw.replace(/\x1b\[[0-9;]*m/gu,"");
  this.tempfail.line(text);
  if(this.error&&/^\s*--> /u.test(text))this.diagnostic=true;
  if(text.trim().startsWith(chain.linkFailure))this.diagnostic=true;
  this.error=new RegExp(policy.causePattern,"u").test(text.trim());
 }
 get finished():number{return this.tempfail.finished;}
}

/** 🔁️ What follows a failed cached build: `tempfail` the units only waited too long for admission (the build runs again with the chain, finished units are kept), `fail` rustc reported an error of the source (it fails the same way with or without the chain, never repeated) or nothing is known, `plain` anything else (a failure of the wrapper chain, which is repeated once with plain rustc). */
export function nativeFallbackVerdictV1(facts:NativeFallbackFactsV1|undefined):"tempfail"|"fail"|"plain"{
 if(facts===undefined||facts.diagnostic)return "fail";
 return facts.tempfail.only?"tempfail":"plain";
}

/** 🔎️ The reason of a failed fallback build: the failure line, the first compiler error of the cargo output on that same line (a worker shows only that line, and a bare exit status hides the cause) and the bounded tail of the output. */
export function nativeFallbackReasonV1(error:unknown):string{
 const line=String((error as Error)?.message??error).slice(0,400),tail=(error as {tail?:unknown})?.tail;
 if(typeof tail!=="string"||tail.length===0)return line;
 const bounded=tail.slice(-policy.tailCharacters),pattern=new RegExp(policy.causePattern,"u"),cause=bounded.split("\n").find(row=>pattern.test(row.trim()))?.trim().slice(0,policy.causeCharacters);
 return `${line}${cause?`: ${cause}`:""}\n${bounded}`;
}

const sha256=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🛠️ Builds the frozen checkout with a native `cargo build --release --locked` through the unit cache chain ({@link nativeFallbackChainV1}: local and fleet remote cache hits, offload of the misses; a build that fails without a compiler diagnostic is repeated once with plain rustc) and copies the named executables, each as its own single-link file, to `destination`; resolves the digest of the exact compiler identity that built them. */
export async function nativeFallbackBuildV1(options:Readonly<{root:string;manifest:string;digest:string;names:readonly string[];destination:string;invocation:ScriptInvocation;control:ResourceLeaseControl;signal?:AbortSignal;say?:(line:string)=>void;home?:string;workspace?:string;frame?:Readonly<Record<string,string>>;pool?:typeof privatePoolV1;fleetSlots?:()=>Promise<number|null>}>):Promise<Readonly<{toolchainIdentity:string;directory:string}>>{
 const {root,manifest,digest,names,destination,invocation,control}=options;
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkResourceLeaseControl(control);
 options.say?.(nativeFallbackNoticeV1());
 const home=options.home??homedir(),directory=nativeFallbackDirectoryV1(home,digest);
 await mkdir(directory,{recursive:true});
 const base=()=>({...scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(invocation,process.env)),...nativeFallbackEnvironmentV1({},directory)});
 const jobs=nativeFallbackJobsV1(await(options.fleetSlots??(async()=>(await import("../../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts")).fleetIdleSlotsV1(process.env)))().catch(()=>null),availableParallelism()),wrapper=nativeFallbackChainV1({directory,home,environment:process.env,jobs,...options.workspace===undefined?{}:{workspace:options.workspace},...options.frame===undefined?{}:{frame:options.frame}}),refusal=nativeFallbackChainRefusalV1(wrapper),pool=!refusal&&wrapper.RUSTC_WRAPPER?(options.pool??privatePoolV1)(jobs-1):undefined,cached=pool!==undefined;
 if(refusal)options.say?.(refusal);else if(cached)options.say?.(`${chain.notice.en} / ${chain.notice.de}`);
 const environment=(chained:boolean)=>({...base(),...chained&&pool?{...wrapper,...nativeFallbackJobserverV1(pool.path)}:{}});
 const closed=closeCargoInvocationV1({root,cwd:root,args:nativeFallbackArgumentsV1(manifest),environment:environment(false),directory:join(directory,"w"),signal:control.signal}),cargoArguments=closed.kind==="closed"?closed.args:nativeFallbackArgumentsV1(manifest);
 if(closed.kind==="closed"||!closed.silent)options.say?.(closed.notice);
 type Failure=Error&Readonly<{facts?:NativeFallbackFactsV1}>;
 const attempt=async(chained:boolean):Promise<void>=>{
  const facts=new NativeFallbackFactsV1();
  try{await runOwnedCommand("cargo",[...cargoArguments],root,"repo:install",scriptInvocationBudget(invocation,compilerAdmissionBudgetV1(control)),{control,env:environment(chained),signal:control.signal,onLine:line=>facts.line(line)});}
  catch(error){finished+=facts.finished;throw Object.assign(error as Error,{facts});}
 };
 let finished=0;
 const chainedBuild=()=>retryArtifactCompilerTempfailV1(async()=>{
  try{await attempt(true);}catch(error){throw nativeFallbackVerdictV1((error as Failure).facts)==="tempfail"?new AdmissionTempfailErrorV1(String((error as Error).message),error):error;}
 },{check:()=>checkResourceLeaseControl(control),signal:control.signal,report:line=>options.say?.(line),progress:()=>finished});
 try{
  try{await(cached?chainedBuild():attempt(false));}catch(error){
   const failure=(error instanceof AdmissionTempfailErrorV1?error.original:error) as Failure;
   if(!cached||control.signal?.aborted||nativeFallbackVerdictV1(failure.facts)!=="plain")throw failure;
   options.say?.(`${chain.retryNotice.en} / ${chain.retryNotice.de}`);checkResourceLeaseControl(control);await attempt(false);
  }
 }catch(error){throw Error(`${policy.refused.en}: ${nativeFallbackReasonV1(error)} / ${policy.refused.de}`,{cause:error});}finally{pool?.release();}
 checkResourceLeaseControl(control);
 const identity=await Promise.all([["rustc","-Vv"],["cargo","-V"]].map(async([program,...args])=>{
  const result=await captureOwnedCommandResultV1(program!,args,root,{control,env:environment(false),output:{maximumBytes:4096,maximumLines:32,overflow:"elide"}});
  if(result.status!==0)throw Error(`${policy.refused.en}: ${program} ${args.join(" ")} / ${policy.refused.de}`);
  return result.stdout;
 }));
 await mkdir(destination,{recursive:true});
 for(const name of names){
  const target=join(destination,name);
  await copyFile(join(directory,"t","release",name),target);
  await chmod(target,0o755);
 }
 return {toolchainIdentity:sha256(identity.join("\n")),directory};
}
