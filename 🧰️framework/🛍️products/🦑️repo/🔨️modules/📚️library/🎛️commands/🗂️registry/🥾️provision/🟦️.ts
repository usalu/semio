import { readFileSync, statSync, lstatSync, realpathSync } from "node:fs";
import { createHash } from "node:crypto";
import { withArtifactReadFileSyncV1 } from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import { join, resolve } from "node:path";
import { advanceScriptInvocation, SCRIPT_PROCESS_INVOCATION_ENV, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isRepoErrorV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { pythonEnvironmentMissingV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import { resolveBuildHelpLanguageV1 } from "../../../🏗️build/⚙️operations/📖️help/🟦️.ts";
import { currentDependencyStampV1, dependencyStampBypassedV1, dependencyStampMessageV1, readDependencyStampV1, sealDependencyStampV1 } from "./🧷️stamp/🟦️.ts";
import { compilerPlacementFromArgumentsV1, issuedCompilerPlacementV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🟦️.ts";
import placementSchema from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🧬️schema/🔣️.json" with {type:"json"};
import { rootCommandRequirementV1, type RootCommandGateV1, type RootCommandRegistryV1, type RootCommandV1 } from "../🟦️.ts";

/** 🔌️ The effects of provisioning, replaceable by a law that must not install anything. */
export type DependencyProvisionPortsV1 = Readonly<{
  available(root: string, requires?: "dependencies" | "staged"): boolean;
  run(command: string, args: readonly string[], cwd: string, label: string, environment: Readonly<Record<string, string | undefined>>, signal: AbortSignal): Promise<void>;
  write(line: string): void;
  now(): number;
  stamp?: Readonly<{ key(root: string): Readonly<{ key: string; source: string }> | undefined; sealed(root: string): string | undefined | Promise<string | undefined>; seal(root: string, key: string): void | Promise<void> }>;
}>;

/** 🏃️ Runs the owner of provisioning as an owned child: its output is prefixed and goes to stderr like every line of the gate, because stdout belongs to the command that follows (an MCP server speaks JSON-RPC on it); its progress repeats every 10 s, and cancellation ends its process tree. */
export const dependencyProvisionPortsV1: DependencyProvisionPortsV1 = {
  available: (root, requires) => (statSync(join(root, "node_modules"), { throwIfNoEntry: false })?.isDirectory() ?? false) && (requires === "staged" || !pythonEnvironmentMissingV1(root)),
  run: (command, args, cwd, label, environment, signal) => runOwnedCommand(command, [...args], cwd, label, 0, { env: environment, signal, outputStyle: "stream", stdout: "stderr" }),
  write: (line) => console.error(line),
  now: () => Date.now(),
  stamp: { key: currentDependencyStampV1, sealed: readDependencyStampV1, seal: sealDependencyStampV1 },
};

const launcherRegistryRelativeV1 = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";

type DependencyCompilerPlacementV1="registered"|"repository";

/** 🚪️ The command line of `repo dependencies ensure` through the sealed door entry the launcher registry names. */
export function provisionCommandLineV1(root: string, placement: DependencyCompilerPlacementV1 = "registered"): readonly string[] {
  const { script, prefix } = (JSON.parse(readFileSync(join(root, launcherRegistryRelativeV1), "utf8")) as { implementation: { entries: { build: { script: string; prefix: readonly string[] } } } }).implementation.entries.build;
  return [join(root, script), ...prefix, "dependencies", "ensure", ...placement==="repository"?[placementSchema.definitions.Protocol.const.flag]:[]];
}

const ENVELOPE_VARIABLES: readonly string[] = [SCRIPT_PROCESS_INVOCATION_ENV, "SEMIO_SCRIPT_POLICY", "SEMIO_SCRIPT_CAPABILITIES"];

/** 🪪️ Whether the build CLI issued this invocation for the selected workspace. */
export function buildOwnedInvocationV1(root: string, invocation: ScriptInvocation): boolean {
  const owned = invocation.capabilities as Readonly<{ workspaceRoot?: unknown; repositoryRoot?: unknown }>;
  return [owned.workspaceRoot, owned.repositoryRoot].some((value) => typeof value === "string" && resolve(value) === resolve(root));
}

/** 🧹️ The environment of the provisioning child: a fresh build CLI birth, never the envelope of this process. */
export function provisionEnvironmentV1(environment: Readonly<Record<string, string | undefined>>): Record<string, string | undefined> {
  return Object.fromEntries(Object.entries(environment).filter(([key]) => !ENVELOPE_VARIABLES.includes(key)));
}

type ActiveDependencyFlightV1={controller:AbortController;work:Promise<void>;waiters:number;accepting:boolean};
const ensured=new WeakMap<DependencyProvisionPortsV1,WeakMap<RootCommandRegistryV1,Map<string,ActiveDependencyFlightV1>>>();
function dependencyFlightBindingV1(root:string,_commandId:string,environment:Readonly<Record<string,string|undefined>>,ports:DependencyProvisionPortsV1,languages:readonly string[]|undefined,placement:DependencyCompilerPlacementV1,check:()=>void=()=>{}):Readonly<{key:string;source:string}>|undefined{
 try{
  check();const actual=realpathSync(root),canonical=process.platform==="win32"?actual.toLowerCase():actual,stamp=ports.stamp?.key(canonical);if(!stamp||!/^[a-f0-9]{64}$/u.test(stamp.key)||!/^[a-f0-9]{64}$/u.test(stamp.source))return;
  const files=["pyproject.toml","uv.lock"].map(name=>{const path=join(canonical,name);return withArtifactReadFileSyncV1(path,check,file=>{const before=file.stat();if(before.nlink!==1n||before.size>8388608n)throw Error("Exact dependency input required");const bytes=Buffer.alloc(Number(before.size));let offset=0;while(offset<bytes.length){check();const count=file.read(bytes,offset,Math.min(65536,bytes.length-offset),offset);if(!count)throw Error("Dependency input truncated");offset+=count;}const after=file.stat(),named=lstatSync(path,{bigint:true});if(file.read(Buffer.alloc(1),0,1,offset)||(["dev","ino","mode","size","nlink","mtimeNs","ctimeNs"] as const).some(key=>before[key]!==after[key]||before[key]!==named[key]))throw Error("Dependency input changed");return createHash("sha256").update(bytes).digest("hex");});});
  const stable=JSON.stringify([canonical,process.platform,process.arch,stamp.source,files,placement,Object.entries(environment).sort(([a],[b])=>a<b?-1:a>b?1:0),languages??null]);
  const source=createHash("sha256").update(stable).digest("hex");return Object.freeze({source,key:source});
 }catch{return;}
}
function awaitDependencyFlightV1(flight:ActiveDependencyFlightV1,signal:AbortSignal,validate:()=>void):Promise<void>{
 return new Promise((resolve,reject)=>{
  let done=false;flight.waiters++;
  const finish=(failed:boolean,failure?:unknown)=>{if(done)return;done=true;signal.removeEventListener("abort",cancel);flight.waiters--;if(failed)reject(failure);else resolve();};
  const cancel=()=>{if(done)return;const reason=signal.reason;done=true;signal.removeEventListener("abort",cancel);flight.waiters--;if(flight.waiters===0){flight.accepting=false;flight.controller.abort(reason);void flight.work.then(()=>reject(reason),()=>reject(reason));}else reject(reason);};
  signal.addEventListener("abort",cancel,{once:true});if(signal.aborted){cancel();return;}
  void flight.work.then(()=>{if(done)return;try{signal.throwIfAborted();validate();finish(false);}catch(error){finish(true,error);}},error=>finish(true,error));
 });
}
/** 🧰️ Shares only a live exact provisioning attempt and joins its terminal process after the last waiter cancels. */
export async function ensureRootDependenciesV1(root:string,registry:RootCommandRegistryV1,commandId:string,signal:AbortSignal,environment:Readonly<Record<string,string|undefined>>=process.env,ports:DependencyProvisionPortsV1=dependencyProvisionPortsV1,osLanguages?:()=>readonly string[],placement:DependencyCompilerPlacementV1="registered"):Promise<void>{
 if(signal.aborted)return Promise.reject(signal.reason);const captured=Object.freeze({...environment}),languages=osLanguages?Object.freeze([...osLanguages()]):undefined,binding=dependencyFlightBindingV1(root,commandId,captured,ports,languages,placement,()=>signal.throwIfAborted()),languageSource=languages?()=>languages:undefined;
 if(!binding)return provisionRootDependenciesV1(root,registry,commandId,signal,captured,ports,languageSource,placement);
 const byRegistry=ensured.get(ports)??new WeakMap<RootCommandRegistryV1,Map<string,ActiveDependencyFlightV1>>(),runs=byRegistry.get(registry)??new Map<string,ActiveDependencyFlightV1>();ensured.set(ports,byRegistry);byRegistry.set(registry,runs);
 const current=runs.get(binding.key);
 if(current&&!current.accepting){return new Promise<void>((resolve,reject)=>{let done=false;const cancel=()=>{if(!done){done=true;reject(signal.reason);}};signal.addEventListener("abort",cancel,{once:true});if(signal.aborted){cancel();return;}void current.work.then(()=>{},()=>{}).then(()=>{signal.removeEventListener("abort",cancel);if(done)return;done=true;try{resolve(ensureRootDependenciesV1(root,registry,commandId,signal,captured,ports,languageSource,placement));}catch(error){reject(error);}});});}
 let flight=current;
 if(!flight){const controller=new AbortController();flight={controller,work:Promise.resolve(),waiters:0,accepting:true};const owner=flight;owner.work=provisionRootDependenciesV1(root,registry,commandId,controller.signal,captured,ports,languageSource,placement);runs.set(binding.key,owner);void owner.work.then(()=>{owner.accepting=false;if(runs.get(binding.key)===owner)runs.delete(binding.key);},()=>{owner.accepting=false;if(runs.get(binding.key)===owner)runs.delete(binding.key);});}
 return awaitDependencyFlightV1(flight,signal,()=>{const currentBinding=dependencyFlightBindingV1(root,commandId,captured,ports,languages,placement,()=>signal.throwIfAborted());signal.throwIfAborted();if(!currentBinding||currentBinding.source!==binding.source)throw Error("Dependency provisioning inputs changed before settlement");});
}

/** 🏃️ Runs `repo dependencies ensure` for one command with progress in the help language and never swallows a failure; a cancellation rethrows the cause. */
async function provisionRootDependenciesV1(root: string, registry: RootCommandRegistryV1, commandId: string, signal: AbortSignal, environment: Readonly<Record<string, string | undefined>> = process.env, ports: DependencyProvisionPortsV1 = dependencyProvisionPortsV1, osLanguages?: () => readonly string[],placement:DependencyCompilerPlacementV1="registered"): Promise<void> {
  const say = (name: string, values: Readonly<Record<string, string>>): string => Object.entries(values).reduce((text, [key, value]) => text.replaceAll(`{${key}}`, value), registry.labels[name]![resolveBuildHelpLanguageV1(registry.languages, [], environment, osLanguages)]!);
  const language = resolveBuildHelpLanguageV1(registry.languages, [], environment, osLanguages), before = ports.stamp?.key(root);
  if (before !== undefined && !dependencyStampBypassedV1(environment) && await ports.stamp?.sealed(root) === before.key) { signal.throwIfAborted(); ports.write(dependencyStampMessageV1(language, commandId)); return; }
  signal.throwIfAborted();
  ports.write(say("provisioning", { command: commandId }));
  const started = ports.now();
  try {
    await ports.run(process.execPath, provisionCommandLineV1(root, placement), root, "dependencies", provisionEnvironmentV1(environment), signal);
  } catch (error) {
    if (signal.aborted) {
      if (isRepoErrorV1(error) && error.code === "cancelled" && error.key === "process.execution.cancelled") throw signal.reason;
      throw error;
    }
    throw new Error(say("provisionFailed", { command: commandId, reason: error instanceof Error ? error.message : String(error) }), { cause: error });
  }
  ports.write(say("provisioned", { command: commandId, seconds: ((ports.now() - started) / 1000).toFixed(1) }));
  const after = before === undefined ? undefined : ports.stamp?.key(root);
  if (before !== undefined && after !== undefined && after.source === before.source) try { await ports.stamp?.seal(root, after.key); } catch { signal.throwIfAborted(); }
}

/** 🥾️ Builds the dependency gate for root commands. A staged route with installed JavaScript can load while its own staging ensures the remaining dependencies. */
export function dependencyGateV1(root: string, registry: RootCommandRegistryV1, environment: Readonly<Record<string, string | undefined>> = process.env, ports: DependencyProvisionPortsV1 = dependencyProvisionPortsV1, osLanguages?: () => readonly string[]): RootCommandGateV1 {
  return async (command: RootCommandV1, segments: readonly string[], invocation: ScriptInvocation): Promise<void> => {
    const requires = rootCommandRequirementV1(command, segments);
    if (requires === "none" || ((requires === "staged" || buildOwnedInvocationV1(root, invocation)) && ports.available(root, requires))) return;
    const placement=compilerPlacementFromArgumentsV1(segments);
    if(placement===null)throw Error("Exact compiler placement required");
    if(placement==="repository"&&await issuedCompilerPlacementV1(root,invocation)!=="repository")throw Error("Original Repo compiler placement required");
    await advanceScriptInvocation(invocation, `dependencies:${command.id}`, "running");
    await ensureRootDependenciesV1(root, registry, command.id, invocation.control.signal, environment, ports, osLanguages, placement);
  };
}
