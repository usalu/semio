#!/usr/bin/env repo
import { readFile } from "node:fs/promises";
import {isExactCargoSyncV1,isExactHubCargoSyncV1,isScopedCargoTupleV1} from "./native-cargo-admission.ts";
import {createHash} from "node:crypto";
import { basename, resolve } from "node:path";
import { spawn } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { terminateOwnedChildTreeGracefullyV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import { OwnedCommandFailure, ownedCommandExitCodeV1, type OwnedCommandOutcome } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📪️outcome/🟦️.ts";
import { newHostCapacityIdV1, readLiveHostCapacityReservationV1, readLiveHostGrantV1, withHostCapacityV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import { sizeHostRequestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import { hostCapacityDirectoryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import { ensureHostWardenV1, readHostWardenStateV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import { buildCapacityAskV1, HOST_INSTALL_TARGET_V1, requireRanHereV1, withBuildCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import { BUILD_HOST_CAPACITY_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import { formatStampProtocolV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs";
import { runWithStaleReexecV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs";
import { agentSessionAddressV1, currentAgentSessionV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const [cwd, ...argv] = process.argv.slice(2);
if (!cwd || !argv[0]) throw Error("Usage: native-exec.ts <cwd> <script> [args...]");
const target = process.env.NATIVE_EXEC_TARGET ?? "@semio-tech/framework-os-dev:activate-din4108-react-prototype";
const heldPlay = target === "@semio-tech/semio-tech-play:accept-release-norms";
const canonicalInstall = target === HOST_INSTALL_TARGET_V1 && argv[1] === "install";
const canonicalRun = heldPlay || canonicalInstall;
const { snapshotPlanRootsV1, snapshotReadHeldV1 } = await import(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts"));
const source = await snapshotPlanRootsV1(process.env, process.env.SEMIO_WORKSPACE_ROOT ?? root);
if (heldPlay && !source.snapshot || source.snapshot && (source.root !== root || !snapshotReadHeldV1(source.snapshot, source.root))) throw Error("Current held source required");
const sourceRoot = source.snapshot?.root ?? root;
const directory = resolve(sourceRoot, cwd);
const program = resolve(directory, argv[0]);
const environment = { SEMIO_BUILD_MODE: "prototype", ...process.env } as NodeJS.ProcessEnv;
const cargoScript="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/📜️script.ts";
const exactCargo=directory===sourceRoot&&isExactCargoSyncV1(target,program,resolve(sourceRoot,cargoScript),argv.slice(1));
const scopedName=basename(program),exactScoped=sourceRoot===root&&directory===import.meta.dir&&["sync-hub-cargo.ts","sync-framework-cargo.ts","sync-din4108-cargo.ts"].includes(scopedName)&&isExactHubCargoSyncV1(target,program,resolve(import.meta.dir,scopedName),argv.slice(1));
const scopedSource=exactScoped?await readFile(program,"utf8"):undefined,scopedManifest=scopedSource?[...scopedSource.matchAll(/\bmanifest="([^"]+)"/gu)]:[];
if(exactScoped&&(scopedManifest.length!==1||!isScopedCargoTupleV1(scopedName,scopedManifest[0]![1]!)))throw Error("Exact scoped Cargo script and manifest required");
const scopedDigest=scopedSource===undefined?undefined:createHash("sha256").update(scopedSource).digest("hex");
async function verifyCargoOriginal():Promise<void>{if(!exactCargo&&!exactScoped)return;if(exactScoped&&createHash("sha256").update(await readFile(program)).digest("hex")!==scopedDigest)throw Error("Exact scoped Cargo sync source changed");const project=JSON.parse(await readFile(resolve(sourceRoot,"📋️project.json"),"utf8"));if(project.name!=="workspace"||project.targets?.["deps-cargo"]?.options?.command!==`repo \"${cargoScript}\" sync cargo`)throw Error("Exact authored Cargo sync target required");}
await verifyCargoOriginal();
const policy = BUILD_HOST_CAPACITY_POLICY_V1;
const command = sizeHostRequestV1(policy, { id: newHostCapacityIdV1(), operation: "command" });
if (!command) throw Error("Repository command capacity policy is missing");
const browser = target === "@semio-tech/semio-tech-play:serve-standards" ||
  program === resolve(root, "🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/📜️script.ts") && argv[1] === "serve";
const browserBudget = browser && policy.envelopes.find(row => row.name === "end-to-end");
if (browser && !browserBudget) throw Error("Repository end-to-end capacity envelope is missing");
const releaseArgs = ["run", target, "--configuration=release", "--parallel=1"];
const releaseAsk = canonicalRun ? buildCapacityAskV1(releaseArgs, environment, policy) : undefined;
const releaseRequest = releaseAsk && sizeHostRequestV1(policy, { id: command.id, ...releaseAsk, environment });
if (canonicalRun && !releaseAsk || heldPlay && !releaseRequest?.minimumMegabytes) throw Error("Repository native run capacity policy is missing");
const memory = canonicalInstall ? policy.estimates.installFloorMegabytes ?? command.fixedMegabytes : releaseRequest?.minimumMegabytes ?? (browserBudget ? browserBudget.megabytes : exactCargo||exactScoped ? command.minimumMegabytes : command.fixedMegabytes);
const cpu = releaseRequest?.cpuPerJob ?? (browserBudget ? browserBudget.cpu : command.cpuPerJob);
const controller = new AbortController();
const signal = controller.signal;
const restart = formatStampProtocolV1();
const handlers = (["SIGINT", "SIGTERM"] as const).map(name => [name, () => controller.abort(name)] as const);
const control = {
  signal,
  remainingMilliseconds: () => null,
  publish: () => undefined,
  yieldContinuation: () => new Promise<void>(done => setImmediate(done)),
};

function requireReservation(env: NodeJS.ProcessEnv): void {
  const grant = readLiveHostCapacityReservationV1(env, policy);
  if (!grant || (canonicalRun ? readLiveHostGrantV1(env, grant.id, policy)?.operation !== releaseAsk?.operation : grant.retainReservation !== true) || grant.reservedMegabytes < memory || grant.cpu < cpu) {
    throw Error(`native-exec requires a live ${canonicalRun ? "" : "retained "}reservation of ${memory} MiB and ${cpu} core(s)`);
  }
}

/** 🪂️ Launches a target with its original script envelope after validating the task grant. Native compiler controllers keep their own compiler admission and count under the task grant. */
async function launch(env: NodeJS.ProcessEnv, signal: AbortSignal, arguments_: readonly string[], stageTarget: string): Promise<OwnedCommandOutcome> {
  requireReservation(env);
  signal.throwIfAborted();
  const { createScriptProcessEnvelope, readScriptPolicy, scriptProcessEnvironment } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
  const { createBuildBootstrapCapabilitiesV1 } = await import(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts"));
  const { issueRepositoryScriptProvidersV1 } = await import(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts"));
  issueRepositoryScriptProvidersV1(env);
  const envelope = createScriptProcessEnvelope(readScriptPolicy({ version: 1, owner: "native-exec", maximumElapsedMilliseconds: 0 }), await createBuildBootstrapCapabilitiesV1(sourceRoot, ["run", stageTarget], env), Date.now());
  requireReservation(env);
  signal.throwIfAborted();
  await verifyCargoOriginal();
  requireReservation(env);
  const mapped=env.SEMIO_HELD_EXACT_RESOLVER==="1";if(mapped&&!new Set([resolve(import.meta.dir,"retained-exact-resolver-probe.ts"),resolve(import.meta.dir,"retained-resolver-child-probe.ts"),resolve(import.meta.dir,"retained-exact-issuer-law.ts")]).has(resolve(directory,arguments_[0]!)))throw Error("The retained resolver is limited to its ticket-owned probes");
  const config=resolve(import.meta.dir,resolve(directory,arguments_[0]!)===resolve(import.meta.dir,"retained-exact-issuer-law.ts")?"retained-source-resolver-overlay-probe.json":"retained-source-resolver-probe.json");
  const command=mapped?["tools","exec","--light","bun","--","--tsconfig-override",config,...arguments_]:arguments_;
  const child = spawn("repo", command, { cwd: directory, stdio: "inherit", windowsHide: true, env: scriptProcessEnvironment(envelope, env) as NodeJS.ProcessEnv });
  let cleanup: Promise<void> | undefined;
  const stop = () => {
    cleanup ??= terminateOwnedChildTreeGracefullyV1(child, { initialSignal: signal.reason === "SIGINT" ? "SIGINT" : "SIGTERM" });
  };
  signal.addEventListener("abort", stop, { once: true });
  try {
    const outcome = await new Promise<OwnedCommandOutcome>((accept, reject) => {
      child.once("error", reject);
      child.once("close", (status, signal) => accept({ version: 1, status, signal }));
    });
    signal.throwIfAborted();
    return outcome;
  } finally {
    try { await cleanup; }
    finally { signal.removeEventListener("abort", stop); }
  }
}

/** 🔄️ Reopens the Original child under the same live capacity grant when it yields to the repository restart protocol. */
async function launchWithRestart(env: NodeJS.ProcessEnv, signal: AbortSignal, arguments_ = argv, stageTarget = target): Promise<number> {
  let status = 0;
  const outcome = await runWithStaleReexecV1(async () => {
    const terminal = await launch({ ...env }, signal, arguments_, stageTarget);
    if (terminal.signal === null && terminal.status === restart.exitCode) throw new OwnedCommandFailure("native-exec", terminal);
    status = ownedCommandExitCodeV1(terminal);
  }, {
    environment: env,
    outermost: true,
    ranMilliseconds: 0,
    sleep: (milliseconds: number) => sleep(milliseconds, undefined, { signal }),
    launch: ({ environment }) => launchWithRestart(environment, signal, arguments_, stageTarget),
  });
  return outcome.status === "completed" ? status : outcome.code;
}

/** 🛠️ Executes the installer’s authored build dependency before publishing its command. */
async function launchTargetPipeline(env: NodeJS.ProcessEnv, signal: AbortSignal): Promise<number> {
  if (canonicalInstall) {
    const { targets } = JSON.parse(await readFile(resolve(directory, "📋️project.json"), "utf8"));
    if (targets.install.dependsOn.length !== 1 || targets.install.dependsOn[0] !== "build" || targets.build.options.command !== `repo ${argv[0]} build`) {
      throw Error("Native installer build dependency changed");
    }
    const buildProgram = env.NATIVE_EXEC_VERIFIED_RELEASE_REPLAY === "1" ? resolve(import.meta.dir, "verified-release-replay.ts") : argv[0]!;
    const result = await launchWithRestart(env, signal, [buildProgram, "build"], "repo-mcp:build");
    if (result !== 0) return result;
  }
  return launchWithRestart(env, signal);
}

for (const [name, handler] of handlers) process.on(name, handler);
try {
  if (canonicalRun && environment.SEMIO_HOST_CAPACITY_GRANT === undefined && environment.SEMIO_HOST_CAPACITY_PLAN === undefined) {
    process.exitCode = requireRanHereV1(await withBuildCapacityV1(releaseArgs, environment, async ({ handle }) => {
      const currentSignal = handle?.preempted ? AbortSignal.any([signal, handle.preempted]) : signal;
      return launchTargetPipeline(environment, currentSignal);
    }, { cwd: root, repositoryRoot: root, control }));
  } else if (environment.SEMIO_HOST_CAPACITY_GRANT !== undefined || environment.SEMIO_HOST_CAPACITY_PLAN !== undefined) {
    process.exitCode = await launchTargetPipeline(environment, signal);
  } else {
    const request = { ...command, fixedMegabytes: memory, minimumMegabytes: memory, cpuPerJob: cpu, retainReservation: true, label: "native-exec" };
    const session = currentAgentSessionV1({ environment });
    const capacityDirectory = hostCapacityDirectoryV1(environment);
    ensureHostWardenV1();
    process.exitCode = await withHostCapacityV1({
      request, policy, environment, control, directory: capacityDirectory, warden: () => readHostWardenStateV1(capacityDirectory),
      session: { address: agentSessionAddressV1(session), weight: session.budget.weight },
    }, handle => launchWithRestart({ ...environment, ...handle.environment }, signal));
  }
} catch (error) {
  if (!signal.aborted) throw error;
  process.exitCode = signal.reason === "SIGINT" ? 130 : 143;
} finally {
  for (const [name, handler] of handlers) process.removeListener(name, handler);
}
