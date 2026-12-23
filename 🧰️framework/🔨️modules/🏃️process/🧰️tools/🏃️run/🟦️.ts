import { execFile, spawn, spawnSync, type ChildProcess, type ChildProcessByStdio, type StdioOptions } from "node:child_process";
import type { Readable, Writable } from "node:stream";
import { realpathSync } from "node:fs";
import { availableParallelism } from "node:os";
import { isAbsolute, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { OwnedCommandFailure, runOwnedCommand, type OwnedCommandOptions, type OwnedCommandStreamV1 } from "../../🎛️owned-execution/🟦️.ts";
import { terminateOwnedChildTree } from "../../🪓️termination/🟦️.ts";
import { requireExplicitBunTestOperandsV1 } from "../../🧪️testing/🟨️bun/🚧️operands/🟦️.ts";
import { testCheckoutRootV1 } from "../../🧪️testing/🏖️sandbox/🛡️guard/🟦️.ts";
import { settleOwnedChildV1 } from "../../🎛️owned-execution/🏁️settlement/🟦️.ts";
import { hostCapacityDirectoryV1, hostFloorMegabytesV1, hostLearnCeilingV1, measuredHostPeakV1, learnableHostRunV1, newHostCapacityIdV1, readHostEstimateStoreV1, recordHostOutcomeV1, sizeGateRequestV1, sizeHostRequestV1, updateHostEstimateStoreV1, withHostCapacityV1, type HostActionKindV1, type HostCapacityPolicyV1, type HostCapacityPortsV1, type HostRunV1 } from "../../🏗️build/🌡️host-capacity/🟦️.ts";
import { hostProfileV1 } from "../../🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import { lockedCargoArgumentsV1 } from "../../🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts";
import { cargoSelectionPeakHintV1, cargoPeakHintOfLineageV1, cargoManifestDirectoryV1, readCargoLockV1, CARGO_GRANT_POLICY_V1, boundCargoRequestV1, cargoOffloadBookingV1, cargoOffloadGrantV1, cargoOffloadJobsV1, capCargoGrantJobsV1, cargoFrozenLockCommandV1, cargoGrantEnvironmentV1, cargoGrantJobsV1, cargoGrantLineageV1 } from "../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import { findToolV1, toolCommandNameV1, toolForCommandV1, toolCallerAllowedV1, toolLanguageV1, toolMessageV1, TOOL_REGISTRY_V1, type ToolEntryV1, type ToolRegistryV1 } from "../📖️registry/🟦️.ts";
import { resolveToolV1, systemToolHostV1, toolRootV1, type ToolHostV1, type ToolResolutionV1 } from "../🔎️resolve/🟦️.ts";
import { toolEnvironmentV1 } from "../🌿️environment/🟦️.ts";

/** 🛑️ Why a tool run did not produce a result: the code names the cause, the message is in the caller's language. */
export class ToolErrorV1 extends Error {
  readonly code: "unknown-tool" | "tool-missing" | "caller-refused" | "cancelled" | "output-limit" | "failed";
  readonly tool: string;
  readonly status: number | null;
  readonly signal: string | null;
  constructor(code: ToolErrorV1["code"], tool: string, message: string, outcome: Readonly<{ status: number | null; signal: string | null }> = { status: null, signal: null }) {
    super(message);
    this.name = "ToolErrorV1";
    this.code = code;
    this.tool = tool;
    this.status = outcome.status;
    this.signal = outcome.signal;
  }
}

/** 📣️ A progress event of one tool run. */
export type ToolProgressV1 = Readonly<{ phase: "admitting" | "running" | "finished"; tool: string; elapsedMs: number; status?: number | null }>;
/** 🎟️ What a tool asks the machine for before it starts. */
export type ToolCapacityAskV1 = Readonly<{ tool: string; operation: string; kind: HostActionKindV1 | undefined; label: string; arguments?: readonly string[]; cwd?: string }>;
/** 🚪️ Admits a tool run against machine capacity: waits fairly, hands the body the grant's environment, gives the grant back when the body ends. */
export type ToolAdmissionV1 = <T>(ask: ToolCapacityAskV1, body: (grant: Readonly<{ environment: Readonly<Record<string, string>>; jobs: number }>) => Promise<T>, signal?: AbortSignal) => Promise<T>;

/** ⚙️ What one tool run can be told. The names are the ones of Node's process options where they exist: `env` is the base environment the registry sanitizes (the process environment by default), `overrides` are explicit values that win over the registry's. */
export type ToolRunOptionsV1 = Readonly<{
  cwd?: string; root?: string; command?: string; env?: Readonly<Record<string, string | undefined>>; overrides?: Readonly<Record<string, string | undefined>>; signal?: AbortSignal; timeout?: number; killSignal?: NodeJS.Signals | number; label?: string;
  check?: boolean; capture?: boolean; expectedProbe?: string; firstProbeLine?: boolean; stdout?: OwnedCommandOptions["stdout"]; stdio?: StdioOptions; input?: string | Uint8Array; maxBuffer?: number; encoding?: BufferEncoding | "buffer";
  detached?: boolean; shell?: false; windowsHide?: boolean;
  onStdoutChunk?: (chunk: Uint8Array) => void;
  onLine?: (line: string, stream: OwnedCommandStreamV1) => void; onProgress?: (event: ToolProgressV1) => void; heavy?: boolean; admission?: ToolAdmissionV1 | false;
  caller?: string; trusted?: boolean; registry?: ToolRegistryV1; host?: ToolHostV1; cacheDirectory?: (...segments: string[]) => string;
}>;
/** 🏁️ What a finished tool run left behind. */
export type ToolRunResultV1 = Readonly<{ tool: string; command: string; arguments: readonly string[]; status: number | null; signal: string | null; stdout: string; stderr: string; durationMs: number; resolution: ToolResolutionV1 }>;

const TOOLS_SEGMENT = "/🔨️modules/🏃️process/🧰️tools/", TESTS_SEGMENT = "/🧰️tools/🧪️tests/", RUNTIME_SEGMENT = "/🔨️modules/⚙️runtime/";
let defaultAdmission: ToolAdmissionV1 | undefined;
const resolved = new Map<string, ToolResolutionV1>();

/** 🔧️ Installs the machine capacity gate every admitted tool run goes through; the repository entry installs it once. */
export function setDefaultToolAdmissionV1(admission: ToolAdmissionV1 | undefined): void { defaultAdmission = admission; }

/** 🏗️ Builds the admission port over the host capacity gate of the process module with an explicit policy. */
export function createToolAdmissionV1(policy: HostCapacityPolicyV1, ports: Readonly<{ environment?: NodeJS.ProcessEnv; directory?: string; write?: (line: string) => void; gate?: HostCapacityPortsV1 }> = {}): ToolAdmissionV1 {
  return async (ask, body, signal) => {
    const environment = ports.environment ?? process.env, cargo = ask.operation === CARGO_GRANT_POLICY_V1.operation && ask.arguments !== undefined, host = hostProfileV1(environment);
    const sized = sizeHostRequestV1(policy, { id: newHostCapacityIdV1(), operation: ask.operation, host, environment, ...cargo ? { preferredJobs: cargoGrantJobsV1(ask.arguments!, environment, availableParallelism()) } : {}, ...ask.kind === undefined ? {} : { kinds: [ask.kind] } });
    if (sized === undefined) return body({ environment: {}, jobs: 1 });
    const directory = ports.directory ?? hostCapacityDirectoryV1(environment), lineage = cargo ? cargoGrantLineageV1(ask.arguments!) : [], now = Date.now();
    const capacity = Math.max(0, host.totalMegabytes - hostFloorMegabytesV1(policy, host));
    let request = sized;
    const offload = cargo ? cargoOffloadGrantV1(ask.arguments!, environment, availableParallelism(), Math.min(sized.fixedMegabytes, CARGO_GRANT_POLICY_V1.orchestration.floorMegabytes)) : undefined;
    if (offload !== undefined) {
      const booking = cargoOffloadBookingV1(offload);
      request = { ...sized, minimumJobs: 1, preferredJobs: 1, fixedMegabytes: booking.wholeMegabytes, perJobMegabytes: 0, ...booking.leastMegabytes < booking.wholeMegabytes ? { minimumMegabytes: booking.leastMegabytes } : {} };
    } else if (cargo) {
      const store = readHostEstimateStoreV1(directory);
      request = boundCargoRequestV1(sizeGateRequestV1(policy, store, "cargo", sized, capacity, now, { declared: sized, lineage }), Math.floor(capacity * policy.estimates.maximumShareBasisPoints / 10000), cargoSelectionPeakHintV1(cargoPeakHintOfLineageV1(directory, lineage, readCargoLockV1(cargoManifestDirectoryV1(ask.arguments ?? [], ask.cwd ?? process.cwd()))), measuredHostPeakV1(policy, store, lineage, now)), lineage[1]?.split(":")[1]);
    }
    let failed = false;
    const learn = cargo && offload === undefined ? async (run: HostRunV1): Promise<void> => {
      if (failed || !learnableHostRunV1(run.status, { limited: run.limited === true, pressured: run.pressured === true, overran: run.peakMegabytes > Math.max(1, sized.fixedMegabytes + run.jobs * sized.perJobMegabytes) })) return;
      await updateHostEstimateStoreV1(directory, policy, store => recordHostOutcomeV1(policy, store, lineage, { operation: ask.operation, jobs: run.jobs, peakMegabytes: Math.min(run.peakMegabytes, hostLearnCeilingV1(policy, capacity)), defaultMegabytes: Math.max(1, sized.fixedMegabytes + run.jobs * sized.perJobMegabytes), activeMilliseconds: run.activeMilliseconds, peakAtMilliseconds: run.peakAtMilliseconds, endedAtMs: run.endedAtMs, keepPeak: true }), { now: Date.now });
    } : undefined;
    const controller = new AbortController(), forward = (): void => controller.abort(signal?.reason);
    signal?.addEventListener("abort", forward, { once: true });
    const control = Object.freeze({ signal: controller.signal, remainingMilliseconds: () => null, publish: () => undefined, yieldContinuation: () => new Promise<void>(done => setImmediate(done)) });
    try {
      return await withHostCapacityV1({ ...ports.gate, directory, policy, request, control, environment, ...learn === undefined ? {} : { learn }, ...ports.write === undefined ? {} : { write: ports.write } }, async handle => {
        const jobs = offload === undefined ? handle.jobs : cargoOffloadJobsV1(offload.jobs, offload.fixedMegabytes, offload.perJobMegabytes, handle.reservedMegabytes);
        const result = await body({ environment: cargo ? { ...handle.environment, ...cargoGrantEnvironmentV1(jobs, environment, ask.cwd ?? process.cwd()), ...offload === undefined ? {} : { [CARGO_GRANT_POLICY_V1.offload.localSlotsEnvironment]: String(Math.min(offload.localSlots, jobs)) } } : handle.environment, jobs });
        const outcome = result as { status?: number | null; signal?: string | null } | undefined;
        failed = typeof outcome === "object" && outcome !== null && (outcome.status !== undefined && outcome.status !== 0 || typeof outcome.signal === "string");
        return result;
      });
    } finally { signal?.removeEventListener("abort", forward); }
  };
}

/** 🧭️ Answers the repository-relative path of the first stack frame outside the tools module, or undefined when it cannot be told. */
export function toolCallerFileV1(root: string, stack: string = new Error().stack ?? ""): string | undefined {
  for (const line of stack.split("\n")) {
    const match = /(file:\/\/[^\s()]+?|\/[^\s()]+?|[A-Za-z]:[\\/][^\s()]+?):\d+:\d+\)?\s*$/u.exec(line);
    if (match === null) continue;
    let path = match[1]!;
    try { if (path.startsWith("file://")) path = fileURLToPath(path); } catch { continue; }
    if (path.includes(TOOLS_SEGMENT) && !path.includes(TESTS_SEGMENT) || path.includes(RUNTIME_SEGMENT)) continue;
    const direct = relative(root, path).split(sep);
    if (direct[0] !== "..") return direct.join("/");
    try { const real = relative(realpathSync(root), path).split(sep); return real[0] === ".." ? undefined : real.join("/"); } catch { return undefined; }
  }
  return undefined;
}

