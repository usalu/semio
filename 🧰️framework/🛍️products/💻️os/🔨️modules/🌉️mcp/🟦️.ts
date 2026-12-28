import {createMcpTemporaryOwnerV1} from "./📦️binary/🧹️temporary/🟦️.ts";
import {mcpPublishedExecutableV1,readMcpModelHeadStampV1,type McpModelHeadV1} from "./📡️stdio/📦️component-models/🔖️head/🟦️.ts";
import {publicationAdmissionErrorV1} from "./📡️stdio/🩺️publication-error/🟦️.ts";
import { MCP_BINARY_NAME, MCP_BINARY_TARGET, MCP_STDIO_BUILD_MODE_V1, mcpBinaryFreshness, requireMcpBinary, resolveMcpBinaryPath, stageMcpBinaryAsync } from "./📦️binary/🟦️.ts";
import {mcpStagingTargetV1} from "./📦️binary/🎯️staging/🟦️.ts";
import { createMcpServingCapacityV1, withMcpPreparationCapacityV1 } from "./📡️stdio/🎟️capacity/serving.ts";
import type { ScriptServiceCapacityV1 } from "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {type WarmMcpFrame} from "./📡️stdio/🚪️gateway/🟦️.ts";
export {takeWarmMcpPreludeV1} from "./📡️stdio/🚪️gateway/🟦️.ts";
import {type MissingMcpModelV1} from "./📡️stdio/📦️component-models/🕳️missing/🟦️.ts";
import {createMcpCatalogRefreshV1,createMcpCatalogStageGateV1} from "./📡️stdio/📦️component-models/⏳️catalog-stage/🟦️.ts";
import {MCP_MANIFEST_REL} from "./📡️stdio/🏗️staging/🟦️.ts";
import {readNativeCatalogV1} from "../🔌️plugin/📇️registry/📥️runtime/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../📦️packages/🟦️typescript/🧬️schema/🟦️.ts";
import {decodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
import {parseActionPrepareInput,parseInferenceRunInput,parseInferenceSubmitInput} from "./🧬️schema/🟦️.ts";
export {buildMcpArtifactV1,prepareMcpGeneratedSourcesV1,withPreparedMcpArtifactSourcesV1,MCP_MANIFEST_REL} from "./📡️stdio/🏗️staging/🟦️.ts";
import {requireHeldMcpCheckoutV1,type HeldMcpCheckoutV1} from "./📡️stdio/🏗️staging/mcp-checkout.ts";
import type {resolveHeldMcpModelRequestV1} from "./📡️stdio/📦️component-models/🚀️child/📜️contract/🛂️selection.ts";
export {withHeldMcpCheckoutV1,requireHeldMcpCheckoutV1,type HeldMcpCheckoutV1} from "./📡️stdio/🏗️staging/mcp-checkout.ts";
import{mcpJsonPathV1,mcpJsonArrayV1}from"./📡️stdio/🎫️session/📋️data/🟦️.ts";
import{withMcpClientSessionV1,type McpClientSessionV1}from"./📡️stdio/🎫️session/🟦️.ts";
export{withMcpClientSessionV1}from"./📡️stdio/🎫️session/🟦️.ts";
export type{McpClientSessionV1}from"./📡️stdio/🎫️session/🟦️.ts";
import{createRequestedIssuedResourceControlV1,withHandledScriptInvocationSignalV1,withScriptInvocationCapacityReadyV1,type ScriptInvocation}from"../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {PublishedCargoExecutableV1,PublishedCargoExecutableReceiptV1} from "@semio-tech/process/cargo-test";
import{type ResourceLeaseControl}from"../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{mcpComponentModelClosureV1,type McpRegistryRowV1}from"./📡️stdio/📦️component-models/🧩️closure/🟦️.ts";
import{readFile}from"node:fs/promises";
/** 🌉️ TypeScript surface of the `🌉️mcp` module (packet `P5-conformance-tests`) — the pieces the
 * conformance test suite under `📦️packages/🟦️typescript` shares: where the real `semio-os-mcp`
 * stdio binary lives, a minimal raw newline-delimited JSON-RPC client for the modern era the
 * installed `@modelcontextprotocol/sdk` (1.30.0, legacy-only — `📓️design-decisions.md` D1) cannot
 * speak, and a JSON Schema 2020-12 validator wrapper. Never touches the Rust crate directly — this
 * module only ever crosses the process boundary over real stdio, exactly like a real IDE client.
 */

import { type ChildProcessByStdio, spawn } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { accessSync, constants as fsConstants, readdirSync, readFileSync, statSync, lstatSync, watch } from "node:fs";
import { basename, dirname, isAbsolute, join, posix, relative, resolve, sep, win32 } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as delay } from "node:timers/promises";
import { isDeepStrictEqual } from "node:util";
import { serveWarmMcpGateway } from "./📡️stdio/🚪️gateway/🟦️.ts";
import componentModelsPolicy from "./📡️stdio/📦️component-models/🔣️.json" with { type: "json" };
import warmGatewayPolicy from "./📡️stdio/🚪️gateway/🧬️schema/🔣️.json" with { type: "json" };
import type { Readable, Writable } from "node:stream";

/** 🏛️ The authored embedding policy of the host driver (finite wake, drive and operation currency plus the root turn limits) that `semio-os-mcp` requires through `--host-driver-policy`; schema: `🔌️plugin/🖥️host/🔔️wake/📃️policy/🧬️schema`. */
const MCP_COMPONENT_MODELS_ENV = componentModelsPolicy.definitions.Protocol.const.environment;

/** 🧩️ The companion models a requested plugin's guest needs to evaluate headless (its consumed contributions, for example every flow extension), read from the generated registry beside the catalog; an unreadable registry is no companions. */
async function mcpModelCompanionsV1(catalogRoot:string|undefined,pluginId:string,strict=false):Promise<readonly McpRegistryRowV1[]>{
 if(!catalogRoot){if(strict)throw Error("Selected catalog registry required");return[];}
 try{const rows=JSON.parse(await readFile(join(catalogRoot,"🔌️plugins.json"),"utf8")) as McpRegistryRowV1[],closure=mcpComponentModelClosureV1(rows,pluginId);if(strict&&!closure.length)throw Error("Selected catalog registry owner required");return closure;}catch(error){if(strict)throw error;return[];}
}

export const MCP_HOST_DRIVER_POLICY_PATH = join(import.meta.dirname, "🎚️config", "🏛️host-driver-policy.json");

/** 💡️ Declares cleanup currency for each separately authorized inference operation. */
export const MCP_HOST_OPERATION_POLICY_PATH = join(import.meta.dirname, "🎚️config", "💡️host-operation-policy.json");

/** 🧷️ Applies declared host and inference policies once, preserving caller paths. */
export function withMcpHostDriverPolicy(args: readonly string[]): string[] {
  const configured = args.includes("--host-driver-policy") ? [...args] : [...args, "--host-driver-policy", MCP_HOST_DRIVER_POLICY_PATH];
  return configured.includes("--operation-policy") ? configured : [...configured, "--operation-policy", MCP_HOST_OPERATION_POLICY_PATH];
}

/** 📇️ Takes the one explicit `--catalog <root>` off a launch argument list: the plugin catalog publication (`🦀️catalog.json` + `🔌️plugins.json`) the gateway compiles its capabilities from. The binary infers none from the repository (without it the catalog holds only the gateway's own tools), so the composition names it; `SEMIO_PLUGIN_CATALOG` in the caller's environment is the same input and `--catalog` wins. */
export function takeMcpPluginCatalog(args: readonly string[], repoRoot: string): { readonly args: string[]; readonly env: NodeJS.ProcessEnv; readonly target?: string } {
  const buildAt = args.indexOf("--catalog-target");
  const target = buildAt < 0 ? undefined : args[buildAt + 1];
  if (buildAt >= 0 && (!target || !/^@[a-z0-9-]+\/[a-z0-9-]+:[a-z0-9-]+$/u.test(target) || args.indexOf("--catalog-target", buildAt + 1) >= 0)) throw Error("--catalog-target takes exactly one owning build target");
  args = buildAt < 0 ? args : [...args.slice(0, buildAt), ...args.slice(buildAt + 2)];
  const at = args.indexOf("--catalog");
  if (at < 0) { if (target) throw Error("--catalog-target requires --catalog"); return { args: [...args], env: {} }; }
  const value = args[at + 1];
  if (!value || value.startsWith("-") || args.indexOf("--catalog", at + 1) >= 0) throw new Error("--catalog takes exactly one plugin catalog root");
  return { args: [...args.slice(0, at), ...args.slice(at + 2)], env: { SEMIO_PLUGIN_CATALOG: resolve(repoRoot, value) }, ...(target ? {target} : {}) };
}

/** 🔥️ Whether `initialize` can be answered by the real server immediately: an explicit override, or a staged binary whose sources are unchanged. */
export function mcpBinaryIsStaged(repoRoot: string, env: NodeJS.ProcessEnv = process.env, platform: NodeJS.Platform = process.platform): boolean {
  return Boolean(env.SEMIO_OS_MCP_BIN) || mcpBinaryFreshness(resolveMcpBinaryPath(repoRoot, env, platform), platform).fresh;
}

/** ⏹️ Stops publication preparation on cancellation without retaining a pending waiter. */
export function waitForMcpPublicationV1(binary: string | Promise<string>, signal: AbortSignal): Promise<string> {
 return new Promise((resolve,reject) => {
  const abort = () => {signal.removeEventListener("abort",abort);reject(signal.reason);};
  if (signal.aborted) return abort();
  signal.addEventListener("abort",abort,{once:true});
  void Promise.resolve(binary).then(value => {signal.removeEventListener("abort",abort);resolve(value);},error => {signal.removeEventListener("abort",abort);reject(error);});
 });
}

/** 🚪️ Serves `semio-os-mcp stdio …` for a client whose binary is missing or stale: the handshake is answered at once, staging runs in the background, and the real server takes over through `list_changed` notifications — so a cold build never lands inside the client's connect timeout. */
export function serveWarmMcpStdio(repoRoot: string, extra: readonly string[], env: NodeJS.ProcessEnv = process.env, platform: NodeJS.Platform = process.platform, binary: string | Promise<string> = resolveMcpBinaryPath(repoRoot, env, platform), catalogTarget?: string, stage: (target: string, progress: (line: string) => void, signal: AbortSignal) => Promise<number> = (target, progress, signal) => stageMcpBinaryAsync(repoRoot, progress, signal, target), onStop?: () => void): Promise<number> {
  let selected: string;
  return serveWarmMcpGateway({ stage: async (progress, signal) => { selected = await waitForMcpPublicationV1(binary, signal); signal.throwIfAborted(); const status = env.SEMIO_OS_MCP_BIN || mcpBinaryFreshness(selected, platform).fresh ? 0 : await stage(MCP_BINARY_TARGET, progress, signal); return status || (catalogTarget ? await stage(catalogTarget, progress, signal) : 0); }, command: () => { if (!statSync(selected).isFile()) throw Error("Published MCP executable required"); if (platform !== "win32") accessSync(selected, fsConstants.X_OK); return selected; }, args: withMcpHostDriverPolicy(["stdio", ...extra]), cwd: repoRoot, env, input: process.stdin, output: process.stdout, onStop });
}

/** 🔭️ What a launch can observe about a previously published server: whether a usable catalog publication exists, a fingerprint of the executable plus catalog publication (`🦀️catalog.json`, `🔌️plugins.json`), and a private copy of the executable the old server runs from while the refresh replaces the publication (`discard` removes every copy). */
export type McpPublicationProbeV1 = Readonly<{
  complete?: (binary: string) => boolean;
  watch?: (binary: string, changed: () => void, signal: AbortSignal) => void;
  publication?: typeof warmGatewayPolicy.definitions.Publication.const;
  usable: () => boolean; fingerprint: (binary: string) => string; snapshot: (binary: string) => string; snapshotVerified?: (binary:string,receipt:PublishedCargoExecutableReceiptV1,signal:AbortSignal)=>Promise<string>; discard: () => void; select?: (binary:string)=>void; begin?: (binary:string)=>object|undefined; claimReceipt?: (token:object|undefined)=>PublishedCargoExecutableReceiptV1|undefined; spawned?: (token:object|undefined,pid:number|undefined)=>void; settled?: (token:object|undefined)=>void }>;

/** 🔭️ Probes the executable and the `SEMIO_PLUGIN_CATALOG` publication named by `env`: the executable is compared by size, modification time and inode, the small catalog files by content hash. */
export function createMcpPublicationProbeV1(env: NodeJS.ProcessEnv = process.env, observation = warmGatewayPolicy.definitions.Publication.const as Readonly<{ marker: string; debounceMilliseconds: number; fallbackMilliseconds: number }>): McpPublicationProbeV1 {
  const files = (): string[] => env.SEMIO_PLUGIN_CATALOG ? ["🦀️catalog.json", "🔌️plugins.json"].map(name => join(env.SEMIO_PLUGIN_CATALOG!, name)) : [];
  const stamp = (path: string): string => { const facts = statSync(path); return `${path}:${facts.size}:${facts.mtimeMs}:${facts.ino}`; };
  const owner=createMcpTemporaryOwnerV1();
  return {
    publication: warmGatewayPolicy.definitions.Publication.const,
    complete: binary => {
      try {
        const directory = dirname(binary), marker = join(directory, observation.marker);
        const info = lstatSync(marker);
        if (!info.isFile() || info.size > 1048576) return false;
        const row = JSON.parse(readFileSync(marker, "utf8"));
        return row.version === 1 && Array.isArray(row.files) && row.files.includes(basename(binary)) &&
          row.files.every((name: unknown) => typeof name === "string" && name === basename(name) && !name.includes("\\") && lstatSync(join(directory, name)).isFile());
      } catch { return false; }
    },
    watch: (binary, changed, signal) => {
      if (signal.aborted) return;
      let timer: ReturnType<typeof setTimeout> | undefined, watcher: ReturnType<typeof watch> | undefined;
      const poll = setInterval(changed, observation.fallbackMilliseconds);
      try {
        watcher = watch(dirname(binary), () => {
          clearTimeout(timer);
          timer = setTimeout(changed, observation.debounceMilliseconds);
        });
        watcher.on("error", () => watcher?.close());
      } catch {}
      signal.addEventListener("abort", () => {
        clearInterval(poll);
        clearTimeout(timer);
        watcher?.close();
      }, { once: true });
    },
    usable: () => { try { return files().every(path => statSync(path).isFile()); } catch { return false; } },
    fingerprint: binary => {
      try { return [stamp(binary), ...files().map(path => `${path}:${createHash("sha256").update(readFileSync(path)).digest("hex")}`)].join("\n"); } catch { return `unreadable:${randomUUID()}`; }
    },
    snapshot: binary => owner.snapshot(binary),
    snapshotVerified: (binary,receipt,signal) => owner.snapshotVerified(binary,receipt,signal),
    select: binary => owner.select(binary),
    begin: binary => owner.begin(binary),
    claimReceipt: token => owner.claimReceipt(token),
    spawned: (token,pid) => owner.spawned(token,pid),
    settled: token => {try{owner.settled(token);}catch{}},
    discard: () => {try{owner.discard();}catch{}},
  };
}

