import {createHash} from "node:crypto";
import {chmod,copyFile,mkdir} from "node:fs/promises";
import {homedir} from "node:os";
import {join} from "node:path";
import {captureOwnedCommandResultV1,runOwnedCommand} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,scriptInvocationBudget,scriptInvocationEnvironment,scriptResourceProcessEnvironmentV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {compilerAdmissionBudgetV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const;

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

/** 🔎️ The reason of a failed fallback build: the failure line, the first compiler error of the cargo output on that same line (a worker shows only that line, and a bare exit status hides the cause) and the bounded tail of the output. */
export function nativeFallbackReasonV1(error:unknown):string{
 const line=String((error as Error)?.message??error).slice(0,400),tail=(error as {tail?:unknown})?.tail;
 if(typeof tail!=="string"||tail.length===0)return line;
 const bounded=tail.slice(-policy.tailCharacters),pattern=new RegExp(policy.causePattern,"u"),cause=bounded.split("\n").find(row=>pattern.test(row.trim()))?.trim().slice(0,policy.causeCharacters);
 return `${line}${cause?`: ${cause}`:""}\n${bounded}`;
}

const sha256=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🛠️ Builds the frozen checkout with a native `cargo build --release --locked` and copies the named executables, each as its own single-link file, to `destination`; resolves the digest of the exact compiler identity that built them. */
export async function nativeFallbackBuildV1(options:Readonly<{root:string;manifest:string;digest:string;names:readonly string[];destination:string;invocation:ScriptInvocation;control:ResourceLeaseControl;signal?:AbortSignal;say?:(line:string)=>void;home?:string}>):Promise<Readonly<{toolchainIdentity:string;directory:string}>>{
 const {root,manifest,digest,names,destination,invocation,control}=options;
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkResourceLeaseControl(control);
 options.say?.(nativeFallbackNoticeV1());
 const directory=nativeFallbackDirectoryV1(options.home??homedir(),digest);
 await mkdir(directory,{recursive:true});
 const environment=()=>({...scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(invocation,process.env)),...nativeFallbackEnvironmentV1({},directory)});
 try{
  await runOwnedCommand("cargo",[...nativeFallbackArgumentsV1(manifest)],root,"repo:install",scriptInvocationBudget(invocation,compilerAdmissionBudgetV1(control)),{control,env:environment(),signal:control.signal});
 }catch(error){throw Error(`${policy.refused.en}: ${nativeFallbackReasonV1(error)} / ${policy.refused.de}`,{cause:error});}
 checkResourceLeaseControl(control);
 const identity=await Promise.all([["rustc","-Vv"],["cargo","-V"]].map(async([program,...args])=>{
  const result=await captureOwnedCommandResultV1(program!,args,root,{control,env:environment(),output:{maximumBytes:4096,maximumLines:32,overflow:"elide"}});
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