const entryOf = (toolId: string, options: ToolRunOptionsV1): { entry: ToolEntryV1; registry: ToolRegistryV1; language: ReturnType<typeof toolLanguageV1> } => {
  const registry = options.registry ?? TOOL_REGISTRY_V1, language = toolLanguageV1(options.env ?? process.env), entry = findToolV1(toolId, registry);
  if (entry === undefined) throw new ToolErrorV1("unknown-tool", toolId, toolMessageV1("unknownTool", { tool: toolId, known: registry.tools.map(tool => tool.id).join(", ") }, language, registry));
  return { entry, registry, language };
};

const normalizeCaller = (root: string, caller: string): string => {
  let path = caller;
  try { if (path.startsWith("file://")) path = fileURLToPath(path); } catch { return caller; }
  if (!isAbsolute(path)) return path.split(sep).join("/");
  const direct = relative(root, path).split(sep);
  if (direct[0] !== "..") return direct.join("/");
  try { const real = relative(realpathSync(root), path).split(sep); return real[0] === ".." ? caller : real.join("/"); } catch { return caller; }
};

const checkCaller = (entry: ToolEntryV1, registry: ToolRegistryV1, root: string, options: ToolRunOptionsV1, language: ReturnType<typeof toolLanguageV1>): void => {
  const environment = options.env ?? process.env, mode = environment.SEMIO_TOOL_GUARD ?? "refuse";
  if (mode === "off" || options.trusted === true || options.caller === undefined) return;
  const caller = normalizeCaller(root, options.caller);
  if (toolCallerAllowedV1(entry, caller, registry)) return;
  const message = toolMessageV1("callerRefused", { caller, tool: entry.id, allowed: entry.allowedCallers.join(", "), adapter: entry.adapter }, language, registry);
  if (mode === "warn") process.stderr.write(message + "\n"); else throw new ToolErrorV1("caller-refused", entry.id, message);
};

