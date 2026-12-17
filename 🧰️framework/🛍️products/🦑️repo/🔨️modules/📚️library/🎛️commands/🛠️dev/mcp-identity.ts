import {createHash} from "node:crypto";
import {createReadStream,existsSync} from "node:fs";
import {basename,dirname,isAbsolute,resolve} from "node:path";
import {runToolV1} from "../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {cargoFingerprintInWorkerV1} from "../../🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts";
import {cargoEnvironmentStampV1,cargoRuntimeInputsV1} from "../../🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import {mcpBuildChildEnvironmentV1} from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts";
import {mcpPreparationKeyV1} from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/flight.ts";
import producerSchema from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧬️schema/🔣️.json" with {type:"json"};

/** 🌿️ Keeps declared compiler inputs and omits per-caller plans, relays and grant state. */
export function mcpPreparationEnvironmentV1(environment:NodeJS.ProcessEnv):readonly (readonly [string,string])[]|undefined{
 const clean=mcpBuildChildEnvironmentV1(environment),runtime=cargoRuntimeInputsV1(clean);
 if(runtime===undefined)return undefined;
 const rows=new Map(cargoEnvironmentStampV1(clean,runtime));
 for(const name of ["CARGO_TARGET_DIR","CARGO_BUILD_TARGET_DIR"])if(!runtime.has(name))rows.delete(name);
 for(const name of ["PATH","RUSTUP_HOME","CARGO_HOME","RUSTC","RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","SEMIO_TOOL_RUSTUP","SEMIO_TOOL_CARGO","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY","SEMIO_BUILD_TOOL","SEMIO_BUILD_MODE","SEMIO_CARGO_RUNTIME_INPUTS","SEMIO_UNIT_CACHE_TOOLCHAIN","SEMIO_SOURCE_SNAPSHOT","SEMIO_SEALED_DOOR_DIGEST","SEMIO_SEALED_PARTITION_DIGEST"])if(clean[name]!==undefined)rows.set(name,clean[name]!);
 return [...rows].sort(([a],[b])=>a<b?-1:a>b?1:0);
}

/** 🛠️ Identifies the managed compiler selected for this checkout. */
export async function mcpToolchainIdentityV1(root:string,environment:NodeJS.ProcessEnv,signal:AbortSignal):Promise<string|undefined>{
  const options={root,cwd:root,env:environment,signal,heavy:false,capture:true,check:true} as const;
  const path=(await runToolV1("rustup",["which","rustc"],options)).stdout.trim();
  if(!isAbsolute(path))return undefined;
  const toolchain=basename(dirname(dirname(path)));
  const version=(await runToolV1("rustup",["run",toolchain,"rustc","-vV"],options)).stdout.trim();
  if(!version)return undefined;
  const hash=createHash("sha256");
  for await(const bytes of createReadStream(path,{signal}))hash.update(bytes);
  return JSON.stringify([path,version,hash.digest("hex"),process.platform,process.arch,process.execPath]);
}

/** 🧬️ Fingerprints the admitted Cargo closure and the actual managed Rust compiler; unknown inputs disable sharing. */
export async function mcpPreparationIdentityV1(root:string,mode:string,environment:NodeJS.ProcessEnv,signal:AbortSignal):Promise<string|undefined>{
 const producer=producerSchema.definitions.Producer.const,manifest=resolve(root,producer.manifest);
 if(!["prototype","release"].includes(mode)||["RUSTC","RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC"].some(name=>environment[name])||producer.prerequisites.some(row=>row.produces.some(file=>!existsSync(resolve(root,file)))))return undefined;
 try{
  const toolchain=await mcpToolchainIdentityV1(root,environment,signal);
  if(toolchain===undefined)return undefined;
  const args=["cargo","--store=shared","--configuration="+mode,"--","build","--manifest-path",manifest,"--package",producer.package,"--bin",producer.binary];
  signal.throwIfAborted();
  const inputs=mcpPreparationEnvironmentV1(environment);
  if(inputs===undefined)return undefined;
  const source=await cargoFingerprintInWorkerV1(root,root,args,Object.fromEntries(inputs),signal);
  if(!/^[a-f0-9]{64}$/u.test(source))return undefined;
  return mcpPreparationKeyV1(resolve(root),manifest,mode,source,JSON.stringify([toolchain,producer]),inputs);
 }catch(error){signal.throwIfAborted();return undefined;}
}

