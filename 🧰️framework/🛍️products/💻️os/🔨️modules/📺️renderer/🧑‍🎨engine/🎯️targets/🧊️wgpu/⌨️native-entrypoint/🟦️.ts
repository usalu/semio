import { readNativeCallerAuthorityV1, withRepositoryExecutablePinV1 } from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { readPlaygroundSessionV1 } from "../../../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts";
import { createIssuedResourceControlV1, createRequestedIssuedResourceControlV1, requireIssuedResourceControlInvocationV1, requireIssuedResourceControlRefinementV1, type ScriptInvocation } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createAssetHttpServerV1 } from "../../../../../../../../🔨️modules/🖼️assets/📦️packages/🟦️typescript/🔍️resolver/🧭️dispatch/🟦️.ts";
import { PLAYGROUND_ASSET_PROVIDERS_V1 } from "../../../../../🔌️plugin/📇️registry/🎮️playground/🖼️assets/🧩️composition/🟦️.ts";
import { playgroundNativeHostArtifactV1 } from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";
import { compilerAdmissionBudgetV1, scriptCompilerAdmissionControlV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { once } from "node:events";
import nativeLaunchDeclaration from "./🎟️launch/🔣️.json" with { type: "json" };
import { nativeLaunchEnvironmentV1, readNativeLaunchDeclarationV1, selectNativeLaunchDeclarationV1 } from "./🎟️launch/🟦️.ts";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { Server } from "node:http";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { withNativeRendererBinaryV1 } from "../🏗️compiler/🦀️native/📜️script.ts";
import { nativeRuntimeDirectory, withNativeRuntimeV1 } from "./📦️modules/🟦️.ts";
import type { NativeRuntimeManifestV1 } from "./📦️modules/📋️contract/🟦️.ts";

const registryPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
export function nativeRunnerEnvironment(source: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
  return Object.fromEntries(Object.entries(source).filter(([key]) => {
    const normalized = key.toUpperCase();
    return !["S_USER", "VITE_S_USER", "S_HUB_URL", "SEMIO_NATIVE_GENERATION_FD"].includes(normalized) && !/TOKEN|SESSION|CREDENTIAL|BEARER|CAPABILITY|AUTHORIZATION|COOKIE/.test(normalized);
  }).concat([["SEMIO_DIRECT_CHILD_BENIGN", "preserved"]]));
}
/** 🪢️ Lends the pinned native command to an owner that retains its own protected child authority. */
export type NativeOwnedLaunchV1=(binary:string,args:readonly string[],environment:NodeJS.ProcessEnv,cwd:string,control:ResourceLeaseControl,mountedPlugins:readonly string[],generationBootstrap?:string)=>Promise<void>;
export async function runNativeBinary(executable:string,args:readonly string[],environment:NodeJS.ProcessEnv,cwd:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,launch?:NativeOwnedLaunchV1,mountedPlugins:readonly string[]=[],generationBootstrap?:string):Promise<void>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);const capturedArgs=Object.freeze([...args]),capturedEnvironment=Object.freeze({...environment});const execute=async(binary:string,control:ResourceLeaseControl)=>{requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlRefinementV1(phaseControl,control);if(launch){await launch(binary,capturedArgs,nativeRunnerEnvironment(capturedEnvironment),cwd,control,mountedPlugins,generationBootstrap);}else{const budget=compilerAdmissionBudgetV1(control),env=nativeRunnerEnvironment(capturedEnvironment);if(generationBootstrap!==undefined)env.SEMIO_NATIVE_GENERATION_FD="3";await runOwnedCommand(binary,[...capturedArgs],cwd,"native:execution",budget,{env,control,signal:control.signal,...generationBootstrap===undefined?{}:{auxiliaryInput:{version:1,text:generationBootstrap}},onProgress:async()=>{checkResourceLeaseControl(control);await control.publish({resource:"native:execution",mode:"shared",elapsedMs:0});checkResourceLeaseControl(control);await control.yieldContinuation();checkResourceLeaseControl(control);}});}checkResourceLeaseControl(control);};
 if(isAbsolute(executable))return withRepositoryExecutablePinV1({workspace:readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot,invocation,phaseControl,source:executable},execute);if(launch)throw Error("Protected Native launch requires an absolute pinned executable");return execute(executable,phaseControl);
}
export async function runNativeSession(executable: string, args: readonly string[], environment: NodeJS.ProcessEnv, cwd:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,startAssets?: () => Server,launch?:NativeOwnedLaunchV1,mountedPlugins:readonly string[]=[],generationBootstrap?:string): Promise<void> {
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);const signal=phaseControl.signal;
  const server=startAssets?.();let failed=false;
  try {
    if(server&&!server.listening){const stop=new AbortController(),remaining=checkResourceLeaseControl(phaseControl),timer=remaining===null?undefined:setTimeout(()=>stop.abort(Error("Native asset readiness phase exhausted")),remaining);try{await once(server,"listening",{signal:AbortSignal.any([signal,stop.signal])});checkResourceLeaseControl(phaseControl);}finally{if(timer)clearTimeout(timer);}}
    const address = server?.address();
    if (server && (!address || typeof address === "string")) throw new Error("Native asset server needs a TCP address");
    const env = { ...environment, ...(address && typeof address !== "string" ? { SEMIO_ASSET_BASE_URL: `http://127.0.0.1:${address.port}` } : {}) };
    await runNativeBinary(executable,args,env,cwd,invocation,phaseControl,launch,mountedPlugins,generationBootstrap);
  }catch(error){failed=true;throw error;}finally{
    const failures:unknown[]=[];if(server){try{server.closeAllConnections();}catch(error){failures.push(error);}try{await new Promise<void>((accept,refuse)=>server.close(error=>error?refuse(error):accept()));}catch(error){failures.push(error);}}if(!failed&&failures.length)throw failures[0];
  }
}
const DRAW_RASTER_PROOF_FLAG = "--draw-authored-raster";