/** 🔎️ Resolves a tool on the host, remembering a hit per root so repeated runs do not search again. */
export function resolveRegisteredToolV1(entry: ToolEntryV1, root: string, options: ToolRunOptionsV1 = {}): ToolResolutionV1 {
  const registry = options.registry ?? TOOL_REGISTRY_V1, key = `${root}\0${entry.id}\0${options.command ?? ""}`, cached = entry.id !== "cc" && options.host === undefined && options.env === undefined && options.registry === undefined ? resolved.get(key) : undefined;
  if (cached !== undefined) return cached;
  const resolution = resolveToolV1(entry, options.host ?? systemToolHostV1(root, options.env ?? process.env), registry, 0, options.command);
  if (resolution.command !== null && options.host === undefined && options.env === undefined && options.registry === undefined) resolved.set(key, resolution);
  return resolution;
}

/** 🧭️ The executable a registered tool starts with on this host, for spawns that keep their own stdio and lifecycle (tests, probes); a missing tool throws `tool-missing` like `runToolV1`. */
export function registeredToolExecutableV1(toolId: string, root: string = toolRootV1()): string {
  const entry = findToolV1(toolId);
  if (entry === undefined) throw new ToolErrorV1("unknown-tool", toolId, `unknown tool ${toolId}`);
  const resolution = resolveRegisteredToolV1(entry, root);
  if (resolution.command === null) throw new ToolErrorV1("tool-missing", entry.id, `tool ${entry.id} is missing: ${resolution.tried.join(", ")}`);
  return resolution.command;
}