type ServingCatalogV1=Readonly<{sourceDigest:string;catalogRoot:string}>;

/** 🧾️ Formats the live executable claim and its verified catalog checkout when present. */
export function mcpServingPublicationLineV1(probe:Pick<McpPublicationProbeV1,"claimReceipt">|undefined,token:object|undefined,catalog?:ServingCatalogV1,nativePid?:number):string|undefined{
 const receipt=probe?.claimReceipt?.(token);
 if(!receipt)return;
 const record={version:receipt.version,digest:receipt.digest,bytes:receipt.bytes,...(nativePid===undefined?{}:{nativePid}),...(catalog===undefined?{}:{catalog})};
 if(validateJsonSchemaSubset(warmGatewayPolicy.definitions.ServingPublicationRecord,record).length)return;
 if(catalog&&(!isAbsolute(catalog.catalogRoot)||resolve(catalog.catalogRoot)!==catalog.catalogRoot))return;
 const policy=warmGatewayPolicy.definitions.ServingPublication.const,line=policy.prefix+JSON.stringify(record);
 if(Buffer.byteLength(line,"utf8")<=policy.maximumBytes)return line;
}

/** 🎟️ Waits for the issued service grant while allowing a disconnected stdio client to cancel staging. */
async function awaitMcpServiceCapacityV1(invocation:ScriptInvocation,signal:AbortSignal):Promise<void>{
 const result=await withHandledScriptInvocationSignalV1(invocation,signal,child=>withScriptInvocationCapacityReadyV1(child,async()=>{}));
 if(result.status==="cancelled"){signal.throwIfAborted();throw Error("MCP capacity wait cancelled without staging cancellation");}
 signal.throwIfAborted();
}

