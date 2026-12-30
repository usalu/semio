import {browserExecutableProbeV1} from "../../../🧪️testing/🌐️browser/🩺️executables/🟦️.ts";
import {runToolHookBoundedV1,toolHookSafePhaseV1,toolHookParentPhaseV1,TOOL_HOOK_POLICY_V1,type ToolHookPortsV1} from "../⏱️hook-bound/🟦️.ts";
import {TOOL_RECEIPT_POLICY_V1,fileToolReceiptStoreV1,toolCopyFingerprintV1,type ToolReceiptStoreV1} from "../🧾️receipts/🟦️.ts";
import {linuxHostLibcV1} from "../../../🎛️commands/🔧️setup/🟦️.ts";
import {createHash} from "node:crypto";
import {chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, writeFileSync} from "node:fs";
import {rm} from "node:fs/promises";
import {homedir} from "node:os";
import {delimiter, dirname, isAbsolute, join} from "node:path";
import {captureOwnedCommandV1,withOwnedCommandChannelV1,readOwnedCommandChannelLineV1,readOwnedCommandChannelTerminalV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {createIssuedResourceControlV1, withContainedScriptInvocationV1, scriptResourceProcessEnvironmentV1, withRequestedIssuedResourceControlV1, type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireNativeStorageReservationV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {nativeStorageWindowsProgramPathV1, pinNativeStorageProgramV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧰️programs/🟦️.ts";
import {toolchainHostV1, type ToolchainHostV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import bootstrapPins from "../../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json" with {type: "json"};
import {repoPlaywrightBrowsersPath} from "../../../🏃️process/🌿️environment/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withRepositoryToolingStoreV1, type RepositoryToolingStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";
import {repositoryCargoPreparationStorageV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {rustPartitionPlacementV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/📍️placement.ts";
import {runTool} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import {preparedNativeToolV1, provisionInterpretersV1, provisionNativeToolsV1, withPinnedNativePathV1, type NativeToolPortV1} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts";
import {systemNativeToolPortV1} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🔌️port/🟦️.ts";
import {ownedNativeToolPortV1} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🔌️port/🎟️owned/🟦️.ts";
import {bunDistribution, prepareBun} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun/🟦️.ts";
import {binaryenDirectory, prepareBinaryen} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts";
import {bazelDistribution} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/📜️script.ts";
import {TOOL_SETUP_V1, renderToolReportV1, resolveSiblingPackageV1, setupToolsV1, runtimeWarningV1, runningRuntimeLineV1, toolRowsV1, toolSetupMessageV1, toolStepsV1, toolWarmScopeV1, toolWarmStepsForScopeV1, verifyToolsV1, warmToolStepsV1, observeToolV1, finishToolProbeV1, type ToolContextV1, type ToolProvisionerV1, type ToolReportV1, type ToolRowV1, type ToolStepV1, type ToolStepRunnerV1} from "../🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {checkToolDiskV1, measureToolTemporaryV1, sweepToolTemporaryV1, systemToolTemporaryPortsV1} from "../💽️disk-preflight/🟦️.ts";
import {isRustPartitionSetupV1, toolIdsForRoleV1, toolIdsOutsideRoleV1, toolScopeSkippedLinesV1} from "../🎯️role-scope/🟦️.ts";
import {nativeGoVerificationReportV1,nativeToolVerificationReportV1} from "../📋️report/🟦️.ts";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import type {ToolStepReporterV1} from "../📈️step-progress/🟦️.ts";
import type {HostWardenStateV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const executableSuffix = (platform: NodeJS.Platform): string => platform === "win32" ? ".exe" : "";

/** 🌱️ Selects only the original setup-all invocation for a dedicated Darwin compiler substrate. */
export function shouldBirthRustPartitionV1(platform:string,role:string,args:readonly string[],dedicated:boolean):boolean{
 return platform==="darwin"&&role==="build-orchestration"&&dedicated&&isRustPartitionSetupV1(args[0]==="repo"?args.slice(1):args);
}

/** 🔎️ Selects the explicit scoped Rust setup for the already registered compiler lane. */
export function shouldInspectRegisteredRustV1(platform:string,role:string,args:readonly string[]):boolean{
 const words=args[0]==="repo"?args.slice(1):args;
 return platform==="darwin"&&role==="build-orchestration"&&words.length===4&&words[0]==="tools"&&words[1]==="setup"&&words[2]==="toolchains"&&words[3]==="rust";
}

/** 🧭️ Dispatches the scoped setup through the issued compiler owner only when its original request names it. */
export async function runRegisteredRustSetupIfNeededV1(platform:string,role:string,args:readonly string[],invocation:ScriptInvocation,control:ResourceLeaseControl,load:()=>Promise<Readonly<{repairRegisteredDarwinCompilerChildV1:(invocation:ScriptInvocation,control:ResourceLeaseControl)=>Promise<void>}>>=()=>import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts")):Promise<boolean>{
 if(!shouldInspectRegisteredRustV1(platform,role,args))return false;
 const owner=await load();await owner.repairRegisteredDarwinCompilerChildV1(invocation,control);return true;
}

/** 🧭️ Reads `tools verify|setup` arguments into the rows they select; no argument selects the whole table. */
export function selectToolRowsV1(names: readonly string[], excluded: readonly string[] = [], environment: Readonly<Record<string, string | undefined>> = process.env): readonly ToolRowV1[] {
  return toolRowsV1(names.length === 0 ? "all" : names, environment).filter(row => !excluded.includes(row.setup.kind));
}

/** 🎯️ Selects unique known toolchains without admitting excluded backend installers. */
export function parseToolSetupSelectionV1(args:readonly string[]):readonly string[]{
 if(args[0]!=="tools"||args[1]!=="setup"||args[2]!=="toolchains")throw refuseBuildV1("invalid","tool-setup.expected-repo-tools-setup-toolchains-tool");
 const names=args.slice(3);if(new Set(names).size!==names.length)throw refuseBuildV1("invalid","tool-setup.duplicate-toolchain-selection");
 if(names.length&&selectToolRowsV1(names,["bazel"]).length!==names.length)throw refuseBuildV1("invalid","tool-setup.selected-tool-is-not-a-toolchain");
 return names;
}

/** 📍️ The directory a dotnet SDK is installed to below the tools partition: named by SDK, host and the digest of the pinned installer script. */
export function dotnetSdkDirectoryV1(toolsRoot: string, sdk: string, host: ToolchainHostV1, scriptSha256: string): string {
  return join(toolsRoot, "native", "dotnet", sdk, host + "-" + scriptSha256.slice(0, 16));
}

/** 📌️ One pinned row of the bootstrap pins. */
export type DotnetInstallerRowV1 = Readonly<{tool: string; version: string; platform: string; arch: string; url: string; sha256: string}>;

/** 📜️ Selects the pinned .NET installer script of a host from the bootstrap pins: PowerShell on Windows, the shell script elsewhere. */
export function dotnetInstallerRowV1(platform: NodeJS.Platform, architecture: string): DotnetInstallerRowV1 | undefined {
  const rows = bootstrapPins.definitions.Pins.const.assets as readonly DotnetInstallerRowV1[];
  return platform === "win32" ? rows.find(row => row.tool === "dotnet-install-powershell" && row.arch === architecture) : rows.find(row => row.tool === "dotnet-install");
}

function provisionedLocation(root: string, toolsRoot: string, platform: NodeJS.Platform, architecture: string, host: ToolchainHostV1, locate: Extract<ToolRowV1["locate"][number], {kind: "provisioned"}>, pin: string): string | undefined {
  const suffix = executableSuffix(platform);
  try {
    if (locate.family === "native") return join(preparedNativeToolV1(locate.tool, host, toolsRoot), locate.executable + suffix);
    if (locate.family === "bun") {
      const musl = platform === "linux" && linuxHostLibcV1() === "musl";
      return join(toolsRoot, "bun", bunDistribution(pin, platform, architecture, musl).sha256, locate.executable + suffix);
    }
    if (locate.family === "bazel") return join(toolsRoot, "bazel", "bin", bazelDistribution(platform, architecture).sha256.slice(0, 16), locate.executable + suffix);
    if (locate.family === "cargo") return join(repositoryCachePartitionRootV1(root, "rust"), "cargo", "home", "bin", locate.executable + suffix);
    if (locate.family === "binaryen") return join(binaryenDirectory(root), "bin", locate.executable + suffix);
    const installer = dotnetInstallerRowV1(platform, architecture);
    return installer === undefined ? undefined : join(dotnetSdkDirectoryV1(toolsRoot, pin, host, installer.sha256), locate.executable + suffix);
  } catch {
    return undefined;
  }
}

/** 🛡️ The consumer the memory guard waits for, in words: the largest process group the warden does not own, else the foreign memory as a whole, else what decided its level. */
export function toolHoldConsumerV1(state: Pick<HostWardenStateV1, "others" | "foreign" | "level" | "trigger">): string {
  const top = state.others?.[0];
  if (top !== undefined) return `${top.command} (${top.megabytes} MB, ${top.processes} processes)`;
  if (state.foreign !== undefined && state.foreign.megabytes > 0) return `foreign processes (${state.foreign.megabytes} MB, ${state.foreign.processes} processes)`;
  return `${state.level} ${state.trigger ?? ""}`.trim();
}

/** 🛡️ What the memory guard holds the machine for right now (`undefined` while it holds nothing): the consumer named in the state the warden keeps, read through the lazily loaded warden loop. */
async function wardenHeldByV1(): Promise<string | undefined> {
  const [{readHostWardenStateV1}, {HOST_WARDEN_POLICY_V1, hostWardenHoldsV1}] = await Promise.all([import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"), import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts")]);
  const state = readHostWardenStateV1();
  return state !== null && hostWardenHoldsV1(HOST_WARDEN_POLICY_V1, state, HOST_WARDEN_POLICY_V1.holdMinimumMegabytes, Date.now()) ? toolHoldConsumerV1(state) : undefined;
}

/** 🧾️ The receipts of the tools of one machine: where they are kept (below the tools partition), and the fingerprint of what a receipt vouches for (the located copy, for a hook the hook script, {@link toolCopyFingerprintV1}). */
export function systemToolReceiptsV1(root: string, toolsRoot: string): Readonly<{store: ToolReceiptStoreV1; fingerprint: (row: ToolRowV1, location: string | null) => string | undefined; now: () => number}> {
  return Object.freeze({
    store: fileToolReceiptStoreV1(join(toolsRoot, TOOL_RECEIPT_POLICY_V1.directory)),
    fingerprint: (_row: ToolRowV1, location: string | null) => location === null ? undefined : toolCopyFingerprintV1(isAbsolute(location) ? location : join(root, ...location.split("/"))),
    now: Date.now,
  });
}

/** 🔌️ The context of the running machine: real files, real child programs under the caller's control, and the layouts the repository provisions into. */
export function systemToolContextV1(root: string, control: ResourceLeaseControl, environment: Readonly<Record<string, string | undefined>> = process.env): ToolContextV1 {
  const toolsRoot = repositoryCachePartitionRootV1(root, "tools"), host = toolchainHostV1();
  const capture = (command: string, args: readonly string[], cwd: string, signal: AbortSignal, env: Readonly<Record<string, string | undefined>>) => {
    const run = (phase: ResourceLeaseControl) => captureOwnedCommandV1(command,args,cwd,{
      control:phase,signal:phase.signal,env:scriptResourceProcessEnvironmentV1(phase,env),output:{maximumBytes:65536,maximumLines:256},
    });
    return signal===control.signal ? run(control) : withRequestedIssuedResourceControlV1(control,0,run,signal);
  };
  const receipts = systemToolReceiptsV1(root, toolsRoot);
  const hooks: ToolContextV1["hook"] = async (row, pin, signal) => {
    if (row.setup.kind === "script" && row.setup.verify !== undefined) {
      const {script, verify} = row.setup;
      const queue: ToolHookPortsV1["queuedSince"] = {read: () => receipts.store.queuedSince(row.id), write: sinceMs => {try {receipts.store.queue(row.id, sinceMs);} catch {}}, clear: () => {try {receipts.store.release(row.id);} catch {}}};
      return runToolHookBoundedV1({tool: row.id, step: "verify", script, signal}, (bounded, waiting) => {
        const parentPhase=(index:0|1|2|3)=>{if(row.id==="tectonic")process.stderr.write(toolHookParentPhaseV1(index)+"\n");};
        parentPhase(0);
        waiting.queued();
        return withRequestedIssuedResourceControlV1(control, row.id==="tectonic"?TOOL_HOOK_POLICY_V1.steps.verify.boundMilliseconds:0, async phase => {
          waiting.admitted();
          parentPhase(1);
          try {
            const args=[join(root, ...script.split("/")), ...verify],env=scriptResourceProcessEnvironmentV1(phase, environment),output={maximumBytes:65536,maximumLines:256};
            if(row.id==="tectonic"){
              const result=await withOwnedCommandChannelV1(process.execPath,args,root,{control:phase,env,output,onSpawn:()=>parentPhase(2)},async channel=>{
                parentPhase(3);
                while(true){const line=await readOwnedCommandChannelLineV1(channel);if(line===null)break;const safe=toolHookSafePhaseV1(row.id,"verify",line);if(safe!==undefined)process.stderr.write(safe+"\n");}
                return readOwnedCommandChannelTerminalV1(channel);
              });
              if(result.value.status!==0||result.value.signal!==null)throw refuseBuildV1("failed","tool-setup.tectonic-verification-hook-failed");
            }else await captureOwnedCommandV1(process.execPath,args,root,{control:phase,env,output});
            return {found: pin, location: script};
          } catch (error) {
            phase.signal.throwIfAborted();
            return {found: null, location: null, reason: (error instanceof Error ? error.message : String(error)).slice(0, 600)};
          }
        }, bounded);
      }, {held: wardenHeldByV1, queuedSince: queue});
    }
    const browsers = environment.PLAYWRIGHT_BROWSERS_PATH ?? repoPlaywrightBrowsersPath(root), directory = join(browsers, "chromium-" + pin);
    try {
      const registry=join(dirname(resolveSiblingPackageV1(root,"playwright-core","playwright")),"lib/coreBundle.js");
      await capture(process.execPath,["--eval",browserExecutableProbeV1(registry)],root,signal,{...environment,PLAYWRIGHT_BROWSERS_PATH:browsers});
      return {found:pin,location:directory};
    } catch {signal.throwIfAborted();return {found:null,location:null};}

  };
  return Object.freeze({
    root, toolsRoot, platform: process.platform, environment, home: homedir(),
    read: (path: string) => readFileSync(path, "utf8"),
    exists: (path: string) => existsSync(path),
    list: (directory: string) => { try { return readdirSync(directory); } catch { return []; } },
    resolvePackage: (name: string, from: string) => resolveSiblingPackageV1(root, name, from),
    capture: (command: string, args: readonly string[], cwd: string, signal: AbortSignal) => capture(command,args,cwd,signal,withPinnedNativePathV1(/(?:^|[\\/])rustup(?:\.exe)?$/iu.test(command)?{...environment,RUSTUP_AUTO_INSTALL:"0"}:environment,host,toolsRoot,["go","uv","cmake","ninja"])),
    provisioned: (locate, pin) => provisionedLocation(root, toolsRoot, process.platform, process.arch, host, locate, pin),
    hook: (row, pin, signal) => hooks(row, pin, signal),
  });
}

/** 🩺️ Runs `repo tools verify [tool…]`: prints the report and returns the exit code, 1 when any tool differs from its pin. */
export async function runToolsVerifyV1(root: string, control: ResourceLeaseControl, names: readonly string[], write: (line: string) => void = writeResultLineV1, excluded: readonly string[] = []): Promise<number> {
  const context=systemToolContextV1(root,control),rows=selectToolRowsV1(names,excluded,context.environment);
  const running=(process.versions as {bun?:string}).bun,runtime=running===undefined?null:{version:running,path:process.execPath};
  let reports:readonly ToolReportV1[];
  if(names.length===1&&names[0]==="go"&&rows[0]?.probe.mode==="version"){
    const row=rows[0],observed=await observeToolV1(row,context,control.signal);
    if("output" in observed){
      const native=await nativeGoVerificationReportV1(root,control,row,observed,runtime,context.environment);
      control.signal.throwIfAborted();
      if(native!==undefined){profileMarkV1("tools.verify.native-go-verdict.served");for(const line of native.lines)write(line);return native.exit;}
    }
    reports=[finishToolProbeV1(row,observed,control.signal)];
  }else{
    reports=await verifyToolsV1(rows,context,control.signal);
    const native=await nativeToolVerificationReportV1(root,control,reports,runtime,context.environment);
    if(native!==undefined){for(const line of native.lines)write(line);return native.exit;}
  }
  for (const line of renderToolReportV1(reports, context.environment)) write(line);
  const warning = runtimeWarningV1(reports, running, context.environment);
  if (running !== undefined) write(runningRuntimeLineV1(reports, running, process.execPath, context.environment));
  if (warning !== undefined) write(warning);
  return reports.every(report => report.status === "ok") ? 0 : 1;
}

/** 📥️ Installs the pinned .NET SDK with the pinned installer script (checked against its SHA-256) into a private directory and publishes it by one rename together with a receipt. */
export async function installDotnetSdkV1(sdk: string, directory: string, scriptSha256: string, installer: DotnetInstallerRowV1, host: ToolchainHostV1, environment: Readonly<Record<string, string | undefined>>, port: NativeToolPortV1, signal: AbortSignal, run: (command: string, args: string[], env: NodeJS.ProcessEnv) => Promise<void>): Promise<void> {
  const parent = dirname(directory);
  mkdirSync(parent, {recursive: true});
  const temporary = mkdtempSync(join(parent, ".prepare-"));
  try {
    port.log(toolSetupMessageV1("step", {tool: "dotnet", pin: sdk}, environment));
    port.step?.("download");
    const response = await port.fetch(installer.url, signal);
    if (!response.ok) throw new Error(toolSetupMessageV1("installer", {tool: "dotnet", host}, environment));
    const bytes = Buffer.from(await response.arrayBuffer());
    if (createHash("sha256").update(bytes).digest("hex") !== installer.sha256) throw new Error(toolSetupMessageV1("installer", {tool: "dotnet", host}, environment));
    const windows = installer.url.endsWith(".ps1"), script = join(temporary, windows ? "dotnet-install.ps1" : "dotnet-install.sh"), payload = join(temporary, "sdk");
    writeFileSync(script, bytes);
    mkdirSync(payload);
    const base = {...environment, DOTNET_CLI_TELEMETRY_OPTOUT: "1", DOTNET_NOLOGO: "1"} as NodeJS.ProcessEnv;
    port.step?.("install");
    if (windows) await run("powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script, "-Version", sdk, "-InstallDir", payload, "-NoPath"], base);
    else await run("bash", [script, "--version", sdk, "--install-dir", payload, "--no-path"], base);
    const executable = join(payload, windows ? "dotnet.exe" : "dotnet");
    if (!existsSync(executable)) throw new Error(toolSetupMessageV1("installer", {tool: "dotnet", host}, environment));
    if (!windows) chmodSync(executable, 0o755);
    writeFileSync(join(payload, ".toolchain.json"), JSON.stringify({owner: "workspace:native-tools", identity: "dotnet:" + sdk + ":" + host + ":" + scriptSha256, files: {[windows ? "dotnet.exe" : "dotnet"]: createHash("sha256").update(readFileSync(executable)).digest("hex")}}) + "\n");
    signal.throwIfAborted();
    try {
      renameSync(payload, directory);
    } catch (error) {
      if (!existsSync(directory)) throw error;
    }
  } finally {
    await rm(temporary, {recursive: true, force: true, maxRetries: 3, retryDelay: 200});
  }
}

/** 📣️ A port whose downloads, extractions and log lines are progress of the step the reporter watches. */
export function meteredNativeToolPortV1(inner: NativeToolPortV1, report: ToolStepReporterV1): NativeToolPortV1 {
  return Object.freeze({...inner, log: (text: string) => { inner.log(text); report.advance(); }, step: (name, total) => report.enter(name, total), progress: (received: number) => report.advance({received})});
}

/** 🧱️ Keeps optional helper failures inside their owned invocation while draining all accepted work. */
export async function runOwnedToolStepV1(invocation:ScriptInvocation,step:ToolStepV1,signal:AbortSignal,run:(invocation:ScriptInvocation,control:ResourceLeaseControl)=>Promise<void>):Promise<void>{
  signal.throwIfAborted();
  const execute=(inner:ScriptInvocation)=>run(inner,createIssuedResourceControlV1(inner,"cargo:helpers",0,signal));
  if(!step.optional)return execute(invocation);
  const result=await withContainedScriptInvocationV1(invocation,execute);
  if(result.status==="failed")throw result.error;
}

/** 🔧️ Runs `repo tools setup toolchains|all [role]`: provisions every pinned tool of the selection (with a role: the tools its groups name) that differs from its pin below the tools partition (or through its owning installer), then verifies it again; every step is watched and named in its heartbeat, a step without progress for its bound is stopped with a typed refusal, a tool is refused before its download when the volume is short and abandoned download areas of killed runs are removed; returns the final report. */
export async function runToolchainsSetupV1(root: string, invocation: ScriptInvocation, control: ResourceLeaseControl, names: readonly string[], excluded: readonly string[], offline: boolean, role?: string): Promise<readonly ToolReportV1[]> {
  const authority=readNativeCallerAuthorityV1(invocation.capabilities),args="arguments" in authority.original?authority.original.arguments:[];
  await runRegisteredRustSetupIfNeededV1(process.platform,authority.role,args,invocation,control);
  if(shouldBirthRustPartitionV1(process.platform,authority.role,args,true)&&rustPartitionPlacementV1()!==undefined){
    const {birthRepositoryDarwinRustPartitionV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️partition/🟦️.ts");
    await birthRepositoryDarwinRustPartitionV1(invocation,control);
  }
  const context = systemToolContextV1(root, control), host = toolchainHostV1(), selection = role === undefined ? names : toolIdsForRoleV1(role, process.platform, TOOL_SETUP_V1), rows = selectToolRowsV1(selection, excluded, context.environment), port = systemNativeToolPortV1(root, offline);
  const warmScope=toolWarmScopeV1(context.environment);
  console.log(toolSetupMessageV1("starting", {count: rows.length}, context.environment));
  if (role !== undefined) for (const line of toolScopeSkippedLinesV1(role, toolIdsOutsideRoleV1(role, process.platform, TOOL_SETUP_V1))) console.log(line);
  const inStore = <T>(signal: AbortSignal, body: (store: RepositoryToolingStoreV1, actual: ResourceLeaseControl) => Promise<T>): Promise<T> =>
    withRequestedIssuedResourceControlV1(control, 0, phase => withRepositoryToolingStoreV1(root, invocation, phase, async (store, actual) => {
      requireNativeStorageReservationV1(store.storage, store.control);
      await store.recheck();
      return body(store, actual);
    }), signal);
  const pinned = (extra: Record<string, string | undefined> = {}): NodeJS.ProcessEnv => withPinnedNativePathV1({...scriptResourceProcessEnvironmentV1(control, process.env), ...extra}, host, context.toolsRoot, ["go", "uv", "cmake", "ninja"]) as NodeJS.ProcessEnv;
  const execute = (command: string, args: string[], env: NodeJS.ProcessEnv, signal: AbortSignal): Promise<void> => runTool(command, args, root, signal, false, env, () => repositoryCargoPreparationStorageV1(root)).then(() => undefined);
  const provision: ToolProvisionerV1 = async (row, pin, signal, report) => {
    const setup = row.setup;
    if (setup.kind === "native") await inStore(signal, (store, actual) => provisionNativeToolsV1([setup.tool], store.root, meteredNativeToolPortV1(ownedNativeToolPortV1(store.environment, actual), report), actual.signal));
    else if (setup.kind === "bootstrap-node") {
      const node = bootstrapPins.definitions.WindowsNodeInstallation.const;
      if (process.platform === "win32") {
        const shell = pinNativeStorageProgramV1(nativeStorageWindowsProgramPathV1("powershell",context.environment));
        await execute(shell,["-NoProfile","-ExecutionPolicy","Bypass","-File",join(root,...node.script.split("/")),node.command],pinned(),signal);
      } else await execute("bash",[join(root,...bootstrapPins.definitions.RustupInstallation.const.unix.split("/")),node.command],pinned(),signal);
    } else if (setup.kind === "bun") await inStore(signal, (store, actual) => prepareBun(root, pin, store, actual, "published"));
    else if (setup.kind === "binaryen") await inStore(signal, store => prepareBinaryen(root, store));
    else if (setup.kind === "script") await execute(process.execPath, [join(root, ...setup.script.split("/")), ...setup.prepare], pinned(), signal);
    else if (setup.kind === "python") await inStore(signal, (store, actual) => provisionInterpretersV1([pin], store.root, meteredNativeToolPortV1(ownedNativeToolPortV1(store.environment, actual), report), actual.signal));
    else if (setup.kind === "dotnet") {
      const installer = dotnetInstallerRowV1(process.platform, process.arch);
      if (installer === undefined) throw new Error(toolSetupMessageV1("installer", {tool: "dotnet", host}, context.environment));
      await installDotnetSdkV1(pin, dotnetSdkDirectoryV1(context.toolsRoot, pin, host, installer.sha256), installer.sha256, installer, host, context.environment, meteredNativeToolPortV1(port, report), signal, (command, args, env) => execute(command, args, env, signal));
    } else if (setup.kind === "rust") {
      const rustup=bootstrapPins.definitions.RustupInstallation.const,windows=process.platform==="win32";
      const script=join(root,...(windows?rustup.windows:rustup.unix).split("/"));
      if(windows){const shell=pinNativeStorageProgramV1(nativeStorageWindowsProgramPathV1("powershell",context.environment));await execute(shell,["-NoProfile","-ExecutionPolicy","Bypass","-File",script,rustup.command],pinned(),signal);}
      else await execute("bash",[script,rustup.command],pinned(),signal);
    }
  };
  const temporary = systemToolTemporaryPortsV1(), say = (line: string): void => console.log(line);
  const reports = await setupToolsV1(rows, context, provision, control.signal, say, undefined, {
    receipts: systemToolReceiptsV1(root, context.toolsRoot),
    steps: {measure: stop => measureToolTemporaryV1(context.toolsRoot, temporary, stop)},
    preflight: row => checkToolDiskV1(row.id, context.toolsRoot, say),
    cleanup: stop => sweepToolTemporaryV1(context.toolsRoot, temporary, stop, say),
  });
  if (names.length === 0 && reports.every(report => report.status === "ok" || report.status === "deferred")) {
    const prepare: ToolStepRunnerV1 = async (step, signal) => {
      const {prepareRepositoryCargoHelpersV1} = await import("../../../🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts");
      await runOwnedToolStepV1(invocation,step,signal,(inner,actual)=>prepareRepositoryCargoHelpersV1(inner,actual,root,step.configuration,process.env,step.timeoutSeconds * 1000).then(()=>undefined));
    };
    await warmToolStepsV1(toolWarmStepsForScopeV1(toolStepsV1(process.platform),warmScope), prepare, control.signal, line => console.log(line), context.environment);
  }
  return reports;
}