const prepare = (toolId: string, options: ToolRunOptionsV1) => {
  const { entry, registry, language } = entryOf(toolId, options), root = options.root ?? toolRootV1(options.cwd, options.env ?? process.env);
  checkCaller(entry, registry, root, options, language);
  const resolution = resolveRegisteredToolV1(entry, root, options);
  if (resolution.command === null) throw new ToolErrorV1("tool-missing", entry.id, toolMessageV1("toolMissing", { tool: entry.id, tried: resolution.tried.join(", "), command: entry.provision.hints?.[process.platform as "darwin"] ?? entry.provision.command }, language, registry));
  const environment = toolEnvironmentV1(entry, options.env ?? process.env, options.overrides ?? {}, { root, ...options.cacheDirectory === undefined ? {} : { cacheDirectory: options.cacheDirectory } }, registry);
  return { entry, registry, language, root, resolution, environment, cwd: options.cwd ?? root };
};

const capture = (command: string, args: readonly string[], cwd: string, environment: Record<string, string>, options: ToolRunOptionsV1, label: string, limitMessage: (limit:number) => string): Promise<{ status: number | null; signal: string | null; stdout: string; stderr: string }> => new Promise((accept, reject) => {
  if (options.signal?.aborted) { reject(new ToolErrorV1("cancelled", label, `${label}: cancelled`)); return; }
  const limit = options.maxBuffer ?? 8 * 1024 * 1024, out: Buffer[] = [], err: Buffer[] = [];
  let outBytes = 0, errBytes = 0, stdoutEnded = false, consumerFailure: {error: unknown} | undefined, stopped: "cancelled" | "timeout" | "output-limit" | undefined;
  const child = spawn(command, [...args], { cwd, env: environment, stdio: [options.input === undefined ? "ignore" : "pipe", "pipe", "pipe"], detached: process.platform !== "win32", windowsHide: true });
  const stop = (reason: NonNullable<typeof stopped>): void => { if (!stopped) { stopped = reason; terminateOwnedChildTree(child); } };
  const abort = (): void => stop("cancelled"), timer = options.timeout ? setTimeout(() => stop("timeout"), options.timeout) : undefined;
  options.signal?.addEventListener("abort", abort, { once: true });
  child.stdout?.on("data", (bytes: Buffer) => {
    if (stopped || consumerFailure) return;
    if (options.onStdoutChunk) {
      try { options.onStdoutChunk(bytes); }
      catch (error) { consumerFailure = {error}; terminateOwnedChildTree(child); }
      return;
    }
    outBytes += bytes.length;
    if (outBytes > limit) stop("output-limit"); else out.push(bytes);
  });
  child.stdout?.once("end", () => { stdoutEnded = true; });
  child.stderr?.on("data", (bytes: Buffer) => { errBytes += bytes.length; if (errBytes > limit) stop("output-limit"); else err.push(bytes); });
  if (options.input !== undefined) child.stdin?.end(options.input);
  child.once("error", error => { clearTimeout(timer); options.signal?.removeEventListener("abort", abort); reject(error); });
  void settleOwnedChildV1(child, label).then(({ code: status, signal, kind }) => {
    clearTimeout(timer);
    options.signal?.removeEventListener("abort", abort);
    if (stopped === "output-limit") { reject(new ToolErrorV1("output-limit", label, limitMessage(limit), {status,signal})); return; }
    if (stopped === "cancelled") { reject(new ToolErrorV1("cancelled", label, `${label}: cancelled`)); return; }
    if (consumerFailure) { reject(consumerFailure.error); return; }
    if (options.onStdoutChunk && stopped === undefined && (kind === "lost" || !stdoutEnded)) {
      reject(new ToolErrorV1("failed", label, `${label}: incomplete output stream / unvollständiger Ausgabestrom`, {status,signal})); return;
    }
    accept({ status: stopped === "timeout" ? null : status, signal: stopped === "timeout" ? "SIGTERM" : signal, stdout: Buffer.concat(out).toString("utf8"), stderr: Buffer.concat(err).toString("utf8") });
  });
});