/** 🖼️ Delegates the exact verified Draw runtime digest for an explicitly requested native proof. */
export function nativeDrawRosterProofPin(requested: boolean, variant: string, profile: "prototype" | "release", runtime: NativeRuntimeManifestV1): string | undefined {
  if (!requested) return undefined;
  if (variant !== "draw" || runtime.variant !== variant || runtime.profile !== profile) throw Error("Native raster proof requires the held Draw runtime for this profile");
  const draw = runtime.modules.filter(row => row.pluginId === "draw");
  if (draw.length !== 1 || !/^[0-9a-f]{64}$/.test(draw[0]!.wasmSha256)) throw Error("Native raster proof requires one exact Draw component digest");
  return draw[0]!.wasmSha256;
}

const BOOT_AXIS_FLAGS = ["--app", "--role", "--mode", "--example", "--brand", "--hub", "--user", "--data-dir", "--document-selection-json"] as const;
function selection(args: string[]): { variant: string; profile: "prototype" | "release"; axes: string[]; smoke: boolean; drawRasterProof: boolean } {
  const [variant, profile, ...rest] = args;
  if(!variant||variant.length>64||!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(variant)||!(profile==="prototype"||profile==="release"))throw new Error("Exact Native variant and mode required");
  const axes: string[] = [];
  let smoke = false;
  let drawRasterProof = false;
  for (let index = 0; index < rest.length; index++) {
    const flag = rest[index]!;
    if (flag === "--smoke") { smoke = true; continue; }
    if (flag === DRAW_RASTER_PROOF_FLAG) {
      if (drawRasterProof || variant !== "draw") throw Error("Native Draw raster proof requires one explicit Draw selection");
      drawRasterProof = true;
      continue;
    }
    if (!(BOOT_AXIS_FLAGS as readonly string[]).includes(flag) || rest[index + 1] === undefined) throw new Error(`Native runtime accepts a variant, profile, optional --smoke or ${DRAW_RASTER_PROOF_FLAG} and ${BOOT_AXIS_FLAGS.join("/")} value pairs`);
    axes.push(flag, rest[++index]!);
  }
  return { variant, profile, axes, smoke, drawRasterProof };
}

/** 🏃️ Runs the `RunScript` command under the caller's roots and invocation. */
export async function runRunScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, args: string[],ownedLaunch?:NativeOwnedLaunchV1): Promise<void> {
  const {variant,profile,axes,smoke,drawRasterProof}=selection(args),repo=context.repoRoot;if(profile!==readNativeCallerAuthorityV1(context.invocation.capabilities).original.buildMode)throw new Error("Native run must match actual Original mode");
  const {projection}=await readPlaygroundSessionV1(repo,context.invocation,variant);
  const bootControl=scriptCompilerAdmissionControlV1(context.invocation,"browser:session-reader",0);
  await withNativeRuntimeV1(repo,context.invocation,variant,bootControl,async(runtime,manifest,runtimeControl)=>{
  const catalog=projection.playgrounds;
  const row = catalog.find((entry: { variant: string }) => entry.variant === variant);
  if (!row) throw new Error(`Unknown native playground: ${variant}`);
  const phase = createRequestedIssuedResourceControlV1(runtimeControl,0,context.invocation.control.signal);
  const overrides = new Set(axes.filter((_, index) => index % 2 === 0));
  const command = ["--plugin",variant,...axes,...(row.app && !overrides.has("--app") ? ["--app",row.app] : []),...(row.brand && !overrides.has("--brand") ? ["--brand",row.brand] : []),...(smoke ? ["--smoke"] : [])];
  const declaration = selectNativeLaunchDeclarationV1(readNativeLaunchDeclarationV1(nativeLaunchDeclaration),row.nativeLaunchPolicy,path=>readFileSync(join(repo,path),"utf8"));
  const rasterPin = nativeDrawRosterProofPin(drawRasterProof,variant,profile,manifest);
  const environment = nativeLaunchEnvironmentV1(context.invocation,{...process.env,SEMIO_PLUGIN:variant,SEMIO_RENDERER:"wgpu",SEMIO_BUILD_MODE:profile,SEMIO_PLUGIN_MODULES:runtime,SEMIO_RUNTIME_ASSETS:repo,...(rasterPin === undefined ? {} : { SEMIO_DRAW_AUTHORED_RASTER_SHA256: rasterPin })},declaration,Date.now());
  const assetDeclarations = row.assets.map(({ app: _app, ...declaration }) => declaration);
  const assets = assetDeclarations.length ? () => createAssetHttpServerV1(repo,0,assetDeclarations,PLAYGROUND_ASSET_PROVIDERS_V1) : undefined;
  const readModules=async(brokerControl:ResourceLeaseControl)=>{
    const {session,projection}=await readPlaygroundSessionV1(repo,context.invocation,variant,brokerControl);
    const entries=new Map(projection.entries.map(entry=>[entry.pluginId,entry]));
    return session.plugins.map(plugin=>{
      const entry=entries.get(plugin.pluginId);
      if(!entry)throw Error("Missing Native component declaration: "+plugin.pluginId);
      return {pluginId:entry.pluginId,cratePath:entry.cratePath,consumes:plugin.consumes};
    });
  };
  const launch = async (binary: string, control: ResourceLeaseControl, abiDigest?: string) => {
    const execute=(bootstrap?:string)=>runNativeSession(binary,command,environment,repo,context.invocation,control,assets,ownedLaunch,Object.freeze(manifest.modules.map(row=>row.pluginId)),bootstrap);
    if(!abiDigest)return execute();
    const { withNativeGenerationBrokerV1 } = await import("./📦️modules/🎫️generation/🟦️.ts");
    return withNativeGenerationBrokerV1(repo,context.invocation,readModules,control,abiDigest,bootstrap=>execute(bootstrap));
  };
  const binary = playgroundNativeHostArtifactV1(repo,row.nativeHost,profile);
  if(binary){if(!existsSync(binary))throw Error("Missing native host artifact: "+binary);return launch(binary,phase);}
  return withNativeRendererBinaryV1(resolve(context.root,"../📦️packages/🦀️rust"),profile,repo,context.invocation,phase,launch);
  });
}