/** 🗄️ Keeps the published executable and catalog components admitted throughout the stdio server lifetime. With a `probe` that finds a usable previous publication, that server answers at once from a private copy of its executable (the publication writer takes an exclusive lease, so no reader can stay admitted during the refresh) while its component readers stay held until the refreshed publication is admitted, or to the end when the refresh fails; the refreshed publication is then admitted for the rest of the lifetime and the gateway swaps to it only when it differs. Every staging target runs even when an earlier one failed (the catalog names the installed plugins and does not depend on the executable), the first failure is the launch status, and a catalog that staged after a failed executable is still served. */
export async function servePublishedMcpStdioV1(repoRoot:string,extra:readonly string[],invocation:ScriptInvocation,control:ResourceLeaseControl,env:NodeJS.ProcessEnv=process.env,catalogTarget?:string,stage:(target:string,progress:(line:string)=>void,signal:AbortSignal,checkout?:HeldMcpCheckoutV1)=>Promise<number>=(target,progress,signal)=>stageMcpBinaryAsync(repoRoot,progress,signal,target),onStop?:(reason:unknown)=>void,probe?:McpPublicationProbeV1,buildModel?:(missing:MissingMcpModelV1,progress:(line:string)=>void,signal:AbortSignal)=>Promise<void>,nativeReply?:WarmMcpFrame,servicePort?:ScriptServiceCapacityV1,prepareCheckout?:(progress:(line:string)=>void,signal:AbortSignal,consume:(checkout:HeldMcpCheckoutV1)=>Promise<void>)=>Promise<unknown>,launchHeldModel?:(checkout:HeldMcpCheckoutV1,selection:Awaited<ReturnType<typeof resolveHeldMcpModelRequestV1>>,progress:(line:string)=>void,signal:AbortSignal)=>Promise<void>,launchLiveModel?:(selection:Awaited<ReturnType<typeof import("./📡️stdio/📦️component-models/🛡️publisher/🟦️.ts").inspectMcpPublisherV1>>,progress:(line:string)=>void,signal:AbortSignal)=>Promise<void>):Promise<number>{
 const {withAdmittedPublishedCargoExecutableV1}=await import("../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts");
 const {readBuildMode}=await import("../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts");
 const mode=readBuildMode((invocation.capabilities as Readonly<{buildMode?:unknown}>|undefined)?.buildMode??MCP_STDIO_BUILD_MODE_V1);
 if(env.SEMIO_BUILD_MODE!==undefined&&readBuildMode(env.SEMIO_BUILD_MODE)!==mode)throw Error("MCP launch mode differs from the issued invocation");
 let sourceRoot:string|undefined,checkout:HeldMcpCheckoutV1|undefined,servingCatalog:ServingCatalogV1|undefined;
 if((invocation.capabilities as Readonly<{sourceRoot?:unknown}>|undefined)?.sourceRoot!==undefined){
  const {readNativeCallerAuthorityV1,sameCallerCheckoutV1}=await import("@semio-tech/repo-lib/artifacts");
  const authority=readNativeCallerAuthorityV1(invocation.capabilities);
  if(!sameCallerCheckoutV1(authority.original,repoRoot)||authority.original.buildMode!==mode)throw Error("Original MCP source authority required");
  if(resolve(authority.sourceRoot)!==resolve(repoRoot))sourceRoot=authority.sourceRoot;
 }
 if(prepareCheckout&&sourceRoot)throw Error("One Original MCP source snapshot required");
 const selectSourceCatalog=(root:string)=>{
  if(env.SEMIO_OS_MCP_BIN)throw Error("An issued MCP source snapshot requires its published executable");
  if(catalogTarget&&!env.SEMIO_PLUGIN_CATALOG)throw Error("An issued MCP source snapshot requires the configured catalog location");
  env={...env,SEMIO_REPO_ROOT:resolve(root)};
  if(!env.SEMIO_PLUGIN_CATALOG)return;
  const catalogPath=relative(repoRoot,resolve(repoRoot,env.SEMIO_PLUGIN_CATALOG));
  if(!catalogPath||catalogPath===".."||catalogPath.startsWith(".."+sep)||isAbsolute(catalogPath))throw Error("The configured MCP catalog must belong to the issued checkout");
  env={...env,SEMIO_PLUGIN_CATALOG:resolve(root,catalogPath)};
 };
 if(sourceRoot)selectSourceCatalog(sourceRoot);
 const stopped=new AbortController(),launchEnv:NodeJS.ProcessEnv={},publications:Promise<unknown>[]=[],attempts=new Set<Promise<unknown>>();
 const observation = new AbortController();
 const capacity=servicePort===undefined?undefined:createMcpServingCapacityV1(servicePort);
 const active=async<T>(signal:AbortSignal,run:()=>Promise<T>):Promise<T>=>{
  if(!capacity)return run();
  const end=await capacity.begin(signal);
  try{return await run();}finally{end();}
 };
 const starts=new Map<AbortSignal,()=>()=>void>();
 type ChildClaim={publication:object|undefined;end?:()=>void;ready?:true};
 const childClaim=(token:unknown):ChildClaim|undefined=>capacity?token as ChildClaim|undefined:undefined;
 const publication=(token:unknown):object|undefined=>capacity?childClaim(token)?.publication:token as object|undefined;
 let releaseBinary = () => {};
 let restage = (_restart: boolean) => {};
 const phase=()=>createRequestedIssuedResourceControlV1(control,0,stopped.signal);
 let selected:string,acquired=false,usableServed=false,modelsBefore:string|undefined,refreshed=true,release!:()=>void,retireComponents=()=>{},preparing:Promise<number>|undefined,stageSignal:AbortSignal|undefined;
 const catalogGate=catalogTarget&&!sourceRoot&&!prepareCheckout?createMcpCatalogStageGateV1():undefined;
 let refreshCatalog:ReturnType<typeof createMcpCatalogRefreshV1>|undefined;
 const closed=new Promise<void>(resolve=>{release=resolve;});
 let seenHeads:McpModelHeadV1[]=[];
 const hold=<T>(read:(consume:(value:T)=>Promise<void>)=>Promise<unknown>,until:Promise<void>=closed,attempt=false):Promise<T>=>new Promise((ready,refuse)=>{
  const publication=read(async value=>{stopped.signal.throwIfAborted();ready(value);await until;});
  if(attempt){attempts.add(publication);const drop=()=>void attempts.delete(publication);void publication.then(drop,drop);}else publications.push(publication);
  void publication.catch(refuse);
 });
 let componentAdmissions:Promise<void>|undefined;
 const admitComponents=<T>(admission:()=>Promise<T>):Promise<T>=>{
  const result=componentAdmissions ? componentAdmissions.then(admission) : admission();
  const settled=result.then(()=>{},()=>{});
  componentAdmissions=settled;
  void settled.then(()=>{if(componentAdmissions===settled)componentAdmissions=undefined;});
  return result;
 };
 const admit=async(until:Promise<void>,componentsUntil:Promise<void>=until,attempt=false):Promise<{path:string;receipt?:PublishedCargoExecutableReceiptV1;prepared:NodeJS.ProcessEnv;heads:McpModelHeadV1[]}>=>{
  const heads:McpModelHeadV1[]=[];
  const binary=env.SEMIO_OS_MCP_BIN?{path:requireMcpBinary(repoRoot,env)}:hold<PublishedCargoExecutableV1>(consume=>withAdmittedPublishedCargoExecutableV1(
   sourceRoot===undefined?MCP_MANIFEST_REL:resolve(sourceRoot,MCP_MANIFEST_REL),MCP_BINARY_NAME+(process.platform==="win32"?".exe":""),repoRoot,mode,invocation,phase(),artifact=>consume(artifact),sourceRoot===undefined?undefined:{sourceRoot}),until,attempt);
  const components=hold<NodeJS.ProcessEnv>(async consume=>{
   const {withMcpComponentEnvironmentV1}=await import("./📡️stdio/📦️component-models/🟦️.ts");
   return withMcpComponentEnvironmentV1(repoRoot,invocation,phase(),env,consume,checkout,path=>heads.push({path,stamp:readMcpModelHeadStampV1(path)??""}));
  },componentsUntil,attempt);
  const [artifact,prepared]=await Promise.all([binary,components]);
  return {path:artifact.path,...("receipt" in artifact?{receipt:artifact.receipt}:{}),prepared,heads};
 };
 let settleExpected:(expected:boolean)=>void=()=>{};
 const expected=!prepareCheckout&&probe?.usable()?new Promise<boolean>(resolve=>{settleExpected=resolve;}):undefined;
 const prepare=async(progress:(line:string)=>void,signal:AbortSignal,serving:()=>void,runStage:typeof stage=stage):Promise<number>=>{
  await awaitMcpServiceCapacityV1(invocation,signal);
  if(prepareCheckout){
   checkout=await hold<HeldMcpCheckoutV1>(consume=>prepareCheckout(progress,signal,consume));
   const cut=requireHeldMcpCheckoutV1(checkout,invocation,phase());
   if(cut.workspace!==resolve(repoRoot)||cut.mode!==mode)throw Error("Exact held MCP checkout required");
   sourceRoot=cut.sourceRoot;
   selectSourceCatalog(sourceRoot);
  }
  if(sourceRoot&&env.SEMIO_PLUGIN_CATALOG){
   const {verifyMcpSnapshotCatalogV1}=await import("./📡️stdio/📦️component-models/🛡️publisher/🟦️.ts");
   servingCatalog=await verifyMcpSnapshotCatalogV1(repoRoot,sourceRoot,env.SEMIO_PLUGIN_CATALOG,signal);
  }
  let before:string|undefined;
  const serveUsable=(outcome:{refused:boolean}={refused:false}):Promise<boolean>=>admitComponents(async()=>{
   if(observation.signal.aborted||!probe?.usable()){outcome.refused=true;return false;}
   const retirePrevious=retireComponents;
   let retireBinary=()=>{},retireNext=()=>{};
   const binaryHeld=new Promise<void>(resolve=>{retireBinary=resolve;}),componentsHeld=new Promise<void>(resolve=>{retireNext=resolve;});
   try{
    const next=await admit(binaryHeld,componentsHeld,true);seenHeads=next.heads;observation.signal.throwIfAborted();if(probe.snapshotVerified&&!probe.complete?.(next.path)){outcome.refused=true;retireNext();if(probe.publication)progress(probe.publication.incompleteLine);return false;}const stamp=sourceRoot&&next.receipt?next.receipt.digest:probe.fingerprint(next.path);
    if(stamp===before&&next.prepared[MCP_COMPONENT_MODELS_ENV]===modelsBefore){retireNext();return false;}
    if(!env.SEMIO_OS_MCP_BIN&&probe.snapshotVerified&&!next.receipt)throw Error("Published executable receipt required");
    selected=env.SEMIO_OS_MCP_BIN?next.path:next.receipt&&probe.snapshotVerified?await probe.snapshotVerified(next.path,next.receipt,signal):probe.snapshot(next.path);probe.select?.(selected);
    observation.signal.throwIfAborted();Object.assign(launchEnv,next.prepared);
    before=stamp;
    modelsBefore=launchEnv[MCP_COMPONENT_MODELS_ENV];
    retireComponents=retireNext;
    retirePrevious();
    usableServed=true;
    serving();return true;
   }catch(error){outcome.refused=true;retireNext();progress(`[semio-os-mcp] the published server could not be admitted: ${publicationAdmissionErrorV1(error)}`);return false;}
   finally{retireBinary();}
  });
  await serveUsable();
  settleExpected(usableServed);
  const targets=[...(catalogTarget&&!sourceRoot?[catalogTarget]:[]),...(env.SEMIO_OS_MCP_BIN?[]:[MCP_BINARY_TARGET])];
  let failed=0;
  for(const[index,target]of targets.entries()){signal.throwIfAborted();const status=await runStage(mcpStagingTargetV1(target,mode),progress,signal,checkout);if(target===catalogTarget)catalogGate?.settle(status);failed||=status;signal.throwIfAborted();if(status===0&&(before===undefined||failed!==0||index<targets.length-1))await serveUsable();}
  if(failed!==0)return failed;
  signal.throwIfAborted();
  let retireFinal=()=>{};
  const finalComponents=new Promise<void>(resolve=>{retireFinal=resolve;});
  void closed.then(()=>retireFinal());
  const binaryHeld = new Promise<void>(resolve => { releaseBinary = resolve; });
  void closed.then(releaseBinary);
  const {held,previous}=await admitComponents(async()=>{
   const held=await admit(binaryHeld,finalComponents);
   seenHeads=held.heads;
   const previous = before === undefined ? undefined : selected;
   selected=held.path;
   Object.assign(launchEnv,held.prepared);
   acquired=true;
   retireComponents();
   retireComponents=retireFinal;
   refreshed=before===undefined||(sourceRoot&&held.receipt?held.receipt.digest:probe!.fingerprint(held.path))!==before||launchEnv[MCP_COMPONENT_MODELS_ENV]!==modelsBefore;
   return {held,previous};
  });
  if(sourceRoot&&probe?.snapshotVerified){
   if(!held.receipt)throw Error("Published executable receipt required");
   selected=previous&&before===held.receipt.digest?previous:await probe.snapshotVerified(held.path,held.receipt,signal);
   probe.select?.(selected);
   releaseBinary();
  }else if (!env.SEMIO_OS_MCP_BIN && probe?.watch && probe.publication && probe.complete?.(held.path)) {
   const policy = probe.publication, binary = held.path;
   let stamp = probe.fingerprint(binary);
   if(probe.snapshotVerified&&!held.receipt)throw Error("Published executable receipt required");
   selected = previous && before === stamp ? previous : held.receipt&&probe.snapshotVerified?await probe.snapshotVerified(binary,held.receipt,signal):probe.snapshot(binary);
   before=stamp;modelsBefore=launchEnv[MCP_COMPONENT_MODELS_ENV];
   probe.select?.(selected);
   releaseBinary();
   const published=mcpPublishedExecutableV1(binary,held.receipt?.digest,resolve(repoRoot,MCP_MANIFEST_REL),mode);
   const program=():string=>{const found=probe.fingerprint(published??binary);return found.startsWith("unreadable:")?"unreadable":found;},observed=():string=>{return JSON.stringify([program(),seenHeads.map(head=>readMcpModelHeadStampV1(head.path)??head.stamp)]);};
   let settled="",tried="",failures=0,retryAt=0,admitting=false,restarted=false;
   restage = restart => {
    if (observation.signal.aborted) return;
    if(probe.snapshotVerified){
     restarted||=restart;
     if(admitting)return;
     const wanted=observed();
     if(published!==undefined&&wanted===settled){restarted=false;return;}
     if(wanted===tried&&Date.now()<retryAt)return;
     if(published!==undefined&&!probe.complete?.(published)){progress(policy.incompleteLine);return;}
     const before=program(),outcome={refused:false},line=restarted?policy.restagedLine:policy.swappedLine;
     restarted=false;admitting=true;
     void active(observation.signal,()=>serveUsable(outcome)).then(changed=>{if(changed)progress(line);},error=>{outcome.refused=true;if(!observation.signal.aborted)progress(String(error));}).finally(()=>{
      admitting=false;
      if(outcome.refused){tried=wanted;retryAt=Date.now()+policy.retryMilliseconds[Math.min(failures++,policy.retryMilliseconds.length-1)]!;return;}
      failures=0;tried="";settled=JSON.stringify([before,seenHeads.map(head=>head.stamp)]);
      if(published!==undefined||restarted||program()!==before)restage(false);
     });
     return;
    }
    if (!probe.complete?.(binary)) {
     if (!restart) progress(policy.incompleteLine);
     return;
    }
    const next = probe.fingerprint(binary);
    if (next === stamp || !probe.usable()) return;
    try {
     const snapshot = probe.snapshot(binary);
     if (!probe.complete(binary) || probe.fingerprint(binary) !== next) {
      probe.select?.(selected);
      return;
     }
     selected = snapshot;
     stamp = next;
     probe.select?.(selected);
     progress(restart ? policy.restagedLine : policy.swappedLine);
     if (!restart) serving();
    } catch (error) { progress(String(error)); }
   };
   probe.watch(published ?? binary, () => restage(false), observation.signal);
  }
  return 0;
 };
 const models=async(missing:MissingMcpModelV1,progress:(line:string)=>void,signal:AbortSignal):Promise<boolean>=>{
  if(!acquired&&!usableServed)await Promise.allSettled([preparing]);
  signal.throwIfAborted();
  if(!acquired&&!usableServed)throw Error("the published MCP server is not admitted yet");
  if(catalogGate)await catalogGate.wait(signal);
  let inspect:typeof import("./📡️stdio/📦️component-models/🛡️publisher/🟦️.ts").inspectMcpPublisherV1|undefined,publisher:Awaited<ReturnType<NonNullable<typeof inspect>>>|undefined;
  let childEnvironment=process.env;
  if(!buildModel){
   const {readNativeCallerAuthorityV1,sameCallerCheckoutV1}=await import("../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
   const authority=readNativeCallerAuthorityV1(invocation.capabilities);
   if(!sameCallerCheckoutV1(authority.original,repoRoot))throw Error("Original MCP publisher checkout required");
   childEnvironment={...process.env,CARGO_NET_OFFLINE:String(authority.network.offline)};
   ({inspectMcpPublisherV1:inspect}=await import("./📡️stdio/📦️component-models/🛡️publisher/🟦️.ts"));
  }
  const prepareBuild=async(row:MissingMcpModelV1)=>{
   if(buildModel)return ()=>buildModel(row,progress,signal);
   if(!inspect)throw Error("Selected MCP publisher inspection required");
   const modelCheckout=checkout;
   if(modelCheckout){
    const catalog=env.SEMIO_PLUGIN_CATALOG;
    if(!catalog||!launchHeldModel)throw Error("Held MCP component build owner required");
    const {resolveHeldMcpModelRequestV1}=await import("./📡️stdio/📦️component-models/🚀️child/📜️contract/🛂️selection.ts");
    const held=await resolveHeldMcpModelRequestV1(modelCheckout,invocation,createRequestedIssuedResourceControlV1(control,0,signal),catalog,row,publisher);
    publisher??=held.catalog;
    return ()=>launchHeldModel(modelCheckout,held,progress,signal);
   }
   const observe=()=>inspect!(sourceRoot??repoRoot,env.SEMIO_PLUGIN_CATALOG,row,signal,publisher);
   if(catalogGate&&catalogTarget&&!publisher)refreshCatalog??=createMcpCatalogRefreshV1(()=>active(observation.signal,()=>stage(mcpStagingTargetV1(catalogTarget,mode),progress,observation.signal)),observation.signal);
   const selected=refreshCatalog&&!publisher?await refreshCatalog(observe,signal):await observe();
   publisher??=selected;
   if(launchLiveModel&&!sourceRoot)return ()=>launchLiveModel(selected,progress,signal);
   const {buildMcpComponentModelV1}=await import("./📡️stdio/📦️component-models/🚀️child/🟦️.ts");
   return ()=>buildMcpComponentModelV1(repoRoot,selected,mode,progress,signal,childEnvironment);
  };
  const buildRequested=await prepareBuild(missing);
  await buildRequested();
  signal.throwIfAborted();
  const published=new Set<string>((()=>{try{return(JSON.parse(launchEnv[MCP_COMPONENT_MODELS_ENV]??"{}").models??[]).map((model:{pluginId:string})=>model.pluginId);}catch{return[];}})());
  for(const companion of await mcpModelCompanionsV1(env.SEMIO_PLUGIN_CATALOG,missing.pluginId,!buildModel)){
   if(companion.pluginId===missing.pluginId||published.has(companion.pluginId))continue;
   signal.throwIfAborted();
   const buildCompanion=await prepareBuild({pluginId:companion.pluginId,cratePath:companion.cratePath});
   try{
    await buildCompanion();
   }catch(error){
    signal.throwIfAborted();
    progress(`[semio-os-mcp] component model failed for companion ${companion.pluginId}: ${error instanceof Error ? error.message : String(error)}`);
   }
  }
  signal.throwIfAborted();
  return admitComponents(async()=>{
   signal.throwIfAborted();
   const before=launchEnv[MCP_COMPONENT_MODELS_ENV],retirePrevious=retireComponents;
   let retireNext=()=>{};
   const held=new Promise<void>(resolve=>{retireNext=resolve;});
   try{
    const prepared=await hold<NodeJS.ProcessEnv>(async consume=>{
     const {withMcpComponentEnvironmentV1}=await import("./📡️stdio/📦️component-models/🟦️.ts");
     return withMcpComponentEnvironmentV1(repoRoot,invocation,phase(),env,consume,checkout);
    },held,true);
    if(inspect){await inspect(sourceRoot??repoRoot,env.SEMIO_PLUGIN_CATALOG,missing,signal,publisher);const published=JSON.parse(prepared[MCP_COMPONENT_MODELS_ENV]??"{}") as {models?:{pluginId?:unknown;cratePath?:unknown}[]};if(!Array.isArray(published.models)||published.models.filter(row=>row.pluginId===missing.pluginId&&row.cratePath===missing.cratePath).length!==1)throw Error("Exact published component model was not re-admitted");}
    Object.assign(launchEnv,prepared);
   }catch(error){retireNext();throw error;}
   retireComponents=retireNext;
   retirePrevious();
   return launchEnv[MCP_COMPONENT_MODELS_ENV]!==before;
  });
 };
 const select=()=>{restage(true);return selected;};
 const command=(signal:AbortSignal):string|Promise<string>=>{
  if(!capacity)return select();
  return capacity.begin(signal).then(end=>{
   const take=()=>{starts.delete(signal);signal.removeEventListener("abort",cancel);return end;};
   const cancel=()=>{take()();};
   try{signal.throwIfAborted();starts.set(signal,take);signal.addEventListener("abort",cancel,{once:true});return select();}
   catch(error){cancel();throw error;}
  });
 };
 try{return await serveWarmMcpGateway({
  expected,models:(missing,progress,signal)=>active(signal,()=>models(missing,progress,signal)),command,
  onChildBegin:(path,signal)=>{
   if(!capacity)return probe?.begin?.(path);
   const end=starts.get(signal)?.();
   try{return {publication:probe?.begin?.(path),end} satisfies ChildClaim;}
   catch(error){end?.();throw error;}
  },
  onChildSpawn:(token,pid)=>probe?.spawned?.(publication(token),pid),
  onChildSettled:token=>{
   const claim=childClaim(token);
   try{probe?.settled?.(publication(token));}
   finally{if(claim?.ready)capacity?.settled();claim?.end?.();}
  },
  onChildProtocolReady:(token,pid)=>{
   const claim=childClaim(token);
   if(claim&&!claim.ready){claim.ready=true;capacity?.ready();claim.end?.();}
   if(env.SEMIO_OS_MCP_BIN)return;
   try{const line=mcpServingPublicationLineV1(probe,publication(token),servingCatalog,pid);if(line)process.stderr.write(line+"\n");}catch{}
  },
  stage:(progress,signal,serving)=>{
   stageSignal=signal;
   const build=async(stageTurn:<T>(run:()=>Promise<T>)=>Promise<T>)=>{
    const status=await prepare(progress,signal,serving,(target,report,activeSignal,checkout)=>stageTurn(()=>stage(target,report,activeSignal,checkout)));
    if(status===0&&!signal.aborted)capacity?.warmReady();
    return status;
   };
   preparing=capacity?withMcpPreparationCapacityV1(capacity,signal,build):build(run=>run());
   void preparing.then(()=>catalogGate?.settle(-1),()=>catalogGate?.settle(-1));
   return preparing;
  },changed:()=>refreshed,args:withMcpHostDriverPolicy(["stdio",...extra]),cwd:repoRoot,env:launchEnv,input:process.stdin,nativeReply,output:process.stdout,onStop:()=>{observation.abort();if(!acquired)stopped.abort(stageSignal?.reason);onStop?.(stageSignal?.reason);}
 });}
 finally{
  observation.abort();
  releaseBinary();
  release();
  retireComponents();
  if(!acquired)stopped.abort();
  const preparation=await Promise.allSettled([preparing]),readers=await Promise.allSettled(publications);
  await Promise.allSettled(attempts);
  probe?.discard();
  await capacity?.close();
  for(const result of[...preparation,...readers])if(result.status==="rejected"&&
   !(stageSignal?.aborted&&result.reason===stageSignal.reason)&&
   !(stopped.signal.aborted&&result.reason===stopped.signal.reason))throw result.reason;
 }
}
//#endregion 🔖️BinaryPath

//#region 🔖️RawJsonRpc
export type RawJsonRpcRequest = { readonly jsonrpc: "2.0"; readonly id?: number | string | null; readonly method: string; readonly params?: unknown };
export type RawJsonRpcResponse = { readonly jsonrpc: "2.0"; readonly id: number | string | null; readonly result?: unknown; readonly error?: { readonly code: number; readonly message: string; readonly data?: unknown } };

export type RawMcpProcess = {
  readonly stdoutLines: () => readonly string[];
  readonly stderrText: () => string;
  readonly pid: number | undefined;
  request(method: string, params?: unknown, timeoutMs?: number): Promise<RawJsonRpcResponse>;
  writeRaw(line: string): void;
  nextLine(timeoutMs?: number): Promise<string>;
  waitForExit(timeoutMs?: number): Promise<number | null>;
  close(): Promise<void>;
};

/** 🚀️ Spawns the real `semio-os-mcp` binary (default argv `["stdio"]`) and wires the ~50-line raw
 * newline-delimited JSON-RPC client the packet brief §3.3 calls for — the installed SDK is
 * legacy-only and cannot send a per-request `_meta` modern request or talk to a fresh, unhandshaked
 * connection, so this hand-rolled client is the only way to independently exercise the modern era.
 * Captures EVERY raw stdout line (hygiene suite, §3.4 — a single stray non-JSON byte on stdout
 * breaks every real MCP client) and the full stderr text (diagnostics only, never asserted as
 * JSON). Queue/waiter shape mirrors `os-hub-ts`'s `openFrameSocket` — the established pattern in
 * this repo for "await the next line from a live child process" over an event-based stream. */
export function spawnRawMcp(bin: string, args: readonly string[] = ["stdio"], environment: NodeJS.ProcessEnv = process.env): RawMcpProcess {
  const child = spawn(bin, withMcpHostDriverPolicy(args), { windowsHide: true, env: environment, stdio: ["pipe", "pipe", "pipe"] }) as ChildProcessByStdio<Writable, Readable, Readable>;
  const allLines: string[] = [];
  const queue: string[] = [];
  let waiters: Array<(error: Error | null, line?: string) => void> = [];
  let stderr = "";
  let closedWith: Error | null = null;
  let exitCode: number | null = null;

  const rl = createInterface({ input: child.stdout });
  rl.on("line", (line) => {
    allLines.push(line);
    const waiter = waiters.shift();
    if (waiter) waiter(null, line);
    else queue.push(line);
  });
  child.stderr.on("data", (chunk: Buffer) => {
    stderr += chunk.toString("utf8");
  });
  child.once("exit", (code) => {
    exitCode = code;
    closedWith = new Error(`spawnRawMcp: process exited (code ${code})`);
    for (const waiter of waiters.splice(0)) waiter(closedWith);
  });

  const nextLine = (timeoutMs = 10_000): Promise<string> => {
    const queued = queue.shift();
    if (queued !== undefined) return Promise.resolve(queued);
    if (closedWith) return Promise.reject(closedWith);
    return new Promise((resolveLine, rejectLine) => {
      const timer = setTimeout(() => {
        waiters = waiters.filter((waiter) => waiter !== onLine);
        rejectLine(new Error(`spawnRawMcp: timed out waiting for a stdout line after ${timeoutMs}ms`));
      }, timeoutMs);
      const onLine = (error: Error | null, line?: string): void => {
        clearTimeout(timer);
        if (error) rejectLine(error);
        else resolveLine(line as string);
      };
      waiters.push(onLine);
    });
  };

  const writeRaw = (line: string): void => {
    child.stdin.write(`${line}\n`);
  };

  let nextId = 1;
  const request = async (method: string, params?: unknown, timeoutMs = 120_000): Promise<RawJsonRpcResponse> => {
    const id = nextId++;
    writeRaw(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
    const deadline = Date.now() + timeoutMs;
    while (true) {
      const remaining = Math.max(1, deadline - Date.now());
      const line = await nextLine(remaining);
      const parsed = JSON.parse(line) as RawJsonRpcResponse & { readonly method?: string };
      if (parsed.id === id) return parsed;
      if (typeof parsed.method === "string" && (parsed.id === undefined || parsed.id === null)) continue;
      throw new Error(`spawnRawMcp: expected response id ${id} for ${method}, got ${line.slice(0, 240)}`);
    }
  };

  const waitForExit = (timeoutMs = 5_000): Promise<number | null> => {
    if (exitCode !== null || closedWith) return Promise.resolve(exitCode);
    return new Promise((resolveExit, rejectExit) => {
      const timer = setTimeout(() => rejectExit(new Error(`spawnRawMcp: process did not exit within ${timeoutMs}ms`)), timeoutMs);
      child.once("exit", (code) => {
        clearTimeout(timer);
        resolveExit(code);
      });
    });
  };

  const close = async (): Promise<void> => {
    if (closedWith) return;
    await new Promise<void>((resolveClose) => {
      child.once("exit", () => resolveClose());
      child.stdin.end();
      setTimeout(() => {
        if (exitCode === null) child.kill("SIGKILL");
      }, 5_000);
    });
  };

  return { stdoutLines: () => allLines, stderrText: () => stderr, pid: child.pid, request, writeRaw, nextLine, waitForExit, close };
}
//#endregion 🔖️RawJsonRpc

//#region 🔖️ClientEndToEnd
/** 🪪️ One `.mcp.json` server entry, read verbatim — the literal `command`/`args` a real MCP client
 * (Claude Code, Cursor, the VS Code MCP host) spawns, never a reconstruction of them. */
export type McpServerEntry = { readonly command: string; readonly args: readonly string[]; readonly env?: Readonly<Record<string, string>> };

/** 🧾️ One step of the client journey: what was attempted, whether it held, and the one-line
 * evidence the report table prints beside it. `wire` is the raw JSON-RPC result the step read. */
export type McpClientStep = { readonly step: string; readonly ok: boolean; readonly detail: string; readonly wire?: unknown };
const OS_MCP_CLIENT_TERMINAL_STEP_V1 = "os: active inference cancellation settles without committed effects";
const REPO_MCP_CLIENT_TERMINAL_STEP_V1 = "repo: resources/read repo://goals";

/** 📨️ A JSON-RPC envelope as it arrives on a server's stdout — a response (`id` present) or a
 * server-initiated notification (`method` present, no `id`), which is how progress travels. */

/** 🛠️ The tool-call reply shape every `tools/call` answers with — `isError` is the TOOL's own verdict
 * and is independent of the JSON-RPC `error` channel, which only carries protocol faults. */
type McpToolReply = { readonly isError?: boolean; readonly structuredContent?: Record<string, any>; readonly content?: Array<{ readonly text?: string }> };

/** 🎫️ Returns a usable handle only after the issuing tool succeeded. */
export function clientActionHandleV1(reply: McpToolReply, key: "preparedHandle" | "transactionHandle"): string | undefined {
  const handle = reply.structuredContent?.[key];
  return reply.isError !== true && typeof handle === "string" && handle.length > 0 ? handle : undefined;
}

/** 🗿️ Confirms the creation job committed the artifact requested by this client. */
export function artifactCreationSucceededV1(reply: McpToolReply, artifactId: string, kind: string, pluginId?: string): boolean {
  const receipt = reply.structuredContent;
  return reply.isError !== true && receipt?.status === "SUCCEEDED" && receipt.artifactId === artifactId && receipt.kind === kind && (pluginId === undefined || receipt.pluginId === pluginId);
}

const MCP_CLIENT_PROTOCOL_VERSION = "2025-06-18";

/** 🔬️ Harness variables a real Claude Code parent exports; kept here because the `semio` server's
 * process-entry credential seal must admit them (ticket 26/09/18 M1 R1) — an e2e client that spawned
 * a pristine environment would never re-prove that. */
const MCP_CLIENT_HARNESS_ENVIRONMENT: Readonly<Record<string, string>> = { CLAUDE_CODE_SESSION_ID: "mcp-client-e2e", CLAUDE_CODE_MESSAGING_TOKEN: "mcp-client-e2e", SEMIO_SCRIPT_PROGRESS: "human" };

/** 🚧️ A precondition an acceptance harness cannot run without — a hub origin, a credential, an admin capability file.
 * The harness records `blocked` (never `fail`) and names the environment variable that supplies it. */
export class AcceptancePreconditionMissing extends Error {}

/** 🔐️ The environment variable `name`, or the {@link AcceptancePreconditionMissing} naming it: credentials and hub
 * coordinates reach a harness only through its environment — never argv, never a default written in source. */
export function requiredHarnessEnv(name: string): string {
  const value = process.env[name];
  if (!value) throw new AcceptancePreconditionMissing(`${name} is not set`);
  return value;
}

/** 🔐️ The human a hub harness signs in as, from `OS_MCP_HUB_EMAIL` / `OS_MCP_HUB_PASSWORD`. */
export function hubCredentialFromEnv(): { readonly email: string; readonly password: string } {
  return { email: requiredHarnessEnv("OS_MCP_HUB_EMAIL"), password: requiredHarnessEnv("OS_MCP_HUB_PASSWORD") };
}

/** 🚦️ The `blockedWhen` of every os-mcp harness's acceptance record. */
export const isAcceptancePreconditionMissing = (error: unknown): boolean => error instanceof AcceptancePreconditionMissing;

/** 📖️ The `.mcp.json` server table at `repoRoot` — the single source this driver spawns from, so a
 * change to how clients launch a server is a change this gate immediately exercises. */
export function mcpServerEntries(repoRoot: string): Record<string, McpServerEntry> {
  const config = JSON.parse(readFileSync(posix.join(repoRoot, ".mcp.json"), "utf8")) as { mcpServers?: Record<string, McpServerEntry> };
  const servers = config.mcpServers;
  if (!servers || Object.keys(servers).length === 0) throw new Error(".mcp.json declares no mcpServers");
  return servers;
}

/** 🎯️ The ONE plugin, artifact kind and verb, plus the one inference service, the os journey dispatches
 * against. The caller injects them: a gate that picked its target from a fuzzy `capabilities_search`
 * measured whichever plugin BM25 happened to rank first that day, so the pin is explicit data owned by
 * the specific layer that knows its plugins, never a constant of this neutral driver.
 * `capabilities_search` keeps its own step — see `capabilitySearchRankingVerdict`, which asserts ranking
 * PROPERTIES over the compiled catalog and needs no guest at all. */
export type McpClientE2ePinsV1 = {
  readonly pluginId: string;
  readonly artifactKind: string;
  readonly capabilityId: string;
  readonly caller:Readonly<{appId:string;modeId:string;windowKindId:string;locale:"en"|"de";terminology:"native"|"reuse"}>;
  /** 🔎️ Natural-language query the ranking step searches the pinned kind's mutations with. */
  readonly searchQuery: string;
  /** 📭️ A verb of the pinned kind that changes nothing on a document with no selection: its preview
   * produces no operation, which the gateway must answer as a committed no-change, never INTERNAL. */
  readonly noChangeCapabilityId: string;
  /** 💡️ The plugin whose declared inference the journey runs, pinned against the same kind of drift:
   * `inference_list` returns the UNION of every installed plugin's declared roster. */
  readonly inferencePluginId: string;
  readonly inferenceArtifactKind: string;
  readonly inferenceSchema: string;
  readonly inferenceInitial:Readonly<Record<string,unknown>>;
  readonly inferenceCancellationInitial:Readonly<Record<string,unknown>>;
  readonly inferenceExpectedOutput:Readonly<Record<string,unknown>>;
  readonly inferenceLimits:Readonly<{maximumElapsedMilliseconds:number;retainedPolicy:Readonly<{maximumItems:number;maximumCopyBytes:number;maximumCapacityBytes:number;maximumReleaseBytes:number;maximumDepth:number}>}>;
};

/** 🧾️ What the preflight found for one pinned plugin: whether its component is staged AND is the
 * exact build its committed descriptor describes. */
export type StagedComponentVerdict = { readonly ok: boolean; readonly detail: string };

/** 🪟️ Establishes and retains a programmatic caller surface; it asserts no mounted human UI. */
export function createHeadlessCallerSurfaceV1(app:Readonly<{id:string;modes:readonly Readonly<{id:string}>[];windowKinds:readonly Readonly<{id:string}>[]}>,binding:Readonly<{sessionId:string;principal:string;artifactId:string;pluginId:string;windowId:string}>,preferences:Readonly<{appId:string;modeId:string;windowKindId:string;locale:string;terminology:string}>){
 if(Object.values(binding).some(value=>typeof value!=="string"||!value)||app.id!==preferences.appId||!app.modes.some(mode=>mode.id===preferences.modeId)||!app.windowKinds.some(kind=>kind.id===preferences.windowKindId))throw Error("Actual session, artifact and published caller surface declaration required");
 const target=Object.freeze({pluginId:binding.pluginId,artifactRef:binding.artifactId,appId:app.id});
 const context=Object.freeze({locale:preferences.locale,terminology:preferences.terminology,activeModeId:preferences.modeId,activeWindowKindId:preferences.windowKindId,windowId:binding.windowId,windowInstances:Object.freeze([Object.freeze({id:binding.windowId,windowKindId:preferences.windowKindId})]),sessionIdentity:Object.freeze({userId:binding.principal,displayName:binding.principal})});
 parseActionPrepareInput({capabilityId:"caller-surface-validation",target,context});
 return Object.freeze({sessionId:binding.sessionId,artifactId:binding.artifactId,target,context});
}

/** 💡️ Requires a completed typed result from the exact requested document and service. */
export function inferenceClientVerdictV1(reply: {readonly isError?:boolean;readonly structuredContent?:Readonly<Record<string,unknown>>},binding:Readonly<Record<string,string>>,outputSchema:unknown):StagedComponentVerdict{
 const result=reply.structuredContent;
 const faults:string[]=[];
 if(reply.isError===true){
  const code=typeof result?.code==="string"?result.code:"INFERENCE_FAILED";
  const message=typeof result?.message==="string"?result.message:"Inference returned an error";
  return {ok:false,detail:JSON.stringify(code+": "+message).slice(1,-1).slice(0,512)};
 }
 if(!result)return {ok:false,detail:"Inference returned no structured result"};
 if(result.status!=="SUCCEEDED"||result.complete!==true)faults.push("Inference did not complete successfully");
 if(typeof result.jobId!=="string"||!result.jobId)faults.push("Inference returned no job identity");
 for(const [name,value]of Object.entries(binding))if(result[name]!==value)faults.push(`Inference ${name} differs from the requested binding`);
 if(!Number.isSafeInteger(result.payloadBytes)||Number(result.payloadBytes)<1)faults.push("Inference returned no payload bytes");
 faults.push(...validateJsonSchemaSubset(outputSchema,(result.untrusted as {content?:unknown}|undefined)?.content));
 return {ok:faults.length===0,detail:faults.length?faults.join("; "):"Completed typed inference output matches the requested artifact and service"};
}

/** 🎫️ Correlates the retained job snapshot with the exact solution returned to the client. */
export function inferenceJobSnapshotMatchesV1(reply: McpToolReply, solution: Readonly<Record<string, unknown>> | undefined): boolean {
  const snapshot = reply.structuredContent;
  return !!solution && typeof solution.jobId === "string" && solution.jobId.length > 0
    && solution.status === "SUCCEEDED" && solution.complete === true
    && reply.isError !== true && snapshot?.jobId === solution.jobId && snapshot.kind === "inference.run"
    && snapshot.status === "SUCCEEDED" && isDeepStrictEqual(snapshot.result, solution);
}

/** 🛑️ A terminal cancellation counts only after observable active work and without committed effects. */
export function inferenceCancellationVerdictV1(active:Readonly<Record<string,unknown>>|undefined,terminal:Readonly<Record<string,unknown>>|undefined,unchanged:boolean):boolean{
 return ["ACCEPTED","RUNNING"].includes(String(active?.state??"").toUpperCase())&&Array.isArray(active?.progress)&&active.progress.length>0&&String(terminal?.state??"").toUpperCase()==="CANCELLED"&&terminal?.cancelRequested===true&&terminal?.commit==null&&unchanged;
}

/** 🔎️ The ranking properties a compiled capability catalog owes an agent, asserted over one
 * `capabilities_search` reply and NOTHING else — no guest, no component, no artifact. This is the
 * step that used to be implicit in "whatever hit 0 is": a search is a ranking, so what a permanent
 * gate can hold it to is that the ranking is ordered, filtered, unambiguous and reaches the verb a
 * client would be looking for. */
export function capabilitySearchRankingVerdict(hits: ReadonlyArray<Record<string, any>>, mustReach: string, filteredArtifactKind: string): StagedComponentVerdict {
  if (hits.length === 0) return { ok: false, detail: `the compiled catalog returned no mutation of \`${filteredArtifactKind}\` at all` };
  const scores = hits.map((hit) => Number(hit.score));
  const unordered = scores.findIndex((score, index) => index > 0 && score > (scores[index - 1] as number));
  const ids = hits.map((hit) => String(hit.capabilityId));
  const duplicate = ids.find((id, index) => ids.indexOf(id) !== index);
  const foreignAudience = hits.find((hit) => String(hit.audience) !== "agent");
  const foreignKind = hits.find((hit) => String(hit.artifactKind) !== filteredArtifactKind);
  const rank = ids.indexOf(mustReach);
  const faults = [
    unordered >= 0 ? `score rises at hit ${unordered} (${scores[unordered - 1]} → ${scores[unordered]}) — the ranking is not ordered` : "",
    duplicate ? `\`${duplicate}\` appears twice — two catalog rows carry one capability id` : "",
    foreignAudience ? `\`${foreignAudience.capabilityId}\` is audience=${foreignAudience.audience}, but every published hit must be an agent projection` : "",
    foreignKind ? `\`${foreignKind.capabilityId}\` acts on \`${foreignKind.artifactKind}\`, but the search filtered for \`${filteredArtifactKind}\` — the filter is not honored` : "",
    rank < 0 ? `\`${mustReach}\` is not among the ${hits.length} hit(s) — the pinned verb is unreachable by search` : "",
  ].filter((fault) => fault.length > 0);
  return faults.length === 0 ? { ok: true, detail: `${hits.length} mutation hit(s) of \`${filteredArtifactKind}\`, scores ${scores[0]}…${scores[scores.length - 1]} monotonically non-increasing, ids unique, all audience=agent, \`${mustReach}\` at rank ${rank}` } : { ok: false, detail: faults.join("; ") };
}

function mcpStepFailure(step: string, detail: string, wire?: unknown): McpClientStep {
  return { step, ok: false, detail, wire };
}

/** 📣️ Prints one finished step immediately. A journey step can take minutes (a cold plugin guest,
 * a real inference), so a driver that only printed at the end would leave a hung step invisible —
 * exactly the failure mode this gate exists to diagnose. */
function announce(steps: McpClientStep[], step: McpClientStep): void {
  steps.push(step);
  console.log(`${step.ok ? "PASS" : "FAIL"}  ${step.step} — ${step.detail}`);
}

/** 🧪️ Builds the smallest input a capability's own published JSON Schema admits — every required
 * property filled with a value of its declared type, recursively for a required object (a
 * `#[dsl(block)]` payload like `setFrame.frame` publishes its own `required` list, and an empty `{}`
 * would be refused by the guest that decodes it). The catalog types action inputs per capability,
 * so an e2e that hardcoded one plugin's argument names would only ever exercise that plugin. */
export function minimalInputForSchema(schema: any): Record<string, unknown> {
  const properties = (schema?.properties ?? {}) as Record<string, any>;
  const required = (schema?.required ?? []) as string[];
  const input: Record<string, unknown> = {};
  for (const name of required) {
    const property = properties[name] ?? {};
    const type = Array.isArray(property.type) ? property.type[0] : property.type;
    if (Array.isArray(property.enum) && property.enum.length > 0) input[name] = property.enum[0];
    else if (type === "number" || type === "integer") input[name] = 0;
    else if (type === "boolean") input[name] = false;
    else if (type === "array") input[name] = [];
    else if (type === "object") input[name] = minimalInputForSchema(property);
    else input[name] = "";
  }
  return input;
}

/** 🧾️ The `RevisionStamp` shape every `action.prepare`/`action.invoke` report carries. */
type RevisionStampWire = { readonly artifactId?: string; readonly headEditId?: string; readonly cursor?: string };

function stampText(stamp: RevisionStampWire | undefined): string {
  return stamp ? `${stamp.artifactId ?? "<no artifact>"}@${stamp.headEditId ?? "<no head>"}/${stamp.cursor ?? "<no cursor>"}` : "<none>";
}

function revisionOf(reply: McpToolReply): RevisionStampWire | undefined {
  return reply.structuredContent?.expectedRevision as RevisionStampWire | undefined;
}

/** 🧊️ The WHOLE document an `artifact_snapshot` reply carries, as one comparable string. A `.spk`
 * `pack` is the GENESIS snapshot (`envelope.vcs.initial_snapshot.encode_pack()`) and never moves
 * again; every committed mutation lands in the `.spr` event log. Comparing `historyBasePackBase64` alone
 * therefore asserted something the format can never deliver — it read identical across a commit
 * that landed perfectly (measured 2026-09-22, slice CE3). */
function snapshotDocumentBase64(reply: McpToolReply): string {
  if (reply.isError === true) return "";
  const { historyBasePackBase64, sprBase64 } = untrustedContent(reply);
  return typeof historyBasePackBase64 === "string" && historyBasePackBase64 && typeof sprBase64 === "string" && sprBase64 ? `${historyBasePackBase64}.${sprBase64}` : "";
}

/** 📦️ Checks the whole-document media carrier against the persisted parent Pack and SPR. */
export function exportedDocumentMatchesSnapshotV1(contentBase64: string, snapshot: string): boolean {
  if (!snapshot) return false;
  const media = Buffer.from(contentBase64, "base64");
  const text = media.toString("utf8");
  if (media.toString("base64") !== contentBase64 || !text.startsWith("pk:")) return false;
  const encoded = text.slice(3), bytes = Buffer.from(encoded, "base64");
  if (bytes.toString("base64") !== encoded) return false;
  try {
    const archive = decodeDocumentArchiveBytes(bytes);
    return snapshot === Buffer.from(archive.parent_pack).toString("base64") + "." + Buffer.from(archive.parent_spr).toString("base64");
  } catch {
    return false;
  }
}

/** 🧷️ The document-authored content a reply carries — only ever inside its `untrusted` envelope
 * (`semio.mcp.untrusted-content/v1`); an empty record when the reply carries none. */
function untrustedContent(reply: McpToolReply): Record<string, unknown> {
  const envelope = reply.structuredContent?.untrusted as Record<string, any> | undefined;
  return envelope?.schema === "semio.mcp.untrusted-content/v1" ? ((envelope.content ?? {}) as Record<string, unknown>) : {};
}

/** 📄️ Walks one cursor-paginated list method exactly as a spec-strict client does: page one, then
 * every `nextCursor` until there is none. Bounded by a page cap so a server that ever returned a
 * non-advancing cursor fails this gate instead of hanging it. */
async function paginationWalk<T>(request: (params: Record<string,string>) => Promise<{ error?: unknown; result?: Readonly<Record<string,unknown>> }>, method: string, key: string, identify: (entry: any) => T): Promise<{ ok: boolean; detail: string; pages: number; visited: T[]; firstCursor?: string }> {
  const visited: T[] = [];
  const seenCursors = new Set<string>();
  let cursor: string | undefined;
  let firstCursor: string | undefined;
  let pages = 0;
  while (pages < 64) {
    const page = await request(cursor === undefined ? {} : { cursor });
    if (page.error) return { ok: false, detail: `${method} page ${pages + 1}: ${JSON.stringify(page.error)}`, pages, visited, firstCursor };
    const entries = page.result?.[key];
    if (!Array.isArray(entries)) return { ok: false, detail: `${method} returned no ${key} array`, pages, visited, firstCursor };
    visited.push(...entries.map(identify));
    pages += 1;
    const next = page.result?.nextCursor;
    if (next === undefined || next === null) return { ok: true, detail: `${pages} page(s)`, pages, visited, firstCursor };
    if (typeof next !== "string" || !next) return { ok: false, detail: `${method} returned an invalid cursor`, pages, visited, firstCursor };
    if (seenCursors.has(next)) return { ok: false, detail: `${method} repeated cursor ${next} — the walk would never terminate`, pages, visited, firstCursor };
    seenCursors.add(next);
    if (firstCursor === undefined) firstCursor = next;
    cursor = next;
  }
  return { ok: false, detail: `${method} did not finish within 64 pages`, pages, visited, firstCursor };
}

/** 🔎️ Reads the service contracts for an exact inference schema across every published result page. */
export async function listMcpInferenceDeclarationsV1(session: Pick<McpClientSessionV1,"call">, inferenceSchema: string) {
  return paginationWalk(async params => {
    const response = await session.call("inference_list", { inferenceSchema, ...params });
    return response.isError ? { error: response.structuredContent ?? "inference_list failed" } : { result: response.structuredContent };
  }, "inference_list", "declared", (row): Record<string,any> => row);
}

/** 🔭️ The artifact's CURRENT head, re-read live: `action.prepare` opens with a real `ReadHistory`
 * against the owning plugin and returns the head it saw as `expectedRevision`. That is the only
 * revision oracle a headless agent has for a PLUGIN-owned artifact (`artifact_open` knows the
 * gateway's own workspace documents, not a guest's), so undo/redo/rollback are verified against a
 * fresh live read rather than against the report that claimed the change. The preparation itself is
 * pure — it reads history and stages a handle, it never commits. */
async function headRevision(session: McpClientSessionV1, capabilityId: string, input: Record<string, unknown>,target:Readonly<Record<string,string>>,context:Readonly<Record<string,unknown>>): Promise<RevisionStampWire | undefined> {
  const probe = await session.call("action_prepare", { capabilityId, input,target,context });
  if (probe.isError === true) return undefined;
  const handle = probe.structuredContent?.preparedHandle as string | undefined;
  if (handle) await session.call("action_cancel", { preparedActionHandle: handle });
  return revisionOf(probe);
}

/** 🤝️ Drives the `repo` server exactly as `.mcp.json` launches it: handshake, resource listing and a
 * real read of `repo://goals` — the resource family the repo client exists to serve. */
export async function runRepoMcpClientJourney(repoRoot: string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl): Promise<readonly McpClientStep[]> {
  const entry = mcpServerEntries(repoRoot).repo;
  if (!entry) return [mcpStepFailure("repo: .mcp.json entry", "`.mcp.json` declares no `repo` server")];
  return withMcpClientSessionV1(invocation,phaseControl,{command:entry.command,args:[...entry.args],cwd:repoRoot,environment:{...process.env,...entry.env,...MCP_CLIENT_HARNESS_ENVIRONMENT}},async session=>{
  const steps: McpClientStep[] = [];
    const initialized = await session.request("initialize", { protocolVersion: MCP_CLIENT_PROTOCOL_VERSION, capabilities: { roots: { listChanged: false } }, clientInfo: { name: "semio-mcp-client-e2e", title: "semio MCP client e2e", version: "1" } });
    if (initialized.error) return [...steps, mcpStepFailure("repo: initialize", JSON.stringify(initialized.error))];
    await session.notify("notifications/initialized", {});
    announce(steps, { step: "repo: initialize", ok: true, detail: `server=${mcpJsonPathV1(initialized.result,["serverInfo","name"])}@${mcpJsonPathV1(initialized.result,["serverInfo","version"])} protocol=${initialized.result?.protocolVersion}`, wire: initialized.result });

    const resources = await session.request("resources/list", {});
    const uris = ((resources.result?.resources ?? []) as Array<{ uri: string }>).map((resource) => resource.uri).sort();
    announce(steps, { step: "repo: resources/list", ok: !resources.error && uris.includes("repo://goals"), detail: `${uris.length} resources: ${uris.join(", ")}`, wire: resources.result });

    const goals = await session.request("resources/read", { uri: "repo://goals" });
    const body = String(mcpJsonPathV1(goals.result,["contents",0,"text"]) ?? "");
    announce(steps, { step: REPO_MCP_CLIENT_TERMINAL_STEP_V1, ok: !goals.error && body.length > 0, detail: goals.error ? JSON.stringify(goals.error) : `${body.length} byte(s): ${body.slice(0, 120).replace(/\s+/g, " ")}`, wire: goals.result });
    return steps;
  });
}

/** 🚀️ Drives the `semio` (os gateway) server end to end as a real MCP client would — every step a
 * live JSON-RPC exchange with the process `.mcp.json` names, never an in-process call:
 * `initialize` → `tools/list` → the compiled catalog's own health → `capabilities_search` →
 * `artifact_create` → `action_prepare`/`action_invoke` of a discovered mutation →
 * `artifact_snapshot` (the mutation must be visible) → `history_undo` (it must be gone again) →
 * `inference_run` with its job progress and a cancel. `folder` binds the headless workspace; the
 * capability catalog comes from the explicit caller-selected application publication. */
export async function runOsMcpClientJourney(repoRoot: string, folder: string, pins: McpClientE2ePinsV1,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl): Promise<readonly McpClientStep[]> {
  const entry = mcpServerEntries(repoRoot).semio;
  if (!entry) return [mcpStepFailure("os: .mcp.json entry", "`.mcp.json` declares no `semio` server")];
  return withMcpClientSessionV1(invocation,phaseControl,{command:entry.command,args:[...entry.args,"--folder",folder,"--no-bridge","--auto-approve","all"],cwd:repoRoot,environment:{...process.env,...entry.env,...MCP_CLIENT_HARNESS_ENVIRONMENT}},(session,control)=>driveOsMcpClientSessionV1(session,pins,async()=>{
    const publication = takeMcpPluginCatalog(entry.args, repoRoot).env.SEMIO_PLUGIN_CATALOG;
    if (!publication) throw Error("The client journey requires an explicit native catalog publication");
    const nativeCatalog = readNativeCatalogV1(JSON.parse(readFileSync(join(publication, "🦀️catalog.json"), "utf8")));
    const owner = nativeCatalog.plugins.find(row => row.pluginId === pins.pluginId);
    if (!owner) throw Error("The selected plugin is absent from the native catalog");
    const { readNativeCallerAuthorityV1 } = await import("../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
    const { withComponentModelV1 } = await import("../🔌️plugin/📦️packages/🦀️rust/📦️model/👓️reading/🟦️.ts");
    const mode = readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode;
    return withComponentModelV1(repoRoot, invocation, { version: 1, mode, pluginId: pins.pluginId, cratePath: owner.cratePath }, control, async model => {
      const descriptor = JSON.parse(readFileSync(model.descriptor, "utf8"));
      return descriptor.manifest.apps.find((row: { id: string }) => row.id === pins.caller.appId);
    });
  }));
}

/** 🛑️ Requires live job progress before the SDK cancels and rereads both persisted document bytes. */
export async function verifyActiveInferenceCancellationV1(session: Pick<McpClientSessionV1, "call">, pins: McpClientE2ePinsV1, artifactId: string, onStep: (step: McpClientStep) => void): Promise<void> {
  const cancelArtifactId = `${artifactId}-active-cancel`;
  const candidate = await session.call("artifact_create", { artifactId: cancelArtifactId, kind: pins.inferenceArtifactKind, initial: pins.inferenceCancellationInitial });
  if (!artifactCreationSucceededV1(candidate, cancelArtifactId, pins.inferenceArtifactKind, pins.inferencePluginId)) {
    onStep(mcpStepFailure("os: active inference cancellation problem", JSON.stringify(candidate.structuredContent)));
    return;
  }
  const beforeCancel = await session.call("artifact_snapshot", { artifactId: cancelArtifactId });
  const submit = parseInferenceSubmitInput({ documentId: cancelArtifactId, inferenceSchema: pins.inferenceSchema, pluginId: pins.inferencePluginId, ...pins.inferenceLimits, revision: 0, documentGeneration: 1, cancellationId: cancelArtifactId });
  const submitted = await session.call("inference_submit", submit);
  const jobHandle = submitted.structuredContent?.jobHandle;
  const job = (reply: McpToolReply) => reply.structuredContent?.job as Record<string, unknown> | undefined;
  const jobId = job(submitted)?.jobId;
  const binding = { jobId, documentId: cancelArtifactId, serviceId: pins.inferenceSchema, artifactKind: pins.inferenceArtifactKind, pluginId: pins.inferencePluginId };
  const jobFrom = (reply: McpToolReply) => {
    const page = job(reply);
    return reply.isError !== true && reply.structuredContent?.jobHandle === jobHandle && Object.entries(binding).every(([field, value]) => page?.[field] === value) ? page : undefined;
  };
  if (typeof jobHandle !== "string" || !jobHandle || typeof jobId !== "string" || !jobId || !jobFrom(submitted)) {
    onStep(mcpStepFailure("os: active inference cancellation submit", JSON.stringify(submitted.structuredContent)));
    return;
  }
  const isActive = (job: Record<string, unknown> | undefined) => ["ACCEPTED", "RUNNING"].includes(String(job?.state ?? "").toUpperCase());
  const progressRows = (job: Record<string, unknown> | undefined) => Array.isArray(job?.progress) ? job.progress.length : 0;
  let nextEvent = 0;
  const observe = async (page: typeof submitted, waiting: (job: ReturnType<typeof jobFrom>) => boolean) => {
    const deadline = performance.now() + pins.inferenceLimits.maximumElapsedMilliseconds;
    for (let poll = 0;; poll++) {
      const current = jobFrom(page);
      const cursor = current?.nextCursor;
      if (typeof cursor !== "number" || !Number.isSafeInteger(cursor) || cursor < 0) break;
      nextEvent = Math.max(nextEvent, cursor);
      if (!waiting(current)) break;
      const remaining = deadline - performance.now();
      if (remaining <= 0) break;
      await delay(Math.min(remaining, 10 * 2 ** poll, 1_000));
      page = await session.call("inference_events", { jobHandle, after: nextEvent });
    }
    return page;
  };
  const page = await observe(submitted, job => isActive(job) && progressRows(job) === 0);
  const active = jobFrom(page);
  const observedActive = page.isError !== true && isActive(active) && progressRows(active) > 0;
  onStep({ step: "os: observe active progressing inference before cancel", ok: observedActive, detail: active ? `state=${String(active.state ?? "").toUpperCase()} progressRows=${progressRows(active)}` : "Reply did not identify the submitted inference job", wire: page.structuredContent });
  if (!active) return;
  const cancelled = await session.call("inference_cancel", { jobHandle });
  const terminal = await observe(cancelled, isActive);
  const cancelledJob = jobFrom(terminal);
  const afterCancel = await session.call("artifact_snapshot", { artifactId: cancelArtifactId });
  const originalDocument = snapshotDocumentBase64(beforeCancel);
  const unchanged = beforeCancel.isError !== true && afterCancel.isError !== true && originalDocument.length > 0 && originalDocument === snapshotDocumentBase64(afterCancel);
  onStep({
    step: OS_MCP_CLIENT_TERMINAL_STEP_V1,
    ok: observedActive && cancelled.isError !== true && terminal.isError !== true && inferenceCancellationVerdictV1(active, cancelledJob, unchanged),
    detail: cancelledJob ? `state=${cancelledJob.state} cancelRequested=${cancelledJob.cancelRequested} documentUnchanged=${unchanged}` : "Cancellation reply did not identify the submitted inference job",
    wire: terminal.structuredContent,
  });
}

export type McpClientDocumentPhaseV1 = "baseline" | "invoke" | "undo" | "redo" | "rollback";

/** ⏳️ Waits until a warming gateway announces the native catalog through `notifications/tools/list_changed`, giving up when its staging reports the server unavailable or the readiness deadline of the gateway schema passes. */
export async function awaitMcpNativeCatalogV1(session: Pick<McpClientSessionV1, "serverNotifications" | "stderrLines">): Promise<boolean> {
  const readiness = warmGatewayPolicy.definitions.ClientReadiness.const, deadline = performance.now() + readiness.maximumMilliseconds;
  while (performance.now() < deadline) {
    if (session.serverNotifications().some(row => row.method === "notifications/tools/list_changed")) return true;
    if (session.stderrLines().some(line => line.includes(readiness.unavailablePrefix))) return false;
    await delay(readiness.pollMilliseconds);
  }
  return false;
}

/** 🚀️ Measures the protocol journey through a held real stdio session and its selected app declaration. */
export async function driveOsMcpClientSessionV1(
  session: McpClientSessionV1,
  pins: McpClientE2ePinsV1,
  readApp: () => Promise<Parameters<typeof createHeadlessCallerSurfaceV1>[0] | undefined>,
  observeDocument?: (phase: McpClientDocumentPhaseV1, artifactId: string, input: unknown, packAndSpr: string) => void,
): Promise<readonly McpClientStep[]> {
  const steps: McpClientStep[] = [];
  const finish = () => requireMcpClientTerminalStepV1(steps, OS_MCP_CLIENT_TERMINAL_STEP_V1);
    const initialized = await session.request("initialize", { protocolVersion: MCP_CLIENT_PROTOCOL_VERSION, capabilities: { roots: { listChanged: false } }, clientInfo: { name: "semio-mcp-client-e2e", title: "semio MCP client e2e", version: "1" } });
    if (initialized.error) return [...steps, mcpStepFailure("os: initialize", JSON.stringify(initialized.error))];
    await session.notify("notifications/initialized", {});
    announce(steps, { step: "os: initialize", ok: true, detail: `server=${mcpJsonPathV1(initialized.result,["serverInfo","name"])}@${mcpJsonPathV1(initialized.result,["serverInfo","version"])} protocol=${initialized.result?.protocolVersion}`, wire: initialized.result });
    if (mcpJsonPathV1(initialized.result, ["serverInfo", "version"]) === "warming") {
      const started = performance.now(), ready = await awaitMcpNativeCatalogV1(session);
      announce(steps, { step: "os: warm gateway announces the native catalog", ok: ready, detail: ready ? `tools/list_changed after ${((performance.now() - started) / 1000).toFixed(1)} s` : session.stderrLines().slice(-8).join("\n") });
      if (!ready) return finish();
    }

    const [tools, resources, prompts] = await Promise.all([
      session.request("tools/list", {}),
      session.request("resources/list", {}),
      session.request("prompts/list", {}),
    ]);
    const toolNames = mcpJsonArrayV1(tools.result?.tools).map(tool => mcpJsonPathV1(tool, ["name"])).filter(name => typeof name === "string");
    const requiredTools = ["action_invoke", "action_prepare", "artifact_create", "artifact_open", "artifact_snapshot", "capabilities_search", "context_resolve", "history_undo", "inference_run", "job_cancel"];
    const missingTools = requiredTools.filter(name => !toolNames.includes(name));
    const resourceUris = mcpJsonArrayV1(resources.result?.resources).map(resource => mcpJsonPathV1(resource, ["uri"]));
    const promptNames = mcpJsonArrayV1(prompts.result?.prompts).map(prompt => mcpJsonPathV1(prompt, ["name"]));
    const toolsReady = !tools.error && missingTools.length === 0;
    const resourcesReady = !resources.error && resourceUris.includes("semio://workspace");
    const promptsReady = !prompts.error && promptNames.includes("explore_workspace");
    announce(steps, { step: "os: first tools/list", ok: toolsReady, detail: tools.error ? JSON.stringify(tools.error) : missingTools.length ? `Missing tools: ${missingTools.join(", ")}` : `${toolNames.length} tools, all ${requiredTools.length} required present`, wire: toolNames });
    announce(steps, { step: "os: first resources/list", ok: resourcesReady, detail: resources.error ? JSON.stringify(resources.error) : `${resourceUris.length} resources; workspace resource ${resourcesReady ? "present" : "absent"}`, wire: resourceUris });
    announce(steps, { step: "os: first prompts/list", ok: promptsReady, detail: prompts.error ? JSON.stringify(prompts.error) : `${promptNames.length} prompts; explore_workspace ${promptsReady ? "present" : "absent"}`, wire: promptNames });
    if (!toolsReady || !resourcesReady || !promptsReady) return finish();

    const context = await session.call("context_resolve", { locale: pins.caller.locale });
    const resolvedChannel = String(context.structuredContent?.channel ?? "");
    announce(steps, {
      step: "os: context_resolve pins the headless channel",
      ok: context.isError !== true && resolvedChannel === "headless",
      detail:
        context.isError === true
          ? JSON.stringify(context.structuredContent).slice(0, 240)
          : resolvedChannel === "headless"
            ? `channel=headless principal=${context.structuredContent?.principal} session=${context.structuredContent?.sessionId}`
            : `channel=${resolvedChannel || "<none>"} — this gate spawns with --no-bridge and must never resolve a live shell; a shell route means the offer was published anyway`,
      wire: context.structuredContent,
    });
    if (resolvedChannel !== "headless") return finish();

    const walk = await paginationWalk(params => session.request("tools/list", params), "tools/list", "tools", (tool: any) => String(tool.name));
    announce(steps, { step: "os: tools/list pagination walk", ok: walk.ok && walk.visited.join("\0") === toolNames.join("\0"), detail: walk.ok ? `${walk.pages} page(s), ${walk.visited.length} tool(s), order identical to the unpaged list` : walk.detail, wire: { pages: walk.pages, firstCursor: walk.firstCursor } });
    const foreignCursor = await session.request("tools/list", { cursor: "someone-elses-cursor" });
    announce(steps, { step: "os: tools/list rejects a foreign cursor", ok: foreignCursor.error?.code === -32602, detail: foreignCursor.error ? `code=${foreignCursor.error.code} ${foreignCursor.error.message}` : "a cursor this server never minted was ACCEPTED", wire: foreignCursor.error ?? foreignCursor.result });
    const resourcesWalk = await paginationWalk(params => session.request("resources/list", params), "resources/list", "resources", (resource: any) => String(resource.uri));
    const duplicateUris = resourcesWalk.visited.filter((uri, index) => resourcesWalk.visited.indexOf(uri) !== index);
    announce(steps, { step: "os: resources/list pagination + unique URIs", ok: resourcesWalk.ok && duplicateUris.length === 0, detail: resourcesWalk.ok ? `${resourcesWalk.pages} page(s), ${resourcesWalk.visited.length} resource(s), ${duplicateUris.length} duplicate URI(s)` : resourcesWalk.detail, wire: duplicateUris });

    const search = await session.call("capabilities_search", { query: "edit the document" });
    const results = (search.structuredContent?.results ?? []) as Array<Record<string, any>>;
    announce(steps, { step: "os: capabilities_search", ok: search.isError !== true && results.length > 0, detail: `isError=${search.isError === true} hits=${results.length}${results[0] ? ` first=${results[0].capabilityId}` : " — the compiled catalog exposes no plugin capability"}`, wire: results.slice(0, 5) });

    const catalogFaults = session.stderrLines().filter((line) => line.includes("catalog compile failed") || line.includes("skipping plugin"));
    announce(steps, { step: "os: capability catalog health", ok: catalogFaults.length === 0, detail: catalogFaults.length === 0 ? "catalog compiled with zero skips and zero duplicate ids" : `${catalogFaults.length} diagnostic(s), first: ${catalogFaults[0]?.slice(0, 160)}`, wire: catalogFaults });

    const artifactId = `mcp-client-e2e-${Date.now().toString(36)}`;
    const created = await session.call("artifact_create", { artifactId, kind: "os.agent.probe/v1", initial: { note: "created by the MCP client e2e" } });
    const probeCommitted = artifactCreationSucceededV1(created,artifactId,"os.agent.probe/v1");
    announce(steps, { step: "os: artifact_create", ok: probeCommitted, detail: created.isError === true ? JSON.stringify(created.structuredContent) : `artifactId=${created.structuredContent?.artifactId} contentStamp=${mcpJsonPathV1(created.structuredContent,["contentStamp","contentSha256"]) ?? "<none>"}`, wire: created.structuredContent });
    if (!probeCommitted) return finish();

    const opened = await session.call("artifact_open", { artifactId });
    announce(steps, { step: "os: artifact_open", ok: opened.isError !== true, detail: opened.isError === true ? JSON.stringify(opened.structuredContent) : `kind=${opened.structuredContent?.kind} sizeBytes=${opened.structuredContent?.sizeBytes}`, wire: opened.structuredContent });

    const mutations = await session.call("capabilities_search", { query: pins.searchQuery, kind: ["mutation"], artifactKind: pins.artifactKind });
    const mutationHits = (mutations.structuredContent?.results ?? []) as Array<Record<string, any>>;
    const ranking = capabilitySearchRankingVerdict(mutationHits, pins.capabilityId, pins.artifactKind);
    announce(steps, { step: "os: capabilities_search ranking properties", ok: mutations.isError !== true && ranking.ok, detail: mutations.isError === true ? JSON.stringify(mutations.structuredContent).slice(0, 240) : ranking.detail, wire: mutationHits.slice(0, 5) });

    const described = await session.call("capabilities_describe", { capabilityId: pins.capabilityId });
    const inputSchema = described.structuredContent?.inputSchema ?? mcpJsonPathV1(described.structuredContent,["capability","inputSchema"]);
    const input = minimalInputForSchema(inputSchema);
    const describedKind = String(described.structuredContent?.artifactKind ?? mcpJsonPathV1(described.structuredContent,["capability","artifactKind"]) ?? "");
    announce(steps, {
      step: "os: capabilities_describe (the pinned verb)",
      ok: described.isError !== true && describedKind === pins.artifactKind,
      detail:
        described.isError === true
          ? `${pins.capabilityId}: ${JSON.stringify(described.structuredContent).slice(0, 240)}`
          : describedKind === pins.artifactKind
            ? `${pins.capabilityId} artifactKind=${describedKind} input=${JSON.stringify(input).slice(0, 120)}`
            : `${pins.capabilityId} is typed against \`${describedKind || "<none>"}\`, not the pinned \`${pins.artifactKind}\``,
      wire: described.structuredContent,
    });

    const typedKind = pins.artifactKind;
    const typedArtifactId = `${artifactId}-typed`;
    const observe = (phase: McpClientDocumentPhaseV1, packAndSpr: string) => observeDocument?.(phase, typedArtifactId, input, packAndSpr);
    const typedCreated = await session.call("artifact_create", { artifactId: typedArtifactId, kind: typedKind });
    const typedCommitted = artifactCreationSucceededV1(typedCreated,typedArtifactId,typedKind,pins.pluginId);
    announce(steps, { step: "os: artifact_create (a real plugin artifact kind)", ok: typedCommitted, detail: typedCreated.isError === true ? `kind=${typedKind}: ${JSON.stringify(typedCreated.structuredContent).slice(0, 260)}` : `artifactId=${typedArtifactId} kind=${typedCreated.structuredContent?.kind} pluginId=${typedCreated.structuredContent?.pluginId} sizeBytes=${typedCreated.structuredContent?.sizeBytes}`, wire: typedCreated.structuredContent });

    if (!typedCommitted) return finish();
    const reopened = await session.call("artifact_open", {artifactId:typedArtifactId});
    const openedDocument = reopened.structuredContent;
    const ownerMatches = reopened.isError !== true && openedDocument?.artifactId === typedArtifactId && openedDocument.artifactKind === typedKind
      && mcpJsonPathV1(openedDocument, ["sessionDocument", "pluginId"]) === pins.pluginId
      && mcpJsonPathV1(openedDocument, ["sessionDocument", "appId"]) === pins.caller.appId;
    announce(steps, {step:"os: reopen the created artifact with its declared editor",ok:ownerMatches,detail:typedArtifactId,wire:openedDocument});
    if (!ownerMatches) return finish();

    const app = await readApp();
    if (!app) throw Error("Published caller app required");
    const surface=createHeadlessCallerSurfaceV1(app,{sessionId:String(context.structuredContent?.sessionId??""),principal:String(context.structuredContent?.principal??""),artifactId:typedArtifactId,pluginId:pins.pluginId,windowId:`mcp-caller-${randomUUID()}`},pins.caller);
    const target=surface.target;
    announce(steps,{step:"os: establish programmatic headless caller surface",ok:true,detail:`session=${surface.sessionId} artifact=${surface.artifactId} app=${app.id}; caller-owned virtual window ${surface.context.windowId}; no mounted UI asserted`,wire:surface});

    const exportTarget = typedArtifactId;
    const exported = await session.call("artifact_export", { artifactId: exportTarget, format: "artifact:out" });
    const exportedBase64 = String(untrustedContent(exported).contentBase64 ?? "");
    const beforeSnapshot = await session.call("artifact_snapshot", { artifactId: typedArtifactId });
    const documentBefore = snapshotDocumentBase64(beforeSnapshot);
    announce(steps, { step: "os: artifact_export", ok: exported.isError !== true && exportedBase64.length > 0, detail: exported.isError === true ? `${exportTarget}: ${JSON.stringify(exported.structuredContent).slice(0, 300)}` : `artifactId=${exportTarget} port=${exported.structuredContent?.format} base64Bytes=${exportedBase64.length} (inside untrusted) declaredFormats=${JSON.stringify(exported.structuredContent?.declaredExportFormats ?? [])}`, wire: { ...exported.structuredContent, untrusted: { provenance: (exported.structuredContent?.untrusted as any)?.provenance, contentBase64: `${exportedBase64.slice(0, 32)}…` } } });

    const packBefore = String(untrustedContent(beforeSnapshot).packBase64 ?? "");
    announce(steps, { step: "os: exported archive matches the persisted document", ok: exported.structuredContent?.artifactId === typedArtifactId && exported.structuredContent?.format === "artifact:out" && exportedDocumentMatchesSnapshotV1(exportedBase64, documentBefore), detail: typedArtifactId });
    observe("baseline", documentBefore);

    const prepared = await session.call("action_prepare", { capabilityId: pins.capabilityId, input,target,context:surface.context });
    const baselineRevision = revisionOf(prepared);
    announce(steps, { step: "os: the prepared revision names the ARTIFACT, not the plugin", ok: baselineRevision?.artifactId === typedArtifactId, detail: `revision.artifactId=${baselineRevision?.artifactId ?? "<none>"} artifact_create used ${typedArtifactId} (pinned plugin is ${pins.pluginId})`, wire: baselineRevision });
    announce(steps, { step: "os: action_prepare", ok: prepared.isError !== true, detail: prepared.isError === true ? `${pins.capabilityId} input=${JSON.stringify(input)}: ${JSON.stringify(prepared.structuredContent).slice(0, 260)}` : `handle=${prepared.structuredContent?.preparedHandle} baseline=${stampText(baselineRevision)}`, wire: prepared.structuredContent });
    if (prepared.isError === true) return finish();

    const watchedArtifact = baselineRevision?.artifactId ?? artifactId;
    const watchedUri = `semio://artifact/${watchedArtifact}`;
    const subscribed = await session.request("resources/subscribe", { uri: watchedUri });
    announce(steps, { step: "os: resources/subscribe", ok: !subscribed.error, detail: subscribed.error ? `${watchedUri}: ${JSON.stringify(subscribed.error)}` : `subscribed to ${watchedUri}`, wire: subscribed.result });
    const unknownSubscribe = await session.request("resources/subscribe", { uri: "semio://there-is-no-such-resource" });
    announce(steps, { step: "os: resources/subscribe refuses an unknown URI", ok: Boolean(unknownSubscribe.error), detail: unknownSubscribe.error ? `code=${unknownSubscribe.error.code} ${unknownSubscribe.error.message.slice(0, 120)}` : "an unserveable URI was accepted into a silent forever-wait", wire: unknownSubscribe.error ?? unknownSubscribe.result });
    const notificationsBefore = session.serverNotifications().length;

    const invoked = await session.call("action_invoke", { preparedActionHandle: prepared.structuredContent?.preparedHandle });
    const undoToken = invoked.structuredContent?.undoToken as string | undefined;
    const revisionBefore = invoked.structuredContent?.revisionBefore as RevisionStampWire | undefined;
    const revisionAfter = invoked.structuredContent?.revisionAfter as RevisionStampWire | undefined;
    announce(steps, { step: "os: action_invoke (a real mutation)", ok: invoked.isError !== true && invoked.structuredContent?.status === "SUCCEEDED" && revisionAfter?.headEditId !== undefined && revisionAfter?.headEditId !== revisionBefore?.headEditId, detail: invoked.isError === true ? JSON.stringify(invoked.structuredContent).slice(0, 300) : `status=${invoked.structuredContent?.status} ${stampText(revisionBefore)} → ${stampText(revisionAfter)} undoToken=${undoToken ?? "<none>"}`, wire: invoked.structuredContent });

    const updates = session.serverNotifications().slice(notificationsBefore).filter((envelope) => envelope.method === "notifications/resources/updated");
    const updatedUris = updates.map((envelope) => String((envelope.params as any)?.uri ?? ""));
    announce(steps, { step: "os: notifications/resources/updated after the commit", ok: updatedUris.includes(watchedUri), detail: updatedUris.includes(watchedUri) ? `${updates.length} update(s), including ${watchedUri}` : `${updates.length} update(s), none naming ${watchedUri}: ${updatedUris.join(", ") || "<none>"}`, wire: updatedUris });
    const unsubscribed = await session.request("resources/unsubscribe", { uri: watchedUri });
    announce(steps, { step: "os: resources/unsubscribe", ok: !unsubscribed.error, detail: unsubscribed.error ? JSON.stringify(unsubscribed.error) : `unsubscribed from ${watchedUri}`, wire: unsubscribed.result });

    const afterSnapshot = await session.call("artifact_snapshot", { artifactId: typedArtifactId });
    const packAfter = String(untrustedContent(afterSnapshot).packBase64 ?? "");
    const afterEnvelope = afterSnapshot.structuredContent?.untrusted as Record<string, any> | undefined;
    announce(steps, { step: "os: artifact_snapshot (the created artifact)", ok: afterSnapshot.isError !== true && Number(afterSnapshot.structuredContent?.packBytes ?? 0) > 0 && packAfter.length > 0, detail: afterSnapshot.isError === true ? `${typedArtifactId}: ${JSON.stringify(afterSnapshot.structuredContent).slice(0, 300)}` : `artifactId=${typedArtifactId} packBytes=${afterSnapshot.structuredContent?.packBytes} sprBytes=${afterSnapshot.structuredContent?.sprBytes} untrusted.source=${afterEnvelope?.provenance?.source} authors=${afterEnvelope?.provenance?.authors?.kind}`, wire: { ...afterSnapshot.structuredContent, untrusted: { provenance: afterEnvelope?.provenance, packBase64: `${packAfter.slice(0, 32)}…` } } });
    const documentAfter = snapshotDocumentBase64(afterSnapshot);
    observe("invoke", documentAfter);
    announce(steps, { step: "os: the snapshot shows the mutation", ok: documentBefore.length > 0 && documentAfter.length > 0 && documentAfter !== documentBefore, detail: documentBefore.length === 0 ? `the pre-mutation snapshot answered no bytes: ${JSON.stringify(beforeSnapshot.structuredContent).slice(0, 200)}` : documentAfter === documentBefore ? `${typedArtifactId} is byte-identical across the commit (pack ${packAfter.length}, spr ${String(untrustedContent(afterSnapshot).sprBase64 ?? "").length} base64 chars) — the snapshot is reading a frozen row, not the document the mutation went to` : `${documentBefore.length} → ${documentAfter.length} base64 chars across the commit (pack ${packBefore.length} → ${packAfter.length}, spr ${String(untrustedContent(beforeSnapshot).sprBase64 ?? "").length} → ${String(untrustedContent(afterSnapshot).sprBase64 ?? "").length})`, wire: { before: documentBefore.slice(0, 24), after: documentAfter.slice(0, 24) } });

    const headAfterInvoke = await headRevision(session, pins.capabilityId, input,target,surface.context);
    announce(steps, { step: "os: live head advanced", ok: headAfterInvoke !== undefined && headAfterInvoke.headEditId === revisionAfter?.headEditId && headAfterInvoke.headEditId !== baselineRevision?.headEditId, detail: `re-read head ${stampText(headAfterInvoke)} (baseline ${stampText(baselineRevision)}, invoke reported ${stampText(revisionAfter)})`, wire: headAfterInvoke });

    if (!undoToken) {
      announce(steps, mcpStepFailure("os: history_undo (mutation reverted)", "action_invoke minted no undoToken — nothing to undo", invoked.structuredContent));
      return finish();
    }
    const undone = await session.call("history_undo", { undoToken });
    const headAfterUndo = await headRevision(session, pins.capabilityId, input,target,surface.context);
    const documentAfterUndo = snapshotDocumentBase64(await session.call("artifact_snapshot", { artifactId: typedArtifactId }));
    observe("undo", documentAfterUndo);
    const undoWarnings = (undone.structuredContent?.warnings ?? []) as string[];
    const undoJournalChanged = documentAfterUndo.length > 0 && documentAfterUndo !== documentAfter;
    announce(steps, { step: "os: history_undo (mutation reverted)", ok: undone.isError !== true && Number(undone.structuredContent?.members ?? 0) > 0 && undoWarnings.length === 0 && headAfterUndo?.headEditId === baselineRevision?.headEditId && undoJournalChanged, detail: undone.isError === true ? JSON.stringify(undone.structuredContent).slice(0, 300) : `members=${undone.structuredContent?.members} warnings=${undoWarnings.join(" / ").slice(0, 200)} head ${stampText(headAfterUndo)} (baseline ${stampText(baselineRevision)}) journalChanged=${undoJournalChanged}`, wire: undone.structuredContent });

    const redone = await session.call("history_redo", { undoToken });
    const headAfterRedo = await headRevision(session, pins.capabilityId, input,target,surface.context);
    const documentAfterRedo = snapshotDocumentBase64(await session.call("artifact_snapshot", { artifactId: typedArtifactId }));
    observe("redo", documentAfterRedo);
    const redoWarnings = (redone.structuredContent?.warnings ?? []) as string[];
    const redoJournalChanged = documentAfterRedo.length > 0 && documentAfterRedo !== documentAfterUndo;
    announce(steps, { step: "os: history_redo (mutation restored)", ok: redone.isError !== true && Number(redone.structuredContent?.members ?? 0) > 0 && redoWarnings.length === 0 && headAfterRedo?.headEditId !== undefined && headAfterRedo.headEditId !== baselineRevision?.headEditId && redoJournalChanged, detail: redone.isError === true ? JSON.stringify(redone.structuredContent).slice(0, 300) : `members=${redone.structuredContent?.members} warnings=${redoWarnings.join(" / ").slice(0, 200)} head ${stampText(headAfterRedo)} (undone head was ${stampText(headAfterUndo)}) journalChanged=${redoJournalChanged}`, wire: redone.structuredContent });

    const noChangePrepared = await session.call("action_prepare", { capabilityId: pins.noChangeCapabilityId, input: {},target,context:surface.context });
    const noChange = noChangePrepared.isError === true ? noChangePrepared : await session.call("action_invoke", { preparedActionHandle: noChangePrepared.structuredContent?.preparedHandle });
    const noChangeWarnings = (noChange.structuredContent?.warnings as string[] | undefined) ?? [];
    announce(steps, {
      step: "os: an action that changes nothing answers no-change, never INTERNAL",
      ok: noChange.isError !== true && noChange.structuredContent?.status === "SUCCEEDED" && noChangeWarnings.some((warning) => warning.startsWith("no-change:")) && JSON.stringify(noChange.structuredContent?.revisionAfter) === JSON.stringify(noChange.structuredContent?.revisionBefore) && noChange.structuredContent?.undoToken == null,
      detail: noChange.isError === true ? `${pins.noChangeCapabilityId}: ${JSON.stringify(noChange.structuredContent).slice(0, 300)}` : `status=${noChange.structuredContent?.status} opsCount=${JSON.stringify(mcpJsonPathV1(noChangePrepared.structuredContent,["preview","opsCount"]))} warnings=${noChangeWarnings.join(" / ").slice(0, 120)} undoToken=${noChange.structuredContent?.undoToken ?? "none"}`,
      wire: noChange.structuredContent,
    });

    const sagaMember = await session.call("action_prepare", { capabilityId: pins.capabilityId, input,target,context:surface.context });
    const memberHandle = clientActionHandleV1(sagaMember, "preparedHandle");
    if (!memberHandle) {
      announce(steps, mcpStepFailure("os: action_prepare (transaction member)", JSON.stringify(sagaMember.structuredContent ?? sagaMember).slice(0, 300), sagaMember));
      return finish();
    }
    const began = await session.call("transaction_begin", { preparedHandles: [memberHandle] });
    const transactionHandle = clientActionHandleV1(began, "transactionHandle");
    announce(steps, { step: "os: transaction_begin", ok: Boolean(transactionHandle), detail: transactionHandle ? `transactionHandle=${transactionHandle}` : JSON.stringify(began.structuredContent ?? began).slice(0, 300), wire: began.structuredContent });
    if (!transactionHandle) return finish();
    const rolledBack = await session.call("transaction_rollback", { transactionHandle });
    const headAfterRollback = await headRevision(session, pins.capabilityId, input,target,surface.context);
    const documentAfterRollback = snapshotDocumentBase64(await session.call("artifact_snapshot", { artifactId: typedArtifactId }));
    observe("rollback", documentAfterRollback);
    const rollbackBytesUnchanged = documentAfterRedo.length > 0 && documentAfterRedo === documentAfterRollback;
    announce(steps, { step: "os: transaction_rollback (no change)", ok: rolledBack.isError !== true && headAfterRollback?.headEditId === headAfterRedo?.headEditId && rollbackBytesUnchanged, detail: rolledBack.isError === true ? JSON.stringify(rolledBack.structuredContent).slice(0, 300) : `rolledBack=${rolledBack.structuredContent?.rolledBack} head ${stampText(headAfterRollback)} bytesUnchanged=${rollbackBytesUnchanged}`, wire: rolledBack.structuredContent });

    const listed = await listMcpInferenceDeclarationsV1(session, pins.inferenceSchema);
    const declared = listed.visited;
    const service = declared.find((row) => row.artifactKind === pins.inferenceArtifactKind && row.inferenceSchema === pins.inferenceSchema && (row.contributor ?? row.owner) === pins.inferencePluginId);
    const contract = service?.payload as Record<string, any> | undefined;
    const contractOk = typeof contract?.payloadSchemaId === "string" && typeof contract?.inputSchema === "string" && contract.inputSchema.length > 0;
    announce(steps, { step: "os: inference_list declares the pinned service", ok: listed.ok && service !== undefined && contractOk, detail: !listed.ok ? listed.detail : service ? `${declared.length} declared inference(s), including ${pins.inferenceArtifactKind}/${pins.inferenceSchema} by ${service.contributor || service.owner}${contractOk ? `, contract ${contract?.payloadSchemaId} (binds \`${contract?.artifactBinding?.field ?? "<none>"}\`, ${String(contract?.inputSchema ?? "").length} B input schema)` : ", publishing NO payload contract — a client cannot know what to send"}` : `${declared.length} declared inference(s), none of them ${pins.inferenceArtifactKind}/${pins.inferenceSchema}: ${declared.map((row) => `${row.artifactKind}/${row.inferenceSchema}`).join(", ")}`, wire: declared.slice(0, 8) });
    if (!listed.ok || !service || !contractOk) return finish();
    const inferenceArtifactId = `${artifactId}-inference`;
    const inferenceArtifact = await session.call("artifact_create", { artifactId: inferenceArtifactId, kind: pins.inferenceArtifactKind,initial:pins.inferenceInitial });
    const inferenceCommitted = artifactCreationSucceededV1(inferenceArtifact,inferenceArtifactId,pins.inferenceArtifactKind,pins.inferencePluginId);
    announce(steps,{step:"os: create declared inference problem",ok:inferenceCommitted,detail:inferenceArtifactId,wire:inferenceArtifact.structuredContent});
    if(!inferenceCommitted)return finish();
    const binding={artifactKind:pins.inferenceArtifactKind,inferenceSchema:pins.inferenceSchema,pluginId:pins.inferencePluginId,artifactId:inferenceArtifactId};
    const request=parseInferenceRunInput({inferenceSchema:binding.inferenceSchema,pluginId:binding.pluginId,artifactId:binding.artifactId,...pins.inferenceLimits,revision:0,documentGeneration:1,cancellationId:`${artifactId}-solve`});
    const progressToken = `m5b-${Date.now().toString(36)}`;
    const progressBefore = session.serverNotifications().length;
    const inferenceEnvelope = await session
      .request("tools/call", { name: "inference_run", arguments: request, _meta: { progressToken } })
;
    const inference = (inferenceEnvelope.error ? { isError: true, structuredContent: { code: `JSONRPC_${inferenceEnvelope.error.code}`, message: inferenceEnvelope.error.message } } : (inferenceEnvelope.result ?? {})) as McpToolReply;
    const progressRows = session.serverNotifications().slice(progressBefore).filter((envelope) => envelope.method === "notifications/progress" && (envelope.params as any)?.progressToken === progressToken);
    announce(steps, { step: "os: notifications/progress for _meta.progressToken", ok: progressRows.length > 0, detail: progressRows.length > 0 ? `${progressRows.length} progress row(s), last progress=${(progressRows[progressRows.length - 1]?.params as any)?.progress}` : `no progress notification carried token ${progressToken} — the job reported none, or the push is not wired`, wire: progressRows.map((envelope) => envelope.params) });
    const jobId = (inference.structuredContent?.jobId ?? (inference.structuredContent?.details as Record<string, unknown> | undefined)?.jobId) as string | undefined;
    let outputSchema:unknown;
    try{outputSchema=JSON.parse(String(contract?.outputSchema??""));}catch{announce(steps,mcpStepFailure("os: typed inference output","Declared service has no readable output schema"));return finish();}
    const verdict=inferenceClientVerdictV1(inference,binding,outputSchema);
    const semanticSchema={type:"object",required:Object.keys(pins.inferenceExpectedOutput),properties:Object.fromEntries(Object.entries(pins.inferenceExpectedOutput).map(([name,value])=>[name,{const:value}]))};
    const semanticFaults=verdict.ok?validateJsonSchemaSubset(semanticSchema,(inference.structuredContent?.untrusted as { content?: unknown } | undefined)?.content):[];
    announce(steps, { step: "os: inference_run produces the declared solution", ok: verdict.ok&&semanticFaults.length===0, detail: `${verdict.detail}${semanticFaults.length?`; ${semanticFaults.join("; ")}`:""}`, wire: inference.structuredContent });

    const jobHandle = inference.structuredContent?.jobHandle as string | undefined;
    if (jobId && jobHandle) {
      const progress = await session.call("job_get", { jobHandle });
      announce(steps, { step: "os: inference job terminal success", ok: inferenceJobSnapshotMatchesV1(progress, inference.structuredContent), detail: `requested job=${jobId} returned job=${progress.structuredContent?.jobId} status=${progress.structuredContent?.status}`, wire: progress.structuredContent });
    } else {
      announce(steps, mcpStepFailure("os: inference job progress", "inference_run minted no job handle", inference.structuredContent));
    }

    await verifyActiveInferenceCancellationV1(session, pins, artifactId, step => announce(steps, step));
    return finish();
}

/** 🏁️ A journey with no recorded failure still owes its required terminal result. */
export function requireMcpClientTerminalStepV1(steps: readonly McpClientStep[], terminal: string): readonly McpClientStep[] {
  if (steps.some(step => !step.ok || step.step === terminal)) return steps;
  return [...steps, mcpStepFailure(terminal, "The journey ended before reaching its required terminal result")];
}

/** 🏁️ Both `.mcp.json` servers, one report. Returns every step so a caller can print the table and
 * exit non-zero on the first red — the gate never summarises a failure away. */
export async function runMcpClientEndToEnd(repoRoot: string, folder: string, pins: McpClientE2ePinsV1,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl): Promise<readonly McpClientStep[]> {
  const os = await runOsMcpClientJourney(repoRoot, folder, pins,invocation,phaseControl);
  const repo = await runRepoMcpClientJourney(repoRoot,invocation,phaseControl);
  return [...os, ...requireMcpClientTerminalStepV1(repo, REPO_MCP_CLIENT_TERMINAL_STEP_V1)];
}
//#endregion 🔖️ClientEndToEnd

//#region 🔖️GatewaySourceTree
/** 🌳️ The library roots of the producer crates the gateway splits into (`semio-os-mcp-*` plus the `semio-os-mcp` facade); each one mounts the module files it owns, so the gateway's whole Rust text is the union of their module trees. */
export const MCP_GATEWAY_CRATE_ROOTS: readonly string[] = [
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧱️foundation/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧰️capabilities/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔌️channel-port/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧶️bridge-codec/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪢️bridge-session/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🙋️consent/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔬️probe-document/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🌐️inference-hub/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔗️hub-pair/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🌍️hub-remote/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧲️channel-routing/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔭️inference-tools/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧳️gateway-tools/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎯️server/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📮️http-transport/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/🦀️.rs",
];

/** 📦️ Every cargo package the gateway splits into: the `semio-os-mcp` facade (library, binary and integration laws) and its producer crates. Native test routes run all of them. */
export const MCP_GATEWAY_PACKAGES: readonly string[] = [
  "semio-os-mcp",
  "semio-os-mcp-foundation",
  "semio-os-mcp-wire",
  "semio-os-mcp-schema",
  "semio-os-mcp-catalog",
  "semio-os-mcp-capabilities",
  "semio-os-mcp-port",
  "semio-os-mcp-bridge-codec",
  "semio-os-mcp-bridge",
  "semio-os-mcp-consent",
  "semio-os-mcp-probe-document",
  "semio-os-mcp-plugin-runtime",
  "semio-os-mcp-inference-hub",
  "semio-os-mcp-hub-pair",
  "semio-os-mcp-hub-remote",
  "semio-os-mcp-shell-channel",
  "semio-os-mcp-routing",
  "semio-os-mcp-dispatch",
  "semio-os-mcp-workspace",
  "semio-os-mcp-tools-inference",
  "semio-os-mcp-tools-gateway",
  "semio-os-mcp-server",
  "semio-os-mcp-http-transport",
];

/** 📖️ Reads the gateway's whole production Rust text as the one text the unsplit crate held: every module file below `🌉️mcp` outside the test, generated and package directories, in path order. A crate root mounts its sibling module files from outside its own directory, so the tree reader cannot follow them; the directory walk is the single enumeration instead. */
export function readMcpGatewaySource(repoRoot: string, readFile: (path: string) => string = (path) => readFileSync(path, "utf8")): string {
  const skipped = new Set(["🧪️tests", "🤖️generated", "📦️packages", "dist", "node_modules"]);
  const files: string[] = [];
  const walk = (directory: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true }).sort((left, right) => (left.name < right.name ? -1 : left.name > right.name ? 1 : 0))) {
      if (entry.isDirectory()) {
        if (!skipped.has(entry.name)) walk(join(directory, entry.name));
      } else if (entry.name.endsWith(".rs")) files.push(join(directory, entry.name));
    }
  };
  walk(join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp"));
  return files.map((file) => readFile(file)).join("\n");
}
//#endregion 🔖️GatewaySourceTree