function rustupCommandOffset(args: readonly string[]): number {
  let index = 0;
  while (["-v", "--verbose", "-q", "--quiet"].includes(args[index] ?? "")) index++;
  if (args[index++] !== "run") return -1;
  while (args[index] === "--install" || args[index] === "--") index++;
  if (!args[index++] || index >= args.length) return -1;
  while (args[index] === "--install" || args[index] === "--") index++;
  return index < args.length ? index : -1;
}

/** 🧷️ The arguments of a registered tool run: a Cargo run reads every lockfile under `--locked`, so no build, check, test, doc, run or metadata rewrites a `Cargo.lock` in the shared worktree; every other tool and command keeps its arguments.
 * @see ../../🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json */
function sealedToolArgumentsV1(entry: ToolEntryV1, options: ToolRunOptionsV1, args: readonly string[]): readonly string[] {
  return entry.id === "cargo" && toolCommandNameV1(options.command ?? entry.commands[0]!) === "cargo" ? lockedCargoArgumentsV1(args) : args;
}

/** 🏃️ Runs a registered tool: checks the declared caller (`caller: import.meta.url`; the static law reads the call sites, because a stack cannot attribute tail calls) against the registry, finds the executable, builds the sanitized environment, waits for machine capacity when the tool is heavy, and runs it with progress and process-tree cancellation. A failed run throws unless `check: false`; `capture: true` returns the output instead of forwarding it. */
export async function runToolV1(toolId: string, args: readonly string[], options: ToolRunOptionsV1 = {}): Promise<ToolRunResultV1> {
  const { entry, registry, language, resolution, environment, cwd } = prepare(toolId, options);
  const started = performance.now(), label = options.label ?? entry.id, command = resolution.command!;
  const requested = toolCommandNameV1(options.command ?? entry.commands[0]!);
  const offset = requested === "rustup" ? rustupCommandOffset(args) : -1;
  const delegated = offset >= 0 && args[offset] ? toolForCommandV1(args[offset]!, registry) : undefined;
  const owner = delegated ?? entry;
  const commandName = delegated ? toolCommandNameV1(args[offset]!) : requested;
  const sealed = owner.id === "cargo" && commandName === "cargo" ? [...args.slice(0, delegated ? offset + 1 : 0), ...lockedCargoArgumentsV1(delegated ? args.slice(offset + 1) : args)] : args;
  const commandArgs = delegated ? sealed.slice(offset + 1) : sealed;
  const fullArguments = [...resolution.prefix, ...sealed, ...resolution.suffix ?? []];
  const declaredCapacity = owner.capacity.rules?.find(rule => rule.command === commandName
    && (!rule.exactArguments || rule.argumentsPrefix.length === commandArgs.length)
    && rule.argumentsPrefix.every((value, index) => commandArgs[index] === value)) ?? owner.capacity;
  const capacity = commandName === "cargo" && declaredCapacity.operation === CARGO_GRANT_POLICY_V1.operation && options.heavy !== true && cargoFrozenLockCommandV1(commandArgs)
    ? { operation: "tool-query", kind: "script" } as const
    : declaredCapacity;
  const emit = (event: Omit<ToolProgressV1, "tool" | "elapsedMs">): void => options.onProgress?.({ tool: entry.id, elapsedMs: Math.round(performance.now() - started), ...event });
  const exempt = options.heavy === false && "lightExempt" in declaredCapacity && declaredCapacity.lightExempt === true;
  const admit = options.admission === false || exempt || owner.capacity.mode === "none" || owner.capacity.mode === "inherit" && options.heavy !== true ? undefined : options.admission ?? defaultAdmission;
  const execute = async (granted: Readonly<Record<string, string>>, invoked: readonly string[] = fullArguments): Promise<ToolRunResultV1> => {
    const childEnvironment = { ...environment, ...granted };
    emit({ phase: "running" });
    let status: number | null = 0, signal: string | null = null, stdout = "", stderr = "";
    if (options.onStdoutChunk && options.capture !== true) throw new ToolErrorV1("failed", label, `${label}: output streaming requires capture / Ausgabestrom erfordert Erfassung`);
    if (options.capture === true) {
      const limitMessage = (bytes: number) => toolMessageV1("outputLimit", {tool: entry.id, bytes}, language, registry);
      if (options.expectedProbe !== undefined) {
        if (entry.probe === undefined) throw new ToolErrorV1("failed", entry.id, toolMessageV1("failed", {tool: entry.id, status: "probe"}, language, registry));
        const probe = await capture(command, [...resolution.prefix, ...entry.probe.arguments, ...resolution.suffix ?? []], cwd, childEnvironment,
          {...options, input: undefined, onStdoutChunk: undefined, maxBuffer: 4096, timeout: 10000}, label, limitMessage);
        const observed=options.firstProbeLine?probe.stdout.split(/\r?\n/u,1)[0]?.trim():probe.stdout.trim();
        if (probe.status !== 0 || probe.signal !== null || observed !== options.expectedProbe) {
          throw new ToolErrorV1("failed", entry.id, toolMessageV1("failed", {tool: entry.id, status: probe.signal ?? "probe"}, language, registry));
        }
      }
      ({ status, signal, stdout, stderr } = await capture(command, invoked, cwd, childEnvironment, options, label, limitMessage));
    }
    else {
      try {
        await runOwnedCommand(command, [...invoked], cwd, label, options.timeout ?? 0, {
          env: childEnvironment, ...options.signal === undefined ? {} : { signal: options.signal }, ...options.stdout === undefined ? {} : { stdout: options.stdout },
          ...options.input === undefined ? {} : { input: options.input }, onLine: (line, stream) => { options.onLine?.(line, stream); },
          ...options.onProgress === undefined ? {} : { onProgress: () => emit({ phase: "running" }) },
        });
      } catch (error) {
        if (error instanceof OwnedCommandFailure) ({ status, signal } = error.outcome);
        else if (options.signal?.aborted) throw new ToolErrorV1("cancelled", entry.id, toolMessageV1("cancelled", { tool: entry.id }, language, registry));
        else throw error;
      }
    }
    emit({ phase: "finished", status });
    const result: ToolRunResultV1 = Object.freeze({ tool: entry.id, command, arguments: Object.freeze([...invoked]), status, signal, stdout, stderr, durationMs: performance.now() - started, resolution });
    if (options.check !== false && (status !== 0 || signal !== null)) throw new ToolErrorV1("failed", entry.id, toolMessageV1("failed", { tool: entry.id, status: signal ?? String(status) }, language, registry), { status, signal });
    return result;
  };
  if (admit === undefined) return execute({});
  emit({ phase: "admitting" });
  const cargo = commandName === "cargo" && capacity.operation === CARGO_GRANT_POLICY_V1.operation;
  return admit({ tool: owner.id, operation: capacity.operation ?? "command", kind: capacity.kind, label, ...cargo ? { arguments: commandArgs, cwd } : {} }, grant => {
    if (!cargo) {
      const environment = owner.id === "go" && options.expectedProbe !== undefined
        ? {...grant.environment, GOMAXPROCS: String(grant.jobs)}
        : grant.environment;
      return execute(environment, fullArguments);
    }
    const prefix = delegated ? args.slice(0, offset + 1) : [];
    return execute(grant.environment, [...resolution.prefix, ...prefix, ...capCargoGrantJobsV1(commandArgs, grant.jobs), ...resolution.suffix ?? []]);
  }, options.signal);
}