/** 🏃️ Runs the `McpScript` command under the caller's roots and invocation. */
export async function runMcpScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, [variant,profile,transport,...args]:string[]): Promise<void> {
  if(!variant||(profile!=="prototype"&&profile!=="release")||(transport!=="stdio"&&transport!=="http"))throw new Error("MCP owner selection requires a variant, exact profile and transport");
  const catalog=JSON.parse(readFileSync(join(context.repoRoot,registryPath,"🤖️generated/🎠️playgrounds.json"),"utf8"));
  const row=catalog.find((entry:{variant:string})=>entry.variant===variant);
  if(!row?.mcpHost)throw new Error(`Playground does not declare an MCP producer: ${variant}`);
  const binary=playgroundNativeHostArtifactV1(context.repoRoot,row.mcpHost,profile as "prototype"|"release");
  if(!binary || !existsSync(binary))throw new Error("Missing MCP owner artifact");
  const controller=new AbortController(),cancel=()=>controller.abort();
  const phaseControl=createIssuedResourceControlV1(context.invocation,"native:mcp",0,controller.signal);
  process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
  try {await withRepositoryExecutablePinV1({workspace:context.repoRoot,invocation:context.invocation,phaseControl,source:binary},async(executable,actualControl)=>{await runOwnedCommand(executable,[transport,...args],context.repoRoot,"native:mcp",0,{deadline:actualControl,env:process.env,signal:actualControl.signal});checkResourceLeaseControl(actualControl);});}
  finally {process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
}

/** 🏃️ Runs the `ScaleScript` command under the caller's roots and invocation. */
export async function runScaleScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, [profile, ...args]:string[]): Promise<void> {
  const phaseControl=createIssuedResourceControlV1(context.invocation,"native:scale",0);
  if(profile!=="prototype"&&profile!=="release")throw new Error("Exact Native scale mode required");nativeRuntimeDirectory(context.repoRoot,"scale",profile);
  if (!args.length || args.length % 2 !== 0 || args.some((value, index) => index % 2 === 0 && !["--scale", "--scale-wasm", "--shards", "--report"].includes(value))) throw new Error("Native scale accepts --scale, --scale-wasm, --shards and --report value pairs");
  for (const flag of ["--scale", "--scale-wasm", "--report"]) if (args.filter(value => value === flag).length !== 1) throw new Error(`Native scale requires exactly one ${flag}`);
  const report=args[args.indexOf("--report")+1];if(!report)throw new Error("Finite scale report required");mkdirSync(dirname(resolve(context.repoRoot,report)),{recursive:true});
  const control = createRequestedIssuedResourceControlV1(phaseControl,0,context.invocation.control.signal);
  const environment = nativeLaunchEnvironmentV1(context.invocation,process.env,readNativeLaunchDeclarationV1(nativeLaunchDeclaration),Date.now());
  await withNativeRendererBinaryV1(resolve(context.root,"../📦️packages/🦀️rust"),profile,context.repoRoot,context.invocation,control,
    (binary,phase)=>runNativeBinary(binary,args,environment,context.repoRoot,context.invocation,phase));
}

