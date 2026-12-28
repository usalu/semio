import{cargoProvenanceConsoleSinkV1}from"../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🟦️.ts";
import{withCompilerWorkspaceSharedWriteV1}from"../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";
import {announcedSnapshotRebaseV1} from "../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔀️snapshot-rebase/🟦️.ts";
import {nativeProgressLanguagesV1} from "../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {captureCargoCompilationGraphV1,actualCargoCompilerPlanningPortV1,cargoPlanningOutputBytesV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts";
import {admitCargoSourceBoundariesV1,actualCargoSourceAdmissionPortV1,type CargoSourceBoundaryPolicyV1,type DeferredCargoSourcesV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import {verifyCargoGeneratedSourcesV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🦀️compiler/🟦️.ts";
import type {CargoCompilationGraphV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts";
import { buildBudgetMs, cmdBudgetMs, orchestratorBudgetMs, daemonBudgetMs } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { terminateOwnedProcessTree } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { routeRegisteredCommandV1, runToolSyncV1, startToolV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";

/** 🏃️ Process execution with opt-in wall-clock budgets for repository commands and builds,
 * the `spawnSync` runners built on them, workspace-aware `.bin`
 * resolution and prototype/release build policy. Split out of `📦️packages/🟦️typescript/🟦️.ts` so a
 * consumer that only spawns a tool (the plugin package's jco/wasm-opt steps, and through them the
 * extension store and `⚙️vite.config.ts`) never drags the repository library's `🔍️discovery` taxonomy
 * walk into its module graph. */
import { spawnSync } from "node:child_process";
import { finished } from "node:stream/promises";
import { createInterface } from "node:readline";
import { randomUUID } from "node:crypto";
import {homedir} from "node:os";
import {CurrentPhysicalFilesV1,CurrentPhysicalOwnerV1} from "../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, relative, resolve, isAbsolute } from "node:path";
import { fileURLToPath } from "node:url";
import { cargoInvocationManifestV1, prepareCargoWorkspaceInvocation } from "../🗂️workspaces/🦀️cargo/🟦️.ts";
import {closePlanningV1} from "../🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts";
import {repositoryCargoPreparationStorageV1} from "../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import { getWorkspaceRoot } from "../🗂️workspaces/🟦️.ts";
import { cargoDirectories } from "../⚡️caching/🦀️cargo/🗂️directories/🟦️.ts";
import { devToolingEnv } from "./🌿️environment/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,checkScriptInvocation,type ScriptInvocation} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withExistingCheckoutSnapshotV1,verifyCheckoutSnapshotV1} from "../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readRetainedCargoCheckRequestV1,retainedCargoCheckSelectionV1,requireRetainedCargoCheckInvocationV1,retainedCargoDiagnosticV1,RetainedCargoCheckFailureV1} from "./🦀️cargo/📸️retained-check/🟦️.ts";
import type {IssuedRetainedRustExecutablePlanV1} from "../🏗️build/🦀️test-rust/📸️retained/👷️worker/🟦️.ts";
import type {RepositoryCargoConfigurationViewV1} from "../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts";
import type {CompilerCapacityFactsV1} from "../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🪆️scope/🟦️.ts";
import {requestedCompilerAdmissionControlV1,scriptCompilerAdmissionControlV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {acquireCargoBuildLeaseV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🔒️lease/🟦️.ts";
import {cargoArtifactArgumentsV1,readCargoArtifactBuildPolicyV1,type CargoArtifactBuildPolicyV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type { RunCmdOpts } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { readBuildMode, buildModeEnvironment, type BuildMode } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { isHostRuntimeCommandV1, runtimeCommandNameV1, runtimeExecutableV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";

/** 🧭️Selects the opt-in build budget for Cargo and command budget for other executables; both default to unlimited. */
export function defaultBudgetMs(cmd: string): number {
  return cmd === "cargo" ? buildBudgetMs() : cmdBudgetMs();
}

/** ⏱️Timeout hint for a budget-exceeded message; `cargo` commands default to the shared target-dir lock-contention hint (by far the most common real cause), everything else to a generic budget-tuning hint. An explicit `override` always wins. */
export function budgetTimeoutHint(cmd: string, override?: string): string {
  if (override) return override;
  return cmd === "cargo"
    ? "Likely shared cargo target-dir lock contention from another concurrent session — investigate before retrying."
    : "Trim it, or raise its budget (`budgetMs`, `SEMIO_CMD_BUDGET_MS`, `SEMIO_BUILD_BUDGET_MS`).";
}

/** 💰️[[RunCmdOpts]] preset for nx/script orchestrators — [[orchestratorBudgetMs]] and full CPU [[devToolingEnv]]. */
export function orchestratorBudgetOpts(extra: Partial<NodeJS.ProcessEnv> = {}): RunCmdOpts {
  return { budgetMs: orchestratorBudgetMs(), env: devToolingEnv(extra) };
}

/** ☁️[[RunCmdOpts]] preset for dev servers and long-lived daemons — [[daemonBudgetMs]] and [[devToolingEnv]]. */
export function daemonBudgetOpts(extra: Partial<NodeJS.ProcessEnv> = {}): RunCmdOpts {
  return { budgetMs: daemonBudgetMs(), env: devToolingEnv(extra) };
}

/** 🦀️ The library's cargo relay, `⚡️caching/🦀️cargo/📜️script.ts relay <cargo args…>` ([[cargoStreamingStatus]]). */
export const CARGO_RELAY_SCRIPT = join(dirname(fileURLToPath(import.meta.url)), "..", "⚡️caching", "🦀️cargo", "📜️script.ts");

/** 🎒️ Carries a relayed cargo's wall-clock budget (ms, `0` = unlimited) from [[runCmd]] into the relay. */
export const CARGO_RELAY_BUDGET_ENV = "SEMIO_CARGO_RELAY_BUDGET_MS";

const observesCargoInvocation = (args: readonly string[], env: NodeJS.ProcessEnv): boolean => Boolean(env.SEMIO_TEST_ARTIFACT_DIR) || args.some((arg, index) => /^--message-format=json/u.test(arg) || arg === "--message-format" && args[index + 1]?.startsWith("json"));

/** 🌊️ Runs `cargo` with its stdout/stderr piped and forwarded, never inherited: Bun marks its own stdio `O_NONBLOCK` once
 * written and an inherited pipe shares that flag, so a cargo burst (the replayed warnings of fresh units) fails with
 * `EAGAIN` — output cut mid-line, exit 101 — as soon as a slow reader lets the 64 KiB pipe fill (ticket 26/09/23 W4: flaky
 * component builds, the trusted-catalog publish's `os-hub` build). Bun's own writer waits the pipe out. Returns cargo's exit
 * status; `budgetMs` (> 0) elapsing or a SIGINT/SIGTERM of this process ends the whole cargo tree and throws. */
export function cargoStreamingStatus(args:readonly string[],cwd:string,env:NodeJS.ProcessEnv,operation:CargoRelayOperationV1):Promise<number>{
 return cargoStreamingStatusOwnedV1(args,cwd,env,operation);
}

type CargoRelayOperationV1=Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;policy:CargoArtifactBuildPolicyV1;storage:NativeStorageReservationV1;sourceBoundary:CargoSourceBoundaryPolicyV1}>;
type HeldCargoCheckV1=ReturnType<typeof retainedCargoCheckSelectionV1>;
type RetainedCargoCheckRunV1=(args:readonly string[],env:NodeJS.ProcessEnv,operation:CargoRelayOperationV1)=>Promise<number>;

/** 📸️ Holds one exact source generation while the managed relay prepares and checks its Cargo package. */
export function withRetainedCargoCheckV1<T>(workspace:string,value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(selection:HeldCargoCheckV1,run:RetainedCargoCheckRunV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const request=readRetainedCargoCheckRequestV1(value);
 return withExistingCheckoutSnapshotV1(workspace,request.root,control.signal,async held=>{
  const selection=retainedCargoCheckSelectionV1(request,held,realpathSync(join(request.root,request.manifest)));
  let live=true,pending:Promise<number>|undefined;
  const run:RetainedCargoCheckRunV1=(args,env,operation)=>{
   if(!live||pending!==undefined||operation.invocation!==invocation)throw Error("Original live retained Cargo check required");
   requireIssuedResourceControlRefinementV1(control,operation.control);
   const configured=operation.policy.compilerConfiguration;if(configured===undefined)throw Error("Exact retained Cargo compiler configuration required");requireRetainedCargoCheckInvocationV1(args,selection,cargoInvocationManifestV1(args,selection.cwd),realpathSync(selection.manifest),configured);
   return pending=(async()=>{
    let diagnostic:string|null=null;
    const status=await cargoStreamingStatusOwnedV1(args,selection.cwd,env,operation,{workspace,source:selection.cwd,observeMessage:message=>{diagnostic??=retainedCargoDiagnosticV1(message);}});
    let last=-Infinity;const began=performance.now(),phase=operation.control;
    const verified=await verifyCheckoutSnapshotV1(held.root,{signal:phase.signal,strictLinks:true,onProgress:async()=>{
     const now=performance.now();if(now-last>=1000){last=now;await phase.publish({resource:"cargo:retained-check-source",mode:"shared",elapsedMs:now-began});await phase.yieldContinuation();}
    }});
    if(!verified.ok||verified.extra.length||verified.digest!==held.digest)throw Error("Retained Cargo check source changed");
    if(status!==0&&diagnostic!==null)throw new RetainedCargoCheckFailureV1(status,diagnostic);
    return status;
   })().finally(()=>{pending=undefined;});
  };
  try{return await body(selection,run);}finally{live=false;await pending;}
 });
}

/** 🧱️ Builds only the issued retained test executable using the original compiler configuration and retained lock custody. */
export async function runRetainedCargoTestBuildV1(workspace:string,plan:IssuedRetainedRustExecutablePlanV1,configuration:RepositoryCargoConfigurationViewV1,facts:CompilerCapacityFactsV1,operation:CargoRelayOperationV1,targetDirectory:string):Promise<string>{
 const [{requireRetainedRustExecutablePlanV1},{admitRepositoryCargoConfigurationEnvironmentV1,repositoryCargoConfigurationArgumentsV1},{requireLiveCompilerCapacityScopeV1},{withCargoJobPoolV1},{RetainedRustCargoArtifactV1,retainedRustCargoFramesV1}]=await Promise.all([
  import("../🏗️build/🦀️test-rust/📸️retained/👷️worker/🟦️.ts"),
  import("../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts"),
  import("../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🪆️scope/🟦️.ts"),
  import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🌱️growth/🟦️.ts"),
  import("../🏗️build/🦀️test-rust/📸️retained/👷️worker/🎛️terminal.ts"),
 ]);
 await requireRetainedRustExecutablePlanV1(plan,workspace);
 requireIssuedResourceControlInvocationV1(operation.control,operation.invocation);
 const {parallelism}=requireLiveCompilerCapacityScopeV1(facts,operation.control);
 const args=await repositoryCargoConfigurationArgumentsV1(configuration,plan.arguments);
 await admitRepositoryCargoConfigurationEnvironmentV1(configuration,configuration.environment,operation.storage,operation.control);
 if(operation.policy.compilerConfiguration!==join(plan.cwd,".cargo/config.toml"))throw Error("Exact retained Cargo compiler configuration required");
 const selected=new RetainedRustCargoArtifactV1(plan,targetDirectory);
 const environment={...configuration.environment,CARGO_NET_OFFLINE:"true",SEMIO_COMPILER_CAPACITY_HELD:"true",SEMIO_COMPILER_PARALLELISM:String(parallelism)};
 const status=await withCargoJobPoolV1({environment,granted:parallelism},env=>cargoStreamingStatusOwnedV1(args,plan.cwd,env,operation,{workspace,source:plan.cwd,output:{frames:retainedRustCargoFramesV1,observe:value=>selected.observe(value)}}));
 await requireRetainedRustExecutablePlanV1(plan,workspace);
 return selected.finish(status);
}

async function cargoStreamingStatusOwnedV1(args: readonly string[], cwd: string, env: NodeJS.ProcessEnv, operation:CargoRelayOperationV1,retained?:Readonly<{workspace:string;source:string;observeMessage?:(message:unknown)=>void;output?:Readonly<{frames:(stream:AsyncIterable<Buffer>)=>AsyncIterable<string>;observe:(value:unknown)=>void}>}>): Promise<number> {
  if(!operation||!operation.invocation)throw Error("Original Cargo relay operation required");requireIssuedResourceControlInvocationV1(operation.control,operation.invocation);const policy=readCargoArtifactBuildPolicyV1({SEMIO_CARGO_ARTIFACT_POLICY:JSON.stringify(operation.policy)},cwd),budgetMs=policy.budgetMs,control=requestedCompilerAdmissionControlV1(operation.control,budgetMs);
  checkResourceLeaseControl(control);requireNativeStorageReservationV1(operation.storage,control);if(operation.storage.allocation.kind!=="compiler-workspace")throw Error("Original compiler workspace storage required");await operation.storage.recheck();
  for(const name of ["CARGO_HOME","CARGO_TARGET_DIR","CARGO_BUILD_BUILD_DIR","TMPDIR","TMP","TEMP"]){const path=env[name];if(!path)throw Error("Bounded original Cargo relay environment required: "+name);requireNativeStoragePathV1(operation.storage.backing.root,path);}
  const workspace=retained?.workspace??getWorkspaceRoot(env);
  if(!retained)await prepareCargoWorkspaceInvocation(repositoryCargoPreparationStorageV1(workspace),workspace,args,cwd,env,control);
  const compiles=["build","rustc","check","run","clippy","test","bench","doc"].includes(args[0]??""),directories=cargoDirectories(workspace,env),observes=observesCargoInvocation(args,env);
  if(policy.buildDirectory!==directories.build)throw Error("Cargo relay compiler store differs from its original policy");if(compiles)args=cargoArtifactArgumentsV1(args,policy);
  const closing=compiles&&!retained?closePlanningV1({root:workspace,cwd,args,environment:env,signal:control.signal}):undefined,closed=closing?.kind==="closed"?closing:undefined;
  if(closing&&(closing.kind==="closed"||!closing.silent))process.stderr.write("[cargo] "+closing.notice+"\n");
  const lease=compiles?await acquireCargoBuildLeaseV1({directory:policy.leaseDirectory,buildDirectory:directories.build,targetDirectory:directories.target,args,signal:control.signal,control}):undefined;
  try{return await withCompilerWorkspaceSharedWriteV1(operation.storage,operation.policy.leaseDirectory,control,async()=>{
  const buildDirectory=observes?directories.build:undefined,provenanceRoot=env.SEMIO_TEST_ARTIFACT_DIR??(buildDirectory?join(buildDirectory,"semio-cargo-provenance"):undefined),builtAtMs=Date.now(),units:any[]=[],buildScripts:any[]=[],deferred:DeferredCargoSourcesV1|undefined=retained&&!retained.output?new Map():undefined;let admittedGraph:CargoCompilationGraphV1|undefined;
  if(compiles){
   const source=retained?.source??workspace,lockCustody=retained?{leaseDirectory:policy.leaseDirectory,receiptWorkspace:workspace,immutable:true}:undefined;
   const planning=actualCargoCompilerPlanningPortV1(),graph=await captureCargoCompilationGraphV1({workspaceRoot:source,cwd,program:"cargo",prefix:[],args,environment:env,maximumOutputBytes:cargoPlanningOutputBytesV1,...lockCustody?{lockCustody}:{},...closed?{closing:closed}:{}},control,planning);
   await admitCargoSourceBoundariesV1(graph,source,operation.sourceBoundary,control,actualCargoSourceAdmissionPortV1(env,cwd,operation.storage),undefined,deferred);admittedGraph=graph;await operation.storage.recheck();
  }
  if(provenanceRoot)requireNativeStoragePathV1(operation.storage.backing.root,provenanceRoot);
  {
  checkResourceLeaseControl(control);
  const configuration=policy.compilerConfiguration;if(compiles&&configuration===undefined)throw Error("Cargo relay compiler configuration required");if(compiles&&configuration!==undefined)await announcedSnapshotRebaseV1({buildDirectory:directories.build,root:dirname(dirname(configuration)),check:()=>checkResourceLeaseControl(control),languages:nativeProgressLanguagesV1(env),say:line=>{process.stderr.write(line+"\n");}});
  const child = startToolV1("cargo", [...closed?.invocation.args??args], { cwd, env: compiles||buildDirectory?{...env,CARGO_UNSTABLE_MTIME_ON_USE:"true",CARGO_TARGET_DIR:directories.target,CARGO_BUILD_BUILD_DIR:directories.build,SEMIO_COMPILER_RESOURCE_ROOT:join(directories.build,"semio-compiler-resources")}:env, stdio: ["inherit", "pipe", "pipe"], detached: process.platform !== "win32" });
  const stdout=closed?closed.stream(child.stdout!):child.stdout!,stderr=closed?closed.stream(child.stderr!):child.stderr!;
  const output=retained?.output;
  if(!output)stdout.pipe(process.stdout,{end:false});
  stderr.pipe(process.stderr,{end:false});
  let stopped:string|undefined,status=1,observationError:unknown;
  const stop=(reason:string):void=>{
   stopped??=reason;
   if(child.exitCode===null&&child.signalCode===null&&child.pid)terminateOwnedProcessTree(child.pid);
  };
  const observation=output||provenanceRoot?(async()=>{
   const lines=output?output.frames(stdout):createInterface({input:stdout,crlfDelay:Infinity});
   for await(const line of lines){
    let message;
    try{message=JSON.parse(line);}catch{continue;}
    output?.observe(message);
    retained?.observeMessage?.(message);
    if(!provenanceRoot)continue;
    if(message?.reason==="compiler-artifact")units.push({message,evidence:{version:1,kind:"discovery",paths:[],producer:null}});
    else if(message?.reason==="build-script-executed")buildScripts.push(message);
   }
  })().catch(error=>{observationError=error;stop("invalid Cargo output observation");}):Promise.resolve();
  const onSignal = (signal: NodeJS.Signals): void => stop(`stopped: the relay received ${signal}`),onOriginalAbort=()=>stop("original caller cancelled");
  control.signal.addEventListener("abort",onOriginalAbort,{once:true});if(control.signal.aborted)onOriginalAbort();
  const budget = budgetMs > 0 ? setTimeout(() => {
    console.error(`[budget] cargo ${args.join(" ")} exceeded ${budgetMs}ms — killed. ${budgetTimeoutHint("cargo")}`);
    stop(`exceeded ${budgetMs}ms`);
  }, budgetMs) : undefined;
  process.once("SIGINT", onSignal);
  process.once("SIGTERM", onSignal);
  try {
    const [code, signal] = await new Promise<[number | null, NodeJS.Signals | null]>((accept, reject) => {
      child.once("error", reject);
      child.once("close", (exitCode, exitSignal) => accept([exitCode, exitSignal]));
    });
    status = code ?? 1;
    await observation;
    if(observationError!==undefined)throw observationError;
    if(closed||output)await Promise.all([finished(stdout),finished(stderr)]);
    if (stopped || signal) throw new Error(`cargo ${args.join(" ")} ${stopped ?? `killed by signal ${signal}`}`);
    return status;
  } finally {
    if (budget) clearTimeout(budget);
    try {
      await observation;
      if (provenanceRoot) {
        const { writeCompletedCargoInvocationProvenanceV1, cargoProvenancePhysicalControlV1, cargoProvenanceProgressSinkV1 } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts");
        const manifest = cargoInvocationManifestV1(args, cwd);
        const custody=new CurrentPhysicalFilesV1();
        const physical=()=>new CurrentPhysicalOwnerV1(cwd,cargoProvenancePhysicalControlV1({cancelled:()=>Boolean(stopped)||control.signal.aborted,remainingMs:()=>control.remainingMilliseconds(),onProgress:cargoProvenanceProgressSinkV1(cargoProvenanceConsoleSinkV1("provenance"))}),custody);
        await writeCompletedCargoInvocationProvenanceV1(join(provenanceRoot, `cargo-unit-provenance-cargo-relay-${randomUUID()}.json`), { manifest, cwd, command: "cargo", args: [...args], buildDirectory: buildDirectory!, builtAtMs, status, cancelled: Boolean(stopped), units, buildScripts },new Map(),resolve(env.CARGO_HOME??join(homedir(),".cargo")),physical,{signal:control.signal},undefined,deferred&&admittedGraph&&status===0?staged=>verifyCargoGeneratedSourcesV1(admittedGraph!,deferred,staged.units,buildScripts,operation.storage.backing.root,control):undefined);
      }
    } finally {
      control.signal.removeEventListener("abort",onOriginalAbort);
      process.removeListener("SIGINT", onSignal);
      process.removeListener("SIGTERM", onSignal);
    }
  }
  }
  });}finally{lease?.release()}
}

/** ⚙️Shared `spawnSync` core for [[runCmd]]/[[runCmdStatus]]: throws on spawn error, budget timeout, or signal kill (printing `[budget]` first on timeout); otherwise returns the exit status. `cargo` runs through
 * [[CARGO_RELAY_SCRIPT]] (POSIX), so it never writes to an inherited, possibly non-blocking descriptor ([[cargoStreamingStatus]]). */
function runCmdInternal(cmd: string, args: string[], opts: RunCmdOpts): number {
  const budgetMs = opts.budgetMs ?? defaultBudgetMs(cmd);
  const formattedArgs = [...args];
  if (isHostRuntimeCommandV1(cmd)) {
    if (formattedArgs[0] && !formattedArgs[0].startsWith("-") && !formattedArgs[0].includes("/") && !formattedArgs[0].includes("\\") && !workspaceScriptExists(formattedArgs[0])) {
      const resolved = resolveWorkspaceBin(formattedArgs[0], opts.cwd ?? process.cwd());
      if (resolved) {
        formattedArgs[0] = resolved;
      }
    }
  }
  const relayed = cmd === "cargo", where = opts.cwd ?? process.cwd();
  const routed = relayed
    ? routeRegisteredCommandV1(runtimeCommandNameV1(), [CARGO_RELAY_SCRIPT, "relay", ...formattedArgs], where, { ...(opts.env ?? process.env), [CARGO_RELAY_BUDGET_ENV]: String(budgetMs) })
    : opts.shell ? { command: cmd, arguments: formattedArgs, environment: opts.env ?? process.env } : routeRegisteredCommandV1(cmd, formattedArgs, where, opts.env ?? process.env);
  const result = relayed
    ? spawnSync(routed.command, [...routed.arguments], {windowsHide:true,
        stdio: "inherit",
        cwd: opts.cwd,
        env: routed.environment as NodeJS.ProcessEnv,
        timeout: budgetMs > 0 ? budgetMs + 60_000 : 0,
        killSignal: "SIGTERM",
        shell: false,
      })
    : spawnSync(routed.command, [...routed.arguments], {windowsHide:true,
        stdio: "inherit",
        cwd: opts.cwd,
        env: routed.environment as NodeJS.ProcessEnv,
        timeout: budgetMs,
        killSignal: "SIGKILL",
        shell: opts.shell ?? false,
      });
  if (result.error) {
    if ((result.error as NodeJS.ErrnoException).code === "ETIMEDOUT") {
      console.error(`[budget] ${cmd} ${args.join(" ")} exceeded ${budgetMs}ms — killed. ${budgetTimeoutHint(cmd, opts.onTimeoutHint)}`);
    }
    throw result.error;
  }
  if (result.signal) throw new Error(`${cmd} ${args.join(" ")} killed by signal ${result.signal}`);
  return result.status ?? 1;
}

/**
 * ▶️Runs a subprocess with inherited stdio and an opt-in wall-clock budget (default [[defaultBudgetMs]]);
 * throws on non-zero exit, signal, or budget exceed (the `[budget]` line is printed
 * to stderr first so it survives a caller's try/catch, e.g. [[tryRun]]).
 */
export function runCmd(cmd: string, args: string[], opts: RunCmdOpts = {}): void {
  const status = runCmdInternal(cmd, args, opts);
  if (status !== 0) throw new Error(`${cmd} ${args.join(" ")} exited with status ${status}`);
}

/** 🔙️Like [[runCmd]] but returns the exit status instead of throwing on non-zero exit — for call sites
 *  that branch on it. Budget exceed still prints `[budget]` and throws (never silently returns a status). */
export function runCmdStatus(cmd: string, args: string[], opts: RunCmdOpts = {}): number {
  return runCmdInternal(cmd, args, opts);
}

/** 🔂️Like [[runCmd]] but ignores failures, including timeouts from an explicitly configured budget. */
export function tryRun(cmd: string, args: string[], opts: RunCmdOpts = {}): void {
  try {
    runCmd(cmd, args, opts);
  } catch {
  }
}

/** 🔍️ Resolves a Node tool from installation launchers or its package bin declaration in the caller and workspace scopes. */
export function resolveWorkspaceBin(binName: string, cwd: string = process.cwd()): string | null {
  const shortName = binName.includes("/") ? binName.split("/").pop()! : binName;
  for (const root of new Set([cwd, getWorkspaceRoot()])) {
    const launcher = join(root, "node_modules", ".bin", shortName);
    if (existsSync(launcher)) return launcher;
    const owner = join(root, "node_modules", binName), manifest = join(owner, "package.json");
    if (!existsSync(manifest)) continue;
    const { bin } = JSON.parse(readFileSync(manifest, "utf8")) as { bin?: string | Record<string, string> };
    const entry = typeof bin === "string" ? bin : bin?.[shortName];
    if (typeof entry !== "string") continue;
    const executable = resolve(owner, entry), path = relative(owner, executable).replaceAll("\\", "/");
    if (!isAbsolute(path) && path !== ".." && !path.startsWith("../") && existsSync(executable)) return executable;
  }
  return null;
}

let workspaceScriptNames: ReadonlySet<string> | null = null;

/** 📜️Whether the workspace `package.json` declares a script under `name`. A declared script is the
 * workspace's deliberate wrapper for that tool (`nx` routes through the caching bootstrap, which
 * owns the daemon-served project graph the async ES-module inference plugin needs), so `bun <name>`
 * must reach the script and never the bare `node_modules/.bin` entry of the same name. */
export function workspaceScriptExists(name: string): boolean {
  if (workspaceScriptNames === null) {
    const manifest = join(getWorkspaceRoot(), "package.json");
    const scripts = existsSync(manifest) ? (JSON.parse(readFileSync(manifest, "utf8")) as { scripts?: Record<string, string> }).scripts ?? {} : {};
    workspaceScriptNames = new Set(Object.keys(scripts));
  }
  return workspaceScriptNames.has(name);
}

/** 🟢️Runs a CLI tool using `node` synchronously in `cwd`, returning status code. */
export function runNodeBinStatus(args: string[], cwd: string = process.cwd(), env: NodeJS.ProcessEnv = process.env): number {
  const binName = args[0]!;
  const resolved = resolveWorkspaceBin(binName, cwd);
  const executable = resolved ?? binName;
  const result = runToolSyncV1("node", [executable, ...args.slice(1)], { cwd, env, shell: false, stdio: "inherit" });
  if (result.error) {
    console.error(result.error);
    return 1;
  }
  return result.status ?? 1;
}

/** 🔧️Runs a CLI tool using `node` synchronously in `cwd`. */
export function runNodeBin(args: string[], cwd: string = process.cwd(), env: NodeJS.ProcessEnv = process.env): void {
  const status = runNodeBinStatus(args, cwd, env);
  if (status !== 0) process.exit(status);
}

/** 🚦️ Compiler intent shared by all repository build families. */
export type SemioBuildMode = BuildMode;

/** 🏗️ Reads the explicit intent carried by Nx or the owning compiler invocation. */
export function semioBuildMode(): SemioBuildMode {
  return readBuildMode(process.env.SEMIO_BUILD_MODE);
}

/** 🚀️ Carries release intent to dependent compiler invocations. */
export function semioReleaseEnv(): NodeJS.ProcessEnv {
  return buildModeEnvironment("release");
}

/** 📂 Cargo output directory name for a profile (`dev` → `debug`). */
export function cargoProfileDir(profile: string): string {
  return profile === "dev" ? "debug" : profile;
}