/** ⏱️ What a finished synchronous tool run left behind: Node's `spawnSync` result plus the resolution; `stdout` and `stderr` are strings under a text `encoding` and buffers otherwise. */
export type ToolSyncResultV1<T extends string | Buffer = Buffer> = Readonly<{ status: number | null; signal: NodeJS.Signals | null; stdout: T; stderr: T; error: Error | undefined; pid: number; resolution: ToolResolutionV1 }>;

/** 🧱️ Runs a registered tool to completion before returning, for short queries such as `git rev-parse` and for call sites that cannot await. A synchronous run cannot wait for machine capacity, so it joins the enclosing grant only; a failed run is part of the result unless `check: true` throws. */
export function runToolSyncV1(toolId: string, args: readonly string[], options: ToolRunOptionsV1 & Readonly<{ encoding: BufferEncoding }>): ToolSyncResultV1<string>;
export function runToolSyncV1(toolId: string, args: readonly string[], options?: ToolRunOptionsV1 & Readonly<{ encoding?: "buffer" }>): ToolSyncResultV1<Buffer>;
export function runToolSyncV1(toolId: string, args: readonly string[], options?: ToolRunOptionsV1): ToolSyncResultV1<string | Buffer>;
export function runToolSyncV1(toolId: string, args: readonly string[], options: ToolRunOptionsV1 = {}): ToolSyncResultV1<string | Buffer> {
  const { entry, registry, language, resolution, environment, cwd } = prepare(toolId, options);
  const sealed = sealedToolArgumentsV1(entry, options, args);
  requireExplicitBunTestOperandsV1(resolution.command!, [...resolution.prefix, ...sealed, ...resolution.suffix ?? []], cwd, environment, testCheckoutRootV1(cwd, environment as NodeJS.ProcessEnv) ?? cwd);
  const result = spawnSync(resolution.command!, [...resolution.prefix, ...sealed, ...resolution.suffix ?? []], {
    cwd, env: environment, encoding: options.encoding ?? "buffer", maxBuffer: options.maxBuffer ?? 64 * 1024 * 1024, windowsHide: true,
    ...options.stdio === undefined ? {} : { stdio: options.stdio }, ...options.timeout ? { timeout: options.timeout } : {}, ...options.killSignal === undefined ? {} : { killSignal: options.killSignal }, ...options.input === undefined ? {} : { input: options.input },
  });
  const outcome: ToolSyncResultV1<string | Buffer> = Object.freeze({ status: result.status, signal: result.signal, stdout: result.stdout ?? "", stderr: result.stderr ?? "", error: result.error, pid: result.pid, resolution });
  if (options.check === true && (outcome.status !== 0 || outcome.signal !== null || outcome.error !== undefined)) throw new ToolErrorV1("failed", entry.id, toolMessageV1("failed", { tool: entry.id, status: outcome.signal ?? String(outcome.status) }, language, registry), outcome);
  return outcome;
}

/** 🌊️ Starts a registered tool and answers its process at once, for streams, long runs and children the caller cancels itself (a stream exists only for a stdio entry set to `pipe`); the registry resolves the executable and sanitizes the environment, every other option is Node's. */
export function startToolV1(toolId: string, args: readonly string[], options: ToolRunOptionsV1 = {}): ChildProcessByStdio<Writable, Readable, Readable> {
  const { entry, resolution, environment, cwd } = prepare(toolId, options);
  const sealed = sealedToolArgumentsV1(entry, options, args);
  requireExplicitBunTestOperandsV1(resolution.command!, [...resolution.prefix, ...sealed, ...resolution.suffix ?? []], cwd, environment, testCheckoutRootV1(cwd, environment as NodeJS.ProcessEnv) ?? cwd);
  return spawn(resolution.command!, [...resolution.prefix, ...sealed, ...resolution.suffix ?? []], {
    cwd, env: environment, windowsHide: true, ...options.stdio === undefined ? {} : { stdio: options.stdio }, ...options.detached === undefined ? {} : { detached: options.detached }, ...options.signal === undefined ? {} : { signal: options.signal },
    ...options.timeout ? { timeout: options.timeout } : {}, ...options.killSignal === undefined ? {} : { killSignal: options.killSignal },
  }) as ChildProcessByStdio<Writable, Readable, Readable>;
}

const PROBE_MILLISECONDS = 10_000;
const probeArguments = (entry: ToolEntryV1, resolution: ToolResolutionV1): readonly string[] => [...resolution.prefix, ...entry.probe!.arguments, ...resolution.suffix ?? []];
const probeVersion = (entry: ToolEntryV1, stdout: string, stderr: string, succeeded: boolean): string | null => {
  const match = new RegExp(entry.probe!.pattern, "mu").exec(`${stdout}\n${stderr}`);
  return succeeded && match !== null ? match[1] ?? match[0] : null;
};

/** 🩺️ Asks a resolved tool for its version with the registry probe; null when the tool has no probe, is missing or does not answer in time. */
export function probeToolV1(entry: ToolEntryV1, resolution: ToolResolutionV1, environment: Readonly<Record<string, string | undefined>> = process.env, root: string = process.cwd()): string | null {
  if (entry.probe === undefined || resolution.command === null) return null;
  const result = spawnSync(resolution.command, probeArguments(entry, resolution), { cwd: root, env: toolEnvironmentV1(entry, environment, {}, { root }) , encoding: "utf8", timeout: PROBE_MILLISECONDS, windowsHide: true });
  return probeVersion(entry, result.stdout ?? "", result.stderr ?? "", result.status === 0);
}

/** 🩺️ Asks a resolved tool for its version without blocking the caller, so many tools are asked at once and the answer ends with the signal; the answer is the one of `probeToolV1`.
 * @see probeToolV1 */
export function probeToolAsyncV1(entry: ToolEntryV1, resolution: ToolResolutionV1, environment: Readonly<Record<string, string | undefined>> = process.env, root: string = process.cwd(), signal?: AbortSignal): Promise<string | null> {
  if (entry.probe === undefined || resolution.command === null) return Promise.resolve(null);
  return new Promise(accept => {
    try {
      execFile(resolution.command!, [...probeArguments(entry, resolution)], { cwd: root, env: toolEnvironmentV1(entry, environment, {}, { root }) as NodeJS.ProcessEnv, encoding: "utf8", timeout: PROBE_MILLISECONDS, windowsHide: true, ...signal === undefined ? {} : { signal } },
        (error, stdout, stderr) => accept(probeVersion(entry, stdout ?? "", stderr ?? "", error === null)));
    } catch { accept(null); }
  });
}

/** 🧵️ Waits for a started tool to end and answers its exit code (1 when a signal ended it or it never started). */
export function toolExitV1(child: ChildProcess): Promise<number> {
  return new Promise(accept => { child.once("error", () => accept(1)); child.once("close", code => accept(code ?? 1)); });
}
