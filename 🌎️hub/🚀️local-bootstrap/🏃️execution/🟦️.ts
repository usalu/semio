import {withOrdinaryDescriptorLaneV1} from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📸️ordinary-lane/🟦️.ts";
import {prepareOwnedNodeNativeV1} from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🧲️native/🟦️.ts";
import {decodeCargoProvenanceV1} from "@semio-tech/process/native-receipt";
import {processPidExistsV1} from "../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { repositoryLeaseDirectoryV1, withRepositoryDevelopmentStateV1, withRepositoryDevelopmentStateTaskV1, type RepositoryDevelopmentStateV1, withRepositoryCacheStoreV1 } from "@semio-tech/repo-lib/storage";
import {AsyncLocalStorage} from "node:async_hooks";
import {lstat,mkdir,rm} from "node:fs/promises";
import {acquireQueuedResourceLease,withResourceLeases,checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,withContainedIssuedResourceControlV1,withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1,scriptResourceProcessEnvironmentV1,scriptInvocationEnvironment,type ScriptInvocation} from "@semio-tech/process/routing";
import {recheckCargoLiveOriginV1,withCapturedCargoArtifactsTaskV1,type CapturedCargoArtifactsV1,type CargoLiveOriginProofV1} from "@semio-tech/process/native-build";
import {withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,checkoutSnapshotPathV1,holdCheckoutSnapshotV1,requireCheckoutSnapshotRootV1} from "../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {concurrentEditErrorOfV1,concurrentEditV1,retryOnConcurrentEditV1} from "../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { withRepositoryPublishedCargoExecutableV1 } from "@semio-tech/repo-lib/cargo";
import { buildAdmittedCargoArtifactsV1 } from "@semio-tech/process/cargo-test";
import { readNativeCallerAuthorityV1, withArtifactScratchV1, withArtifactDestinationTaskV1 } from "@semio-tech/repo-lib/artifacts";
import {advanceLocalHubReadinessProgressV1,type LocalHubReadinessProgressV1,captureLocalHubStartV1,captureLocalHubRetainedSourceV1,isolatedLocalHubEnvironmentV1,type LocalHubRetainedSourceV1,localHubHostPolicyV1,advanceLocalHubHostStateV1,LocalHubHostLedgerV1,type LocalHubHostStateV1,type LocalHubStartDataV1} from "../🎛️host/🟦️.ts";
import { terminateOwnedChildTree } from "@semio-tech/process/execution";
import { randomBytes } from "node:crypto";
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative, resolve } from "node:path";
import type { Duplex } from "node:stream";
import { cargoTargetDirectory } from "@semio-tech/process/execution";

import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { GIS_INFERENCE_CHECKPOINT_CONTROL_FRAME_MAX_BYTES } from "../../💡️inference/🧬️schema/🟦️.ts";
import { authenticatedFrame, LOCAL_BOOTSTRAP_SCHEMA, type LocalProfile, verifyAuthenticatedFrame } from "../🛂authentication/🟦️.ts";
import { LOCAL_BOOTSTRAP_DEADLINE_MS, LocalFrameReader, writeLocalFrame } from "../📡️framing/🟦️.ts";
import { runToolSyncV1, startToolV1 } from "../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { runtimeCommandNameV1 } from "../../../🧰️framework/🔨️modules/⚙️runtime/🏷️identity/🟦️.ts";

/** ⏳ The span of NO OBSERVABLE PROGRESS that ends a readiness wait. It is not a total budget and
 * never was a good one: a total wall budget charges a booting hub for every millisecond the machine
 * spends on other work, so a launcher on a busy machine abandoned a hub that was still coming up
 * (measured 2026-09-21 by CE2 — two of three 7621 starts, while 17 rustc ran). The number is
 * unchanged from the total deadline it replaces: nothing here is a lengthened timeout. */
export const LOCAL_READINESS_STALL_BOUND_MS = 30_000;

/** ⏳ The no-progress span of a readiness wait over a hub that LOADS a trusted catalog at startup: the
 * hub's own startup loader declares its load stalled only after `TRUSTED_CATALOG_STARTUP_STALL_BOUND_MS`
 * (`🌎️hub/🏗️bootstrap/🦀️.rs`, 300 s) without a checkpoint, and a single unit (compiling or interpreting one
 * package's component) legitimately runs silent longer than {@link LOCAL_READINESS_STALL_BOUND_MS} on a busy
 * machine — measured 90 s for one unit (ticket 26/09/23 W1 §4.6). A waiter stricter than the hub's own bound
 * abandons a hub that is still loading. */
export const TRUSTED_CATALOG_READINESS_STALL_BOUND_MS = 300_000;

declare const localHubHostBrand:unique symbol;
/** 🏠️ Identifies a private retained executable and data owner; paths and receipts cannot mint it. */
export type LocalHubHostV1=Readonly<{readonly[localHubHostBrand]:true}>;
export type LocalHubStartOptions=LocalHubStartDataV1;
/** 📋️ Exposes actual retained Host facts only inside its enrolled consumer. */
export type LocalHubHostContextV1=Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;root:string;dataRoot:string;diagnosticsRoot:string;binaryPath:string;environment:Readonly<Record<string,string|undefined>>}>;
type HostScopeV1={readonly facts:LocalHubHostContextV1;readonly retainedSource?:LocalHubRetainedSourceV1;readonly isolatedBackend?:"sqlite";readonly ledger:LocalHubHostLedgerV1;readonly runs:Set<LocalHubRun>;readonly closing:Map<LocalHubRun,Promise<void>>;readonly runParent:string;readonly maximumOutputBytes:number;readonly maximumOutputLines:number;bodySettled:boolean;live:boolean;state:LocalHubHostStateV1};
type RunScopeV1={readonly host:HostScopeV1;readonly control:ResourceLeaseControl;readonly child:ChildProcess;readonly runRoot:string;readonly ledger:LocalHubHostLedgerV1;readonly terminal:Promise<void>;terminalFacts?:Promise<Readonly<{status:number|null;signal:NodeJS.Signals|null}>>;readonly identity:Readonly<{dev:bigint;ino:bigint}>;readonly output:Set<Promise<void>>;readonly cleanup:unknown[];terminationRequested:boolean;closed:boolean;finishing:boolean;failurePresent:boolean;failure:unknown;finish?:Promise<void>;timer?:ReturnType<typeof setInterval>;abort:()=>void;expectedTermination?:"graceful"|"crash"};
const hostSlotsV1=new WeakMap<ScriptInvocation,Set<number>>();
const localHubHostsV1=new WeakMap<LocalHubHostV1,HostScopeV1>(),localHubRunsV1=new WeakMap<LocalHubRun,RunScopeV1>(),hostFramesV1=new AsyncLocalStorage<Readonly<{host:LocalHubHostV1;control:ResourceLeaseControl}>>();
function throwHubFailuresV1(failures:readonly unknown[]):never{if(failures.length>1)throw new AggregateError(failures,"Local Hub body, accepted work and close failed");throw failures[0];}
function requireLocalHubHostV1(host:LocalHubHostV1):HostScopeV1{const scope=localHubHostsV1.get(host);if(!scope?.live)throw Error("Actual live local Hub Host required");requireIssuedResourceControlInvocationV1(scope.facts.control,scope.facts.invocation);for(const run of scope.runs){const record=localHubRunsV1.get(run);if(record?.failurePresent)throw record.failure;}return scope;}
function hostControlV1(host:LocalHubHostV1,scope:HostScopeV1):ResourceLeaseControl{const frame=hostFramesV1.getStore(),control=frame?.host===host?frame.control:scope.facts.control;requireIssuedResourceControlInvocationV1(control,scope.facts.invocation);requireIssuedResourceControlRefinementV1(scope.facts.control,control);return control;}
export type LocalHubRun = {
  readonly child:Readonly<{pid:number|undefined;exitCode:number|null;signalCode:NodeJS.Signals|null}>;
  readonly pipe: Duplex;
  readonly reader: LocalFrameReader;
  readonly channelKey: Buffer;
  readonly runId: string;
  readonly port: number;
  readonly runRoot: string;
  /** 🎫️ Whether this run asked the hub to also mint sessions from public credentials
   * (`OS_HUB_CREDENTIAL_SIGN_IN`). A development hub issues through the pipe alone by default; a run
   * that did not ask for public issuance must still see `/readyz` deny it, which is what
   * {@link localHubReadinessAdmitted} compares against. */
  readonly publicSessionIssuance: boolean;
  readonly output: () => string;
  readonly inferenceCheckpointPipe?: Duplex;
  readonly inferenceCheckpointReader?: LocalFrameReader;
  inferenceCheckpointEnteredJobId?: string;
  inferenceCheckpointProgress?: Readonly<{ progressCursor: number; completed: number; total: number }>;
  inferenceCheckpointReleased?: boolean;
};

/** 🔌 Reserves and releases one loopback port before a bounded child starts. */
export async function freeLoopbackPort(): Promise<number> {
  const server = createServer();
  await new Promise<void>((resolveListen, rejectListen) => server.once("error", rejectListen).listen(0, "127.0.0.1", resolveListen));
  const address = server.address();
  if (!address || typeof address === "string") throw new Error("local bootstrap launcher could not allocate a loopback port");
  await new Promise<void>((resolveClose, rejectClose) => server.close((error) => (error ? rejectClose(error) : resolveClose())));
  return address.port;
}

/** 🗺️ Resolves the workspace-cached debug Hub executable for native proofs. */
export function hubBinaryPath(repoRoot: string): string {
  return join(cargoTargetDirectory(repoRoot), "debug", process.platform === "win32" ? "os-hub.exe" : "os-hub");
}

/** 🔏️ The one trusted-catalog package list every loopback DEVELOPMENT hub publishes into a data root that holds none —
 * the hub's own bootstrap closure (stdio, gis) plus the collaboration editors (sourcing included, so a two-user curation document opens on the dev hub) — shared by `os-hub:dev` and the `dev s`
 * local hub owner so whichever dashboard command reaches a clean `hub-dev` root first publishes the same catalog. */
export const LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES = "stdio,stdio-text,gis,note,writer,draw,puzzle,sourcing,space";

/** 👥️ The local-bootstrap profiles a development hub declares: the developer every single-user row signs in as, and the
 * two humans the two-user rows (`👤️1`, `👤️2`) sign in as — each a distinct hub user reached through the session broker. */
export const LOCAL_HUB_DEVELOPMENT_PROFILES: readonly LocalProfile[] = Object.freeze([
  Object.freeze({ profileId: "developer", subject: "local-developer-01", displayName: "Local Developer", allowedClientClasses: Object.freeze(["native", "mcp", "react-relay"] as const) }),
  Object.freeze({ profileId: "user-1", subject: "local-user-01", displayName: "Local User One", allowedClientClasses: Object.freeze(["react-relay"] as const) }),
  Object.freeze({ profileId: "user-2", subject: "local-user-02", displayName: "Local User Two", allowedClientClasses: Object.freeze(["react-relay"] as const) }),
]);

/** 🛡️ The administrator a development hub declares for its operator surfaces (the admin SPA, the gates that read the hub's
 * own state): the one `admin-relay` profile, and the admin subject a run must declare for it. */
export const LOCAL_HUB_ADMINISTRATOR_PROFILE: LocalProfile = Object.freeze({ profileId: "administrator", subject: "local-administrator-01", displayName: "Local Administrator", allowedClientClasses: Object.freeze(["admin-relay"] as const) });
export const LOCAL_HUB_ADMINISTRATOR_SUBJECT = `semio.local.bootstrap/v1:${LOCAL_HUB_ADMINISTRATOR_PROFILE.subject}`;

/** 🎯 The single build target that stages the development executable every launch route reads. */
export const HUB_DEV_BINARY_TARGET = "os-hub:build-dev";

/** 🏗️ The injectable staging boundary: one attempt that returns the exit status of the build target. */
export type HubDevBinaryStaging = Readonly<{ stage: () => number }>;

const nativeHubDevBinaryStaging: HubDevBinaryStaging = {
  stage: () => runToolSyncV1(runtimeCommandNameV1(), ["repo", "run", HUB_DEV_BINARY_TARGET], { cwd: findWorkspaceRoot(), stdio: "inherit", shell: false }).status ?? -1,
};

/** 📦 Stages the development executable through its own build target on EVERY launch and returns its path. The build
 * hash over the hub's native sources decides freshness (a cache hit restores or keeps the matching binary), so a
 * launch route never boots a binary left behind by an older tree; a failed staging names the target.
 * @see ../../📦️packages/🦀️rust/📋️project.json `build-dev` */
export function hubDevBinaryPath(root: string, staging: HubDevBinaryStaging = nativeHubDevBinaryStaging): string {
  const path = join(root, "dist", "build-dev", process.platform === "win32" ? "os-hub.exe" : "os-hub");
  const status = staging.stage();
  if (status !== 0 || !existsSync(path)) throw new Error(`Missing staged os-hub dev binary: ${path}; staging it through \`repo run ${HUB_DEV_BINARY_TARGET}\` exited with status ${status}`);
  return path;
}

/** 🧾️ The `semio.cargo.binary-sources/v1` record every hub staging verb writes beside the `os-hub` executable. */
export const HUB_BINARY_SOURCES_FILE = "os-hub.sources.json";

/** 🔎️ The pid of the process listening on `port`. */
export function listeningProcessId(port: number): number {
  if (process.platform === "win32") {
    const answer = spawnSync("netstat", ["-ano", "-p", "TCP"], { encoding: "utf8" });
    const row = answer.stdout.split(/\r?\n/u).find((line) => new RegExp(`:${port}\\s+\\S+\\s+LISTENING\\s+\\d+`, "u").test(line));
    const pid = Number(row?.trim().split(/\s+/u).at(-1));
    if (!Number.isInteger(pid) || pid <= 0) throw new Error(`no process listens on port ${port}`);
    return pid;
  }
  const answer = spawnSync("lsof", ["-nP", `-iTCP:${port}`, "-sTCP:LISTEN", "-t"], { encoding: "utf8" });
  const pid = Number(answer.stdout.trim().split("\n")[0]);
  if (!Number.isInteger(pid) || pid <= 0) throw new Error(`no process listens on port ${port} (lsof status ${answer.status})`);
  return pid;
}

//#region 🔖️BackendServers
/** 🗄️ The external durable backends a hub runs on besides the built-in `fs`/`sqlite` pair. */
export type HubBackendName = "postgres" | "neo4j";

/** 🐳️ One backend server as its `🌎️hub/compose.yaml` service declares it: the container port, the readiness
 * probe and query client (the server's own tools, run inside the container), and the hub environment that
 * points BOTH durable halves (document store and directory) at a server reachable on `host:port`. */
export type HubBackendDefinition = Readonly<{
  service: HubBackendName;
  containerPort: number;
  ready: readonly string[];
  client: readonly string[];
  env: (host: string, port: number) => Readonly<Record<string, string>>;
}>;

/** 📜️ Every external backend, keyed by name. Credentials are the compose service's own development values. */
export const HUB_BACKENDS: Readonly<Record<HubBackendName, HubBackendDefinition>> = Object.freeze({
  postgres: Object.freeze({
    service: "postgres",
    containerPort: 5432,
    ready: Object.freeze(["pg_isready", "--username=semio", "--dbname=semio"]),
    client: Object.freeze(["psql", "--username=semio", "--dbname=semio", "--tuples-only", "--no-align", "--command"]),
    env: (host: string, port: number) => {
      const url = `postgres://semio:semio@${host}:${port}/semio`;
      return { OS_HUB_STORAGE_BACKEND: "postgres", OS_HUB_DATABASE_URL: url, OS_HUB_DIRECTORY_BACKEND: "postgres", OS_HUB_DIRECTORY_DATABASE_URL: url };
    },
  }),
  neo4j: Object.freeze({
    service: "neo4j",
    containerPort: 7687,
    ready: Object.freeze(["cypher-shell", "--username", "neo4j", "--password", "semio-hub", "RETURN 1"]),
    client: Object.freeze(["cypher-shell", "--username", "neo4j", "--password", "semio-hub", "--format", "plain"]),
    env: (host: string, port: number) => {
      const uri = `bolt://${host}:${port}`;
      return { OS_HUB_STORAGE_BACKEND: "neo4j", OS_HUB_NEO4J_URI: uri, OS_HUB_NEO4J_USER: "neo4j", OS_HUB_NEO4J_PASSWORD: "semio-hub", OS_HUB_DIRECTORY_BACKEND: "neo4j", OS_HUB_DIRECTORY_NEO4J_URI: uri, OS_HUB_DIRECTORY_NEO4J_USER: "neo4j", OS_HUB_DIRECTORY_NEO4J_PASSWORD: "semio-hub" };
    },
  }),
});

/** 🔎️ Narrows one argv word to a backend name, naming every accepted value when it is none. */
export function hubBackendName(value: string | undefined): HubBackendName {
  if (value === "postgres" || value === "neo4j") return value;
  throw new Error(`expected a hub backend (${Object.keys(HUB_BACKENDS).join(" | ")}), got ${JSON.stringify(value ?? "")}`);
}

/** 🏷️ Where the ONE shared development server of a backend lives: its compose project and container. Every
 * consumer — `os-hub-ts:backend-up`, `os-hub:dev-postgres`/`dev-neo4j` and the pg/neo4j gates — reuses it; a gate
 * isolates itself through {@link claimHubBackend}, never through a second server. */
export type HubBackendIdentity = Readonly<{ name: HubBackendName; project: string; container: string }>;

/** 🏷️ The identity of the shared development server of `name`. */
export function hubBackendIdentity(name: HubBackendName): HubBackendIdentity {
  const project = `semio-hub-backend-${name}`;
  return Object.freeze({ name, project, container: project });
}

/** 🐘️ A running, ready backend server: its identity, the loopback port its container port is published on, the
 * hub environment that selects it, and the in-container query client a gate counts live WAL writers with. */
export type HubBackendServer = Readonly<{ identity: HubBackendIdentity; host: string; port: number; env: Readonly<Record<string, string>>; client: readonly string[] }>;

/** 📈️ One observable step of a backend start (`engine` answered, `start` in progress, `ready`), with the seconds spent. */
export type HubBackendProgress = Readonly<{ name: HubBackendName; phase: "engine" | "start" | "ready"; elapsedSeconds: number }>;

/** 🎛️ Start options: cancellation (the half-started container is removed) and a progress sink. */
export type HubBackendStartOptions = Readonly<{ signal?: AbortSignal; onProgress?: (progress: HubBackendProgress) => void; readinessBoundMs?: number }>;

/** ⏳ How long a started container may stay unready before the start fails — the neo4j JVM measured ~25 s cold. */
export const HUB_BACKEND_READINESS_BOUND_MS = 180_000;

/** 🐳️ The container engine CLI. Cross-platform story: Docker Desktop on macOS and Windows, Docker Engine on
 * Linux, and docker-in-docker inside the devcontainer — in every case the engine publishes on THIS process's
 * loopback, so the server is always `127.0.0.1:<port>` and no host resolution differs by platform. */
export const HUB_BACKEND_ENGINE = "docker";

/** 🌐️ The loopback host every backend is published on and reached through. */
export const HUB_BACKEND_HOST = "127.0.0.1";

type EngineResult = Readonly<{ status: number; stdout: string; stderr: string }>;

function engine(repoRoot: string, args: readonly string[], options: Readonly<{ inherit?: boolean; signal?: AbortSignal }> = {}): Promise<EngineResult> {
  return new Promise((resolveRun, rejectRun) => {
    if (options.signal?.aborted) return rejectRun(new Error("hub backend start cancelled"));
    const child = startToolV1("docker", [...args], { cwd: repoRoot, shell: false, stdio: ["ignore", options.inherit ? "inherit" : "pipe", options.inherit ? "inherit" : "pipe"] });
    const out: Buffer[] = [];
    const err: Buffer[] = [];
    child.stdout?.on("data", (chunk: Buffer) => out.push(chunk));
    child.stderr?.on("data", (chunk: Buffer) => err.push(chunk));
    const abort = (): void => void child.kill("SIGTERM");
    options.signal?.addEventListener("abort", abort, { once: true });
    child.once("error", (error) => {
      options.signal?.removeEventListener("abort", abort);
      rejectRun(new Error(`${HUB_BACKEND_ENGINE} is not runnable (${error.message}); install Docker Desktop (macOS, Windows), Docker Engine (Linux) or the devcontainer docker-in-docker feature`));
    });
    child.once("close", (status) => {
      options.signal?.removeEventListener("abort", abort);
      if (options.signal?.aborted) return rejectRun(new Error("hub backend start cancelled"));
      resolveRun({ status: status ?? -1, stdout: Buffer.concat(out).toString("utf8"), stderr: Buffer.concat(err).toString("utf8") });
    });
  });
}

function composeArgs(repoRoot: string, identity: HubBackendIdentity): string[] {
  return ["compose", "--file", join(repoRoot, "🌎️hub", "compose.yaml"), "--project-name", identity.project, "--profile", identity.name];
}

/** 🩺️ The engine's server version, or a thrown error that names how to install one on this platform. */
export async function hubBackendEngineVersion(repoRoot: string): Promise<string> {
  const probe = await engine(repoRoot, ["info", "--format", "{{.ServerVersion}}"]);
  if (probe.status !== 0) throw new Error(`the ${HUB_BACKEND_ENGINE} daemon does not answer (${probe.stderr.trim() || `status ${probe.status}`}); start Docker Desktop (macOS, Windows) or the Docker Engine service (Linux)`);
  return probe.stdout.trim();
}

/** 🔭️ The live server of `identity`: running, published and answering its own readiness probe — or `undefined`.
 * Docker is the only record of it: nothing is cached on disk that could disagree with the engine. */
export async function hubBackendStatus(repoRoot: string, identity: HubBackendIdentity): Promise<HubBackendServer | undefined> {
  const definition = HUB_BACKENDS[identity.name];
  const running = await engine(repoRoot, ["inspect", "--format", "{{.State.Running}}", identity.container]);
  if (running.status !== 0 || running.stdout.trim() !== "true") return undefined;
  const published = await engine(repoRoot, ["port", identity.container, `${definition.containerPort}/tcp`]);
  const port = Number(/:(\d+)\s*$/m.exec(published.stdout.trim())?.[1]);
  if (published.status !== 0 || !Number.isInteger(port) || port <= 0) return undefined;
  if ((await engine(repoRoot, ["exec", identity.container, ...definition.ready])).status !== 0) return undefined;
  return Object.freeze({ identity, host: HUB_BACKEND_HOST, port, env: Object.freeze(definition.env(HUB_BACKEND_HOST, port)), client: Object.freeze([HUB_BACKEND_ENGINE, "exec", identity.container, ...definition.client]) });
}

/** 🧹️ Removes the container and the compose project's volumes of `identity`; a missing server is not an error.
 * Synchronous, so a gate's `process.once("exit")` teardown can call it. */
export function stopHubBackend(repoRoot: string, identity: HubBackendIdentity): void {
  runToolSyncV1("docker", ["rm", "--force", identity.container], { cwd: repoRoot, stdio: "ignore", shell: false });
  runToolSyncV1("docker", [...composeArgs(repoRoot, identity), "down", "--volumes", "--remove-orphans"], { cwd: repoRoot, stdio: "ignore", shell: false });
}

/** 🚀️ Returns the ready server of `identity`, starting it from its compose service when none runs. The image pull
 * streams the engine's own progress; the readiness wait reports every 5 s and is bounded by
 * {@link HUB_BACKEND_READINESS_BOUND_MS}. Cancellation or a failed start removes the half-started container. */
export async function ensureHubBackend(repoRoot: string, identity: HubBackendIdentity, options: HubBackendStartOptions = {}): Promise<HubBackendServer> {
  const started = Date.now();
  const report = (phase: HubBackendProgress["phase"]): void => options.onProgress?.({ name: identity.name, phase, elapsedSeconds: Math.round((Date.now() - started) / 1000) });
  report("engine");
  await hubBackendEngineVersion(repoRoot);
  const existing = await hubBackendStatus(repoRoot, identity);
  if (existing) return existing;
  const definition = HUB_BACKENDS[identity.name];
  try {
    await engine(repoRoot, ["rm", "--force", identity.container]);
    report("start");
    const port = await freeLoopbackPort();
    const run = await engine(repoRoot, [...composeArgs(repoRoot, identity), "run", "--detach", "--rm", "--name", identity.container, "--publish", `${HUB_BACKEND_HOST}:${port}:${definition.containerPort}`, definition.service], { inherit: true, signal: options.signal });
    if (run.status !== 0) throw new Error(`the ${identity.name} compose service did not start (status ${run.status})`);
    const bound = options.readinessBoundMs ?? HUB_BACKEND_READINESS_BOUND_MS;
    let reported = 0;
    for (;;) {
      if (options.signal?.aborted) throw new Error("hub backend start cancelled");
      const server = await hubBackendStatus(repoRoot, identity);
      if (server) {
        report("ready");
        return server;
      }
      const elapsed = Date.now() - started;
      if (elapsed > bound) throw new Error(`${identity.name} did not answer ${definition.ready[0]} within ${Math.round(bound / 1000)} s`);
      if (elapsed - reported >= 5_000) {
        reported = elapsed;
        report("start");
      }
      await new Promise<void>((resolveDelay) => setTimeout(resolveDelay, 1000));
    }
  } catch (error) {
    stopHubBackend(repoRoot, identity);
    throw error;
  }
}
/** 🗝️ One gate run's claim on the shared server: the hub environment and writer-probe client scoped to what the run
 * owns, and a synchronous `release` (safe inside a `process.once("exit")` handler). */
export type HubBackendClaim = Readonly<{ server: HubBackendServer; env: Readonly<Record<string, string>>; client: readonly string[]; release: () => void }>;

/** 🗝️ The file that serialises neo4j claims: Community edition serves exactly one database, so a claim owns the
 * whole server. It records the owning pid; a lease whose pid is gone is taken over. */
export function hubBackendLeasePath(repoRoot: string, name: HubBackendName): string {
  return join(repoRoot, ".🧬semio", "🌐hub", `backend-${name}.lease`);
}

function processAlive(pid: number): boolean {
  return processPidExistsV1(pid);
}

function takeLease(path: string): boolean {
  mkdirSync(dirname(path), { recursive: true });
  try {
    writeFileSync(path, String(process.pid), { flag: "wx" });
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    const owner = Number(readFileSync(path, "utf8").trim());
    if (Number.isInteger(owner) && owner > 0 && processAlive(owner)) return false;
    rmSync(path, { force: true });
    return takeLease(path);
  }
}

/** 🗝️ Claims the shared server of `name` for one gate run `owner` (letters, digits, `_`). postgres: a fresh
 * database `semio_run_<owner>` on the shared server, dropped on release. neo4j: the exclusive lease
 * ({@link hubBackendLeasePath}, waited for with progress and cancellation), then every node is deleted so the run
 * starts on an empty graph — a neo4j gate resets the shared development graph. */
export async function claimHubBackend(repoRoot: string, name: HubBackendName, owner: string, options: HubBackendStartOptions = {}): Promise<HubBackendClaim> {
  if (!/^[a-z0-9_]{1,40}$/.test(owner)) throw new Error(`hub backend claim owner must match [a-z0-9_]{1,40}, got ${JSON.stringify(owner)}`);
  const server = await ensureHubBackend(repoRoot, hubBackendIdentity(name), options);
  const exec = [HUB_BACKEND_ENGINE, "exec", server.identity.container];
  const run = (args: readonly string[]): number => spawnSync(args[0]!, args.slice(1), { cwd: repoRoot, stdio: "ignore", shell: false }).status ?? -1;
  if (name === "postgres") {
    const database = `semio_run_${owner}`;
    const admin = [...exec, "psql", "--username=semio", "--dbname=semio", "--command"];
    run([...admin, `DROP DATABASE IF EXISTS ${database} WITH (FORCE)`]);
    if (run([...admin, `CREATE DATABASE ${database}`]) !== 0) throw new Error(`could not create the run database ${database} on ${server.identity.container}`);
    const url = `postgres://semio:semio@${server.host}:${server.port}/${database}`;
    return Object.freeze({
      server,
      env: Object.freeze({ ...server.env, OS_HUB_DATABASE_URL: url, OS_HUB_DIRECTORY_DATABASE_URL: url }),
      client: Object.freeze([...exec, "psql", "--username=semio", `--dbname=${database}`, "--tuples-only", "--no-align", "--command"]),
      release: () => void run([...admin, `DROP DATABASE IF EXISTS ${database} WITH (FORCE)`]),
    });
  }
  const lease = hubBackendLeasePath(repoRoot, name);
  const started = Date.now();
  let reported = 0;
  while (!takeLease(lease)) {
    if (options.signal?.aborted) throw new Error("hub backend claim cancelled");
    if (Date.now() - reported >= 10_000) {
      reported = Date.now();
      options.onProgress?.({ name, phase: "start", elapsedSeconds: Math.round((reported - started) / 1000) });
    }
    await new Promise<void>((resolveDelay) => setTimeout(resolveDelay, 1000));
  }
  const release = (): void => {
    if (existsSync(lease) && readFileSync(lease, "utf8").trim() === String(process.pid)) rmSync(lease, { force: true });
  };
  if (run([...exec, ...HUB_BACKENDS.neo4j.client, "MATCH (n) CALL { WITH n DETACH DELETE n } IN TRANSACTIONS OF 10000 ROWS"]) !== 0) {
    release();
    throw new Error(`could not reset the shared neo4j graph on ${server.identity.container}`);
  }
  return Object.freeze({ server, env: server.env, client: server.client, release });
}
//#endregion 🔖️BackendServers

function narrowerHostControlV1(invocation:ScriptInvocation,current:ResourceLeaseControl,requested:ResourceLeaseControl):ResourceLeaseControl{requireIssuedResourceControlInvocationV1(current,invocation);requireIssuedResourceControlInvocationV1(requested,invocation);try{requireIssuedResourceControlRefinementV1(current,requested);return requested;}catch{requireIssuedResourceControlRefinementV1(requested,current);return current;}}

/** 🛂️ Requires actual live Host membership without exposing its private owner. */
export function requireLocalHubHostHandleV1(host:LocalHubHostV1):void{requireLocalHubHostV1(host);}

/** 🧵️ Accepts bounded Host work under its actual carried restriction before effects. */
export function withLocalHubHostTaskV1<T>(host:LocalHubHostV1,phaseControl:ResourceLeaseControl,body:(context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{const scope=requireLocalHubHostV1(host),current=hostControlV1(host,scope);const actual=narrowerHostControlV1(scope.facts.invocation,current,phaseControl);return scope.ledger.run(()=>withIssuedResourceOperationV1(actual,async()=>{checkResourceLeaseControl(actual);const result=await hostFramesV1.run({host,control:actual},()=>body(Object.freeze({...scope.facts,control:actual})));checkResourceLeaseControl(actual);return result;}));}

/** 🧊️ Borrows only the actual retained Host's source receipt while its Host task is enrolled. */
export function withRetainedLocalHubSourceV1<T>(host:LocalHubHostV1,phaseControl:ResourceLeaseControl,body:(source:LocalHubRetainedSourceV1)=>Promise<T>):Promise<T>{const scope=requireLocalHubHostV1(host);return withLocalHubHostTaskV1(host,phaseControl,async context=>{const source=scope.retainedSource;if(!source||context.invocation!==scope.facts.invocation||typeof body!=="function")throw Error("Actual retained source Hub Host required");const recheck=async()=>{checkResourceLeaseControl(context.control);if((await requireCheckoutSnapshotRootV1(source.root,context.workspace)).digest!==source.digest)throw Error("Retained Hub source receipt changed");checkResourceLeaseControl(context.control);};await recheck();const result=await body(source);await recheck();return result;});}

function beginLocalHubHostCloseV1(scope:HostScopeV1):void{if(scope.state.phase==="open")scope.state=advanceLocalHubHostStateV1(scope.state,"stop");scope.ledger.stop();for(const run of scope.runs)if(!scope.closing.has(run)){let work:Promise<void>;try{work=finishLocalHub(run);}catch(error){work=Promise.reject(error);}scope.closing.set(run,work);void work.catch(()=>{});}}

async function withLocalHubHostStorageV1<T>(invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,binaryPath:string,environment:Readonly<Record<string,string|undefined>>,retainedData:Readonly<{directory:string;environment:Readonly<Record<string,string|undefined>>}>|undefined,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>,retainedSource?:LocalHubRetainedSourceV1,isolatedBackend?:"sqlite"):Promise<T>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities),workspace=authority.repositoryRoot,mode=authority.original.buildMode,root=join(workspace,"🌎️hub"),slots=hostSlotsV1.get(invocation)??new Set<number>();hostSlotsV1.set(invocation,slots);let slot=0;while(slots.has(slot)&&slot<localHubHostPolicyV1().maximumActiveRuns)slot++;if(slot>=localHubHostPolicyV1().maximumActiveRuns)throw Error("Finite retained Hub Host capacity exhausted");slots.add(slot);
 try{return await withRepositoryCacheStoreV1(workspace,"diagnostics",invocation,phaseControl,(store,control)=>withArtifactScratchV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,request:{version:1,mode,owner:"hub/host/"+slot}},destination=>withArtifactDestinationTaskV1(destination,invocation,async sink=>{
  const dataRoot=retainedData?.directory??join(sink.directory,"data");if(dataRoot.length>localHubHostPolicyV1().maximumPathUnits)throw Error("Finite local Hub data path required");if(!retainedData)await mkdir(dataRoot);const identity=await lstat(dataRoot,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink())throw Error("Actual local Hub data root required");let held:HostScopeV1|undefined,value:T|undefined;const failures:unknown[]=[];
  try{value=await withRequestedIssuedResourceControlV1(sink.control,0,async control=>{
   const host=Object.freeze({})as LocalHubHostV1,facts=Object.freeze({invocation,control,workspace,root,dataRoot,diagnosticsRoot:sink.directory,binaryPath,environment:Object.freeze(isolatedBackend===undefined?{...environment,...retainedData?.environment,...sink.environment}:isolatedLocalHubEnvironmentV1(isolatedBackend,{...environment,...retainedData?.environment,...sink.environment}))}),scope:HostScopeV1={facts,...retainedSource?{retainedSource}:{},...isolatedBackend?{isolatedBackend}:{},ledger:new LocalHubHostLedgerV1(),runs:new Set(),closing:new Map(),runParent:sink.directory,maximumOutputBytes:Math.min(localHubHostPolicyV1().maximumOutputBytes,authority.transport.maximumBytes),maximumOutputLines:Math.min(localHubHostPolicyV1().maximumOutputLines,authority.transport.maximumLines),bodySettled:false,live:true,state:Object.freeze({phase:"open",runs:0,pending:0,births:0})};held=scope;localHubHostsV1.set(host,scope);let result:T|undefined;const errors:unknown[]=[];
   try{result=await withLocalHubHostTaskV1(host,control,async context=>{try{return await body(host,context);}finally{beginLocalHubHostCloseV1(scope);}});}catch(error){errors.push(error);}beginLocalHubHostCloseV1(scope);try{await scope.ledger.drain();}catch(error){if(!errors.includes(error))errors.push(error);}const settled=await Promise.allSettled([...scope.closing.values()]);for(const row of settled)if(row.status==="rejected"&&!errors.includes(row.reason))errors.push(row.reason);scope.ledger.close();if(errors.length)throwHubFailuresV1(errors);return result as T;
  });}catch(error){failures.push(error);}
  if(held){held.bodySettled=true;beginLocalHubHostCloseV1(held);const settled=await Promise.allSettled([...held.closing.values()]);for(const row of settled)if(row.status==="rejected"&&!failures.includes(row.reason))failures.push(row.reason);held.live=false;try{held.state=advanceLocalHubHostStateV1(held.state,"close");}catch(error){failures.push(error);}}
  try{const current=await lstat(dataRoot,{bigint:true});if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==identity.dev||current.ino!==identity.ino)throw Error("Local Hub data identity changed");}catch(error){failures.push(error);}if(failures.length)throwHubFailuresV1(failures);return value as T;
 })));}finally{slots.delete(slot);}
}

/** 🧪️ Borrows the exact retained executable into an independently paid candidate data lifetime. */
export function withLocalHubHostCandidateV1<T>(parent:LocalHubHostV1,phaseControl:ResourceLeaseControl,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{const isolatedBackend=requireLocalHubHostV1(parent).isolatedBackend;return withLocalHubHostTaskV1(parent,phaseControl,context=>withLocalHubHostStorageV1(context.invocation,context.control,context.binaryPath,context.environment,undefined,body,undefined,isolatedBackend));}
/** 📸️ Borrows the parent's genuine retained source for one private candidate Host. */
export function withRetainedLocalHubHostCandidateV1<T>(parent:LocalHubHostV1,phaseControl:ResourceLeaseControl,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{const isolatedBackend=requireLocalHubHostV1(parent).isolatedBackend;return withRetainedLocalHubSourceV1(parent,phaseControl,source=>withLocalHubHostTaskV1(parent,phaseControl,context=>withLocalHubHostStorageV1(context.invocation,context.control,context.binaryPath,context.environment,undefined,body,source,isolatedBackend)));}

/** 📦️ Retains one actual published Hub executable and paid ephemeral data until all runs close. */
export function withPublishedLocalHubHostV1<T>(invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{requireIssuedResourceControlInvocationV1(phaseControl,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities),manifest=join(authority.repositoryRoot,"🌎️hub/📦️packages/🦀️rust/Cargo.toml"),name=process.platform==="win32"?"os-hub.exe":"os-hub";return withRepositoryPublishedCargoExecutableV1(manifest,name,authority.repositoryRoot,authority.original.buildMode,invocation,phaseControl,(artifact,control)=>withLocalHubHostStorageV1(invocation,control,artifact.path,artifact.environment,undefined,body));}

/** 🗄️ Retains genuine non-recomputable development state without artifact-cache adoption or removal. */
export function withPublishedDevelopmentLocalHubHostV1<T>(invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,state:RepositoryDevelopmentStateV1,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{requireIssuedResourceControlInvocationV1(phaseControl,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities),manifest=join(authority.repositoryRoot,"🌎️hub/📦️packages/🦀️rust/Cargo.toml"),name=process.platform==="win32"?"os-hub.exe":"os-hub";return withRepositoryPublishedCargoExecutableV1(manifest,name,authority.repositoryRoot,authority.original.buildMode,invocation,phaseControl,(artifact,control)=>withDevelopmentLocalHubHostStorageV1(invocation,control,state,artifact.path,artifact.environment,body));}

/** 🔒️ Holds the retained development state and local Hub writer through the actual host lifetime. */
function withDevelopmentLocalHubHostStorageV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,state:RepositoryDevelopmentStateV1,binary:string,environment:Readonly<Record<string,string|undefined>>,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{
 return withRepositoryDevelopmentStateTaskV1(state,invocation,control,data=>withResourceLeases({
  directory:repositoryLeaseDirectoryV1(data.workspace),control:data.control,signal:data.control.signal,
  resources:[{resource:"local-hub:data:"+data.directory,mode:"exclusive"}]
 },()=>withRequestedIssuedResourceControlV1(data.control,0,actual=>withLocalHubHostStorageV1(invocation,actual,binary,environment,data,body))));
}

/** 🏗️ Produces the canonical managed Hub before acquiring its retained publication reader. */
export async function withBuiltLocalHubHostV1<T>(invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>,options:{readonly snapshotSources?:true;readonly snapshotSourceRoot?:string;readonly developmentState?:true;readonly isolatedBackend?:"sqlite"}={}):Promise<T>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);
  if(options.isolatedBackend!==undefined){isolatedLocalHubEnvironmentV1(options.isolatedBackend,{});if(options.developmentState)throw Error("Isolated Hub backend requires private data");}
 prepareOwnedNodeNativeV1(invocation,phaseControl,process.env);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),workspace=authority.repositoryRoot,owner="🌎️hub/📦️packages/🦀️rust/Cargo.toml",manifest=join(workspace,owner),name=process.platform==="win32"?"os-hub.exe":"os-hub";
 const snapshotOnly=options.snapshotSourceRoot!==undefined;
 if(snapshotOnly&&(options.snapshotSources||options.developmentState||authority.original.buildMode!=="release"))throw Error("Exclusive release snapshot Hub source required");
 let serving=false,retainedSource:LocalHubRetainedSourceV1|undefined;
 const build=async(sourceRoot:string,attemptControl:ResourceLeaseControl=phaseControl,artifactLaneOrdinary?:unknown)=>{
  let expected:Readonly<{digest:string;bytes:number;permissions:number;observationSha256:string;liveOrigin?:CargoLiveOriginProofV1}>|undefined;
  const pinned=sourceRoot!==workspace,sourceManifest=pinned?checkoutSnapshotPathV1({root:sourceRoot,origin:workspace},manifest):manifest;
  await buildAdmittedCargoArtifactsV1(sourceManifest,["--bin","os-hub"],workspace,{
   producer:"artifact",invocation,control:attemptControl,
   ...(pinned?{sourceRoot,artifactLaneOrdinary,...snapshotOnly?{}:{liveSourceOrigin:{workspace,control:attemptControl}}}:{}),
   consume:capture=>withCapturedCargoArtifactsTaskV1(capture,async view=>{
    const path=view.files.get(name);if(!path||view.owner!==owner||pinned&&!snapshotOnly&&!view.liveOrigin)throw Error("Actual built Hub deliverable required");
    const facts=await lstat(path),observation=decodeCargoProvenanceV1(view.observation),outputs=observation.units.flatMap(unit=>unit.artifacts).filter(row=>row.stagedPath?.replaceAll("\\","/").split("/").at(-1)===name);
    if(observation.status!==0||observation.cancelled||outputs.length!==1||!outputs[0]?.sha256||outputs[0].sha256!==outputs[0].stagedSha256||!facts.isFile()||facts.isSymbolicLink()||facts.nlink!==1||facts.size<1)throw Error("Exact completed Hub source and published output binding required");
    expected=Object.freeze({digest:outputs[0].stagedSha256,bytes:facts.size,permissions:facts.mode&0o777,observationSha256:view.observationSha256,...view.liveOrigin?{liveOrigin:view.liveOrigin}:{}});
    await view.recheck();
   })
  });
  const read=(readPhase:ResourceLeaseControl,state?:RepositoryDevelopmentStateV1)=>withRepositoryPublishedCargoExecutableV1(snapshotOnly?sourceManifest:manifest,name,workspace,authority.original.buildMode,invocation,readPhase,async(artifact,control)=>{
   if(!expected||artifact.receipt.digest!==expected.digest||artifact.receipt.bytes!==expected.bytes||artifact.receipt.permissions!==expected.permissions)throw Error("Current Hub publication differs from the actual completed producer binding");
   if(expected.liveOrigin)await recheckCargoLiveOriginV1(expected.liveOrigin,control,expected.observationSha256);
   serving=true;
   return state===undefined
     ?withLocalHubHostStorageV1(invocation,control,artifact.path,artifact.environment,undefined,body,retainedSource,options.isolatedBackend)
    :withDevelopmentLocalHubHostStorageV1(invocation,control,state,artifact.path,artifact.environment,body);
  },snapshotOnly?{sourceRoot}:undefined);
  return options.developmentState
   ?withRepositoryDevelopmentStateV1(invocation,attemptControl,(state,statePhase)=>read(statePhase,state))
   :read(attemptControl);
 };
 const buildHeld=(snapshot:Readonly<{root:string;digest:string}>,control:ResourceLeaseControl)=>withOrdinaryDescriptorLaneV1(workspace,snapshot.root,snapshot.digest,invocation,control,lane=>build(snapshot.root,control,lane));
 if(snapshotOnly)return withExistingCheckoutSnapshotV1(workspace,options.snapshotSourceRoot!,phaseControl.signal,async snapshot=>{
  retainedSource=captureLocalHubRetainedSourceV1({root:snapshot.root,digest:snapshot.digest});
  return withOrdinaryDescriptorLaneV1(workspace,snapshot.root,snapshot.digest,invocation,phaseControl,lane=>build(snapshot.root,phaseControl,lane));
 });
 if(!options.snapshotSources)return build(workspace);
 const originalSource=authority.sourceRoot;
 if(originalSource!==workspace){
  const snapshot=await requireCheckoutSnapshotRootV1(originalSource,workspace);
  await holdCheckoutSnapshotV1(workspace,basename(originalSource));
  return buildHeld({root:originalSource,digest:snapshot.digest},phaseControl);
 }
 const [{withRepositoryCargoPreparationV1,repositoryCargoPreparationStorageV1},{prepareCargoWorkspaceInvocation}]=await Promise.all([
  import("../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts"),
  import("../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts")
 ]);
 const storage=repositoryCargoPreparationStorageV1(workspace,authority.codeRoot),environment=scriptInvocationEnvironment(invocation,{...process.env,SEMIO_CARGO_PREPARATION_STORAGE:JSON.stringify(storage)});
 return retryOnConcurrentEditV1("build",async()=>{
  try{
   const attempt=await withContainedIssuedResourceControlV1(phaseControl,async control=>{
    await withRepositoryCargoPreparationV1(workspace,workspace,invocation,control,environment,(bounded,phase)=>prepareCargoWorkspaceInvocation(storage,workspace,["build","--manifest-path",manifest,"--bin","os-hub"],workspace,bounded,phase.leaseControl));
    const report=(message:string)=>{checkResourceLeaseControl(control);process.stderr.write("[hub-source] "+message+"\n");};
    const lease=await acquireQueuedResourceLease({directory:storage.leaseDirectory,resource:`cargo-preparation:${workspace}`,mode:"shared",owner:randomBytes(16).toString("base64url"),signal:control.signal,control});
    let released=false;
    try{return await withCheckoutSnapshotV1({workspace,signal:control.signal,onProgress:event=>report(event.text),onEvent:report},async snapshot=>{
     lease.release();released=true;
     const built=await withContainedIssuedResourceControlV1(control,attemptControl=>buildHeld(snapshot,attemptControl));
     if(built.status==="failed")throw built.error;
     return built.value;
    });}finally{if(!released)lease.release();}
   });
   if(attempt.status==="failed")throw attempt.error;
   return attempt.value;
  }catch(error){
   const change=concurrentEditErrorOfV1(error);
   if(change&&!serving)throw concurrentEditV1(change.reason,change.path,change.message,"build");
   throw error;
  }
 },{signal:phaseControl.signal,retryable:()=>!serving});
}

/** 🦀️ Mints a candidate Host only inside the real completed Cargo producer token lifetime. */
export function withCapturedLocalHubHostV1<T>(invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,capture:CapturedCargoArtifactsV1,body:(host:LocalHubHostV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{requireIssuedResourceControlInvocationV1(phaseControl,invocation);return withCapturedCargoArtifactsTaskV1(capture,async view=>{const actual=narrowerHostControlV1(invocation,view.control,phaseControl),workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot,owner=relative(workspace,join(workspace,"🌎️hub/📦️packages/🦀️rust/Cargo.toml")).replaceAll("\\","/"),binary=view.files.get(process.platform==="win32"?"os-hub.exe":"os-hub");if(view.owner!==owner||!binary)throw Error("Exact completed Hub producer required");return withLocalHubHostStorageV1(invocation,actual,binary,scriptInvocationEnvironment(invocation,process.env),undefined,body);});}

/** 🚀 Starts one genuine Host child and retains birth, handshake and terminal ownership. */
export function startLocalHub(host:LocalHubHostV1,profiles:readonly LocalProfile[],options:LocalHubStartOptions={}):Promise<LocalHubRun>{
 const scope=requireLocalHubHostV1(host),control=hostControlV1(host,scope),captured=captureLocalHubStartV1(profiles,options);scope.state=advanceLocalHubHostStateV1(scope.state,"run-start");const birth=scope.state.births;let born=false;
 try{return scope.ledger.run(async()=>{try{return await withIssuedResourceOperationV1(control,async()=>{
  let created:Readonly<{path:string;dev:bigint;ino:bigint}>|undefined,receiver:Readonly<{child:ChildProcess;record:RunScopeV1}>|undefined,key:Buffer|undefined;try{const runId=randomBytes(16).toString("hex"),channelKey=randomBytes(32);key=channelKey;const runRoot=join(scope.runParent,"r"+birth.toString(16));if(runRoot.length>localHubHostPolicyV1().maximumPathUnits)throw Error("Finite local Hub run path required");if(scope.state.phase!=="open")throw Error("Local Hub Host birth admission closed");
   checkResourceLeaseControl(control);await mkdir(runRoot);const facts=await lstat(runRoot,{bigint:true});if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Actual created Hub run root required");created=Object.freeze({path:runRoot,dev:facts.dev,ino:facts.ino});const port=captured.options.port??await freeLoopbackPort(),env:NodeJS.ProcessEnv={...scope.facts.environment,OS_HUB_MODE:"development",OS_HUB_BIND:"127.0.0.1",OS_HUB_PORT:String(port),OS_HUB_DATA:scope.facts.dataRoot};
   env.OS_HUB_CREDENTIAL_SIGN_IN=captured.options.credentialSignIn?"1":"0";if(captured.options.traceLevel)env.SEMIO_TRACE_LEVEL=captured.options.traceLevel;delete env.SEMIO_TRACE_SINK;delete env.OS_HUB_TRUSTED_CATALOG_BUNDLE;delete env.OS_HUB_TRUSTED_CATALOG_PROFILE;delete env.OS_HUB_BINARY;delete env.S_USER;for(const name of Object.keys(env))if(/^S_.*TOKEN$/u.test(name))delete env[name];if(captured.options.inferenceCheckpointControl)env.OS_HUB_TEST_INFERENCE_CHECKPOINT_FD="4";else delete env.OS_HUB_TEST_INFERENCE_CHECKPOINT_FD;if(captured.options.adminToken)env.OS_HUB_ADMIN_TOKEN=captured.options.adminToken;else delete env.OS_HUB_ADMIN_TOKEN;if(captured.options.adminSubjects?.length)env.OS_HUB_ADMIN_SUBJECTS=captured.options.adminSubjects.join(",");else delete env.OS_HUB_ADMIN_SUBJECTS;if(captured.options.isolatedSecuritySmoke){env.OS_HUB_STORAGE_BACKEND="fs";env.OS_HUB_DIRECTORY_BACKEND="sqlite";delete env.OS_HUB_ADMIN_DIR;}
   checkResourceLeaseControl(control);const outputMode="pipe",child=spawn(scope.facts.binaryPath,[],{cwd:scope.facts.root,env:scriptResourceProcessEnvironmentV1(control,env),shell:false,detached:process.platform!=="win32",stdio:["ignore",outputMode,outputMode,"pipe",captured.options.inferenceCheckpointControl?"pipe":"ignore"]});
   let resolveTerminal!:()=>void;const terminal=new Promise<void>(done=>resolveTerminal=done),record:RunScopeV1={host:scope,control,child,runRoot,ledger:new LocalHubHostLedgerV1(),terminal,identity:Object.freeze({dev:facts.dev,ino:facts.ino}),output:new Set(),cleanup:[],terminationRequested:false,closed:false,finishing:false,failurePresent:false,failure:undefined,abort:()=>{}};child.once("error",error=>{if(!record.failurePresent){record.failurePresent=true;record.failure=error;}});child.once("close",(code,signal)=>{if(!record.finishing&&!record.failurePresent&&(record.expectedTermination==="crash"?signal!=="SIGKILL":code!==0||signal!==null)){record.failurePresent=true;record.failure=Error("Local Hub child failed: "+String(code??signal));}record.closed=true;clearInterval(record.timer);control.signal.removeEventListener("abort",record.abort);resolveTerminal();});receiver=Object.freeze({child,record});
   const fail=(error:unknown)=>{if(!record.failurePresent){record.failurePresent=true;record.failure=error;}if(record.terminationRequested)return;record.terminationRequested=true;try{terminateOwnedChildTree(child);}catch(close){record.cleanup.push(close);}};record.abort=()=>fail(control.signal.reason);control.signal.addEventListener("abort",record.abort,{once:true});record.timer=setInterval(()=>{try{checkResourceLeaseControl(control);}catch(error){fail(error);}},50);record.timer.unref();const output:Buffer[]=[];let outputBytes=0,outputLines=0;const captureOutput=(destination:NodeJS.WriteStream,chunk:Buffer)=>{if(record.failurePresent)return;outputBytes+=chunk.length;for(const byte of chunk)if(byte===10)outputLines++;if(outputBytes>scope.maximumOutputBytes||outputLines>scope.maximumOutputLines||output.length>=localHubHostPolicyV1().maximumOutputChunks||record.output.size>=localHubHostPolicyV1().maximumPendingOperations){fail(Error("Local Hub output capacity exceeded"));return;}const retained=Buffer.from(chunk);output.push(retained);if(!captured.options.capture){const work=Promise.resolve().then(()=>{checkResourceLeaseControl(control);return new Promise<void>((done,reject)=>{destination.write(retained,error=>error?reject(error):done());});});record.output.add(work);void work.then(()=>record.output.delete(work),error=>{record.output.delete(work);fail(error);});}};child.stdout?.on("data",chunk=>captureOutput(process.stdout,chunk));child.stderr?.on("data",chunk=>captureOutput(process.stderr,chunk));
   const pipe=child.stdio[3]as Duplex,checkpoint=captured.options.inferenceCheckpointControl?child.stdio[4]as Duplex:undefined;if(!pipe||captured.options.inferenceCheckpointControl&&!checkpoint){fail(Error("Local bootstrap inherited endpoint required"));await terminal;clearInterval(record.timer);throw record.failure;}const run:LocalHubRun={child:Object.freeze({pid:child.pid,get exitCode(){return child.exitCode;},get signalCode(){return child.signalCode;}}),pipe,reader:new LocalFrameReader(pipe),channelKey,runId,port,runRoot,publicSessionIssuance:env.OS_HUB_CREDENTIAL_SIGN_IN==="true"||env.OS_HUB_CREDENTIAL_SIGN_IN==="1",output:()=>Buffer.concat(output).toString("utf8"),inferenceCheckpointPipe:checkpoint,inferenceCheckpointReader:checkpoint?new LocalFrameReader(checkpoint,GIS_INFERENCE_CHECKPOINT_CONTROL_FRAME_MAX_BYTES+4,"GIS inference checkpoint control"):undefined,inferenceCheckpointReleased:checkpoint?false:undefined};for(const key of["child","pipe","reader","channelKey","runId","port","runRoot","publicSessionIssuance","output","inferenceCheckpointPipe","inferenceCheckpointReader"])Object.defineProperty(run,key,{writable:false,configurable:false});localHubRunsV1.set(run,record);scope.runs.add(run);born=true;for(const reader of[run.reader,run.inferenceCheckpointReader])if(reader){const read=reader.read.bind(reader);Object.defineProperty(reader,"read",{value:(milliseconds?:number)=>withLocalHubRunTaskV1(run,()=>read(milliseconds)),writable:false,configurable:false});}
   try{if(!pipe||captured.options.inferenceCheckpointControl&&!checkpoint)throw Error("Local bootstrap inherited endpoint required");checkResourceLeaseControl(control);const initialize={schema:LOCAL_BOOTSTRAP_SCHEMA,kind:"initialize",runId,channelKey:channelKey.toString("hex"),profiles:captured.profiles};try{await writeLocalFrame(pipe,initialize);}finally{initialize.channelKey="";}const now=Date.now(),exchangeId=randomBytes(16).toString("hex");await writeLocalFrame(pipe,authenticatedFrame(channelKey,{schema:LOCAL_BOOTSTRAP_SCHEMA,kind:"hello",runId,sequence:1,exchangeId,issuedAt:now,expiresAt:now+LOCAL_BOOTSTRAP_DEADLINE_MS,launcherNonce:randomBytes(32).toString("hex")}));const accepted=await run.reader.read();verifyAuthenticatedFrame(channelKey,accepted);if(accepted.schema!==LOCAL_BOOTSTRAP_SCHEMA||accepted.kind!=="hello-accepted"||accepted.runId!==runId||accepted.exchangeId!==exchangeId||accepted.sequence!==1)throw Error("Local bootstrap mutual hello binding mismatch");checkResourceLeaseControl(control);if(record.failurePresent)throw record.failure;return run;}catch(error){const failures=[error];try{await finishLocalHub(run);}catch(close){if(!failures.includes(close))failures.push(close);}throwHubFailuresV1(failures);}
  }catch(error){if(born)throw error;const failures=[error];key?.fill(0);if(receiver){try{terminateOwnedChildTree(receiver.child);await receiver.record.terminal;await Promise.allSettled([...receiver.record.output]);}catch(close){failures.push(close);}}if(created){try{const current=await lstat(created.path,{bigint:true});if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==created.dev||current.ino!==created.ino)throw Error("Exact unstarted local Hub root required");await rm(created.path,{recursive:true});}catch(cleanup){failures.push(cleanup);}}throwHubFailuresV1(failures);}
 });}catch(error){if(!born)scope.state=advanceLocalHubHostStateV1(scope.state,"run-close");throw error;}});}catch(error){scope.state=advanceLocalHubHostStateV1(scope.state,"run-close");throw error;}
}

/** 🛂️ Checks actual live run membership without returning paths, controls or mutable process authority. */
export function requireLocalHubRunV1(run:LocalHubRun):void{const scope=localHubRunsV1.get(run);if(!scope||scope.closed||scope.finishing||!scope.host.live)throw Error("Actual live local Hub child required");if(scope.failurePresent)throw scope.failure;}

/** 🔗️ Requires the actual live run to belong to the exact live Host. */
export function requireLocalHubRunHostV1(host:LocalHubHostV1,run:LocalHubRun):void{const owner=requireLocalHubHostV1(host);requireLocalHubRunV1(run);if(localHubRunsV1.get(run)?.host!==owner)throw Error("Actual matching local Hub Host and run required");}

/** 🔗️ Retains a genuine run operation through the exact Host and actual carried control. */
export function withLocalHubRunTaskV1<T>(run:LocalHubRun,body:(control:ResourceLeaseControl,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{requireLocalHubRunV1(run);const scope=localHubRunsV1.get(run);if(!scope)throw Error("Actual local Hub child required");const frame=hostFramesV1.getStore(),current=frame&&localHubHostsV1.get(frame.host)===scope.host?frame.control:scope.control,control=narrowerHostControlV1(scope.host.facts.invocation,scope.control,current);return scope.host.ledger.run(()=>scope.ledger.run(()=>withIssuedResourceOperationV1(control,async()=>{checkResourceLeaseControl(control);const value=await body(control,Object.freeze({...scope.host.facts,control}));checkResourceLeaseControl(control);return value;})));}

/** ⏳️ Joins the private child's actual close rather than exposing its mutable process handle. */
export function waitForLocalHubExitV1(run:LocalHubRun):Promise<Readonly<{status:number|null;signal:NodeJS.Signals|null}>>{const scope=localHubRunsV1.get(run);if(!scope)throw Error("Actual local Hub child required");return scope.terminalFacts??=scope.terminal.then(()=>Object.freeze({status:scope.child.exitCode,signal:scope.child.signalCode}));}


/** 🛑️ Observes one authored graceful stop or deliberate crash without adopting a pid or clearing prior failure. */
export function stopLocalHubV1(run:LocalHubRun,intent:"graceful"|"crash"):Promise<Readonly<{status:number|null;signal:NodeJS.Signals|null}>>{if(intent!=="graceful"&&intent!=="crash")throw Error("Closed local Hub stop intent required");return withLocalHubRunTaskV1(run,async()=>{const scope=localHubRunsV1.get(run);if(!scope||scope.expectedTermination)throw Error("One actual local Hub stop intent required");checkResourceLeaseControl(scope.control);scope.expectedTermination=intent;scope.child.kill(intent==="crash"?"SIGKILL":"SIGTERM");await scope.terminal;if(scope.failurePresent)throw scope.failure;checkResourceLeaseControl(scope.control);return Object.freeze({status:run.child.exitCode,signal:run.child.signalCode});});}

/** ✅ Classifies a readiness response against the exact local run and component boundary. */
export function localHubReadinessAdmitted(body: Record<string, any>, status: number, runId: string, bootstrapSecuritySmoke = false, publicSessionIssuance = false): boolean {
  if (body.schema !== "semio.hub.readiness/v1" || body.runId !== runId || body.mode !== "development" || body.bindScope !== "loopback" || body.authentication?.kind !== "local-bootstrap-pipe-v1" || body.authentication?.publicSessionIssuance !== publicSessionIssuance)
    throw new Error("hub readiness binding mismatch");
  const componentsReady = body.directory?.ready === true && body.storage?.ready === true && body.adminAssets?.ready === true;
  const fullyReady = status === 200 && body.status === "ready" && body.authentication.bootstrapReady === true && componentsReady && body.artifactAuthority?.ready === true;
  const bootstrapReadyOnly = status === 503 && body.status === "not-ready" && body.authentication.bootstrapReady === true && componentsReady && body.artifactAuthority?.ready === false;
  return fullyReady || (bootstrapSecuritySmoke && bootstrapReadyOnly);
}

/** 🔭 Everything one poll can observe about a booting hub, flattened into the exact string whose
 * CHANGE means the hub advanced: whether `/readyz` answered at all, its HTTP status, the readiness
 * status it declared, its closed gates, and how many bytes the hub has written (captured runs only —
 * the hub rate-limits an in-flight `server.catalog.publication` record so a pre-bind catalog load is
 * visible here too). Anything new in this string restarts {@link LOCAL_READINESS_STALL_BOUND_MS}. */
function localHubReadinessObservation(run: LocalHubRun, answer: string): string {
  return `${answer} bytes=${run.output().length}`;
}

/** ⏱️ Polls the bounded readiness endpoint until the exact local run is admitted, bounded by how long
 * the hub goes without showing any sign of advancing rather than by how long the boot takes. */
export function waitForReadiness(run:LocalHubRun,bootstrapSecuritySmoke=false,stallBoundMs=LOCAL_READINESS_STALL_BOUND_MS):Promise<Record<string,any>>{return withLocalHubRunTaskV1(run,async()=>waitForLocalHubReadinessV1(run,bootstrapSecuritySmoke,stallBoundMs));}

async function readLocalHubReadinessV1(response:Response,control:ResourceLeaseControl):Promise<Record<string,any>>{
 const reader=response.body?.getReader();if(!reader)throw Error("Local Hub readiness response body required");const chunks:Uint8Array[]=[];let bytes=0,failed=false,failure:unknown;
 try{for(;;){checkResourceLeaseControl(control);const row=await reader.read();if(row.done)break;bytes+=row.value.byteLength;if(bytes>localHubHostPolicyV1().maximumReadinessBytes||chunks.length>=localHubHostPolicyV1().maximumReadinessChunks)throw Error("Local Hub readiness response bound exceeded");chunks.push(row.value);}checkResourceLeaseControl(control);const body=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(Buffer.concat(chunks)));if(!body||typeof body!=="object"||Array.isArray(body))throw Error("Local Hub readiness object required");return body;}catch(error){failed=true;failure=error;throw error;}finally{try{await reader.cancel();}catch(error){if(!failed)throw error;if(!Object.is(error,failure))throw new AggregateError([failure,error],"Readiness read and cancellation failed");}finally{reader.releaseLock();}}
}

async function waitForLocalHubReadinessV1(run:LocalHubRun,bootstrapSecuritySmoke:boolean,stallBoundMs:number):Promise<Record<string,any>>{
 if(!Number.isSafeInteger(stallBoundMs)||stallBoundMs<=0||stallBoundMs>TRUSTED_CATALOG_READINESS_STALL_BOUND_MS)throw Error("Authored local Hub readiness stall bound required");const scope=localHubRunsV1.get(run);if(!scope)throw Error("Actual local Hub child required");
  let closedGates = "no /readyz answer was ever received";
  let progress:LocalHubReadinessProgressV1|null=null;
  for (;;) {
    checkResourceLeaseControl(scope.control);if(scope.failurePresent)throw scope.failure;if (run.child.exitCode !== null) throw new Error("hub exited before readiness");
    let answer = "no-answer";
    try {
      const response = await fetch(`http://127.0.0.1:${run.port}/readyz`, { signal: AbortSignal.any([scope.control.signal,AbortSignal.timeout(1000)]) });
      const body = await readLocalHubReadinessV1(response,scope.control);
      if (localHubReadinessAdmitted(body, response.status, run.runId, bootstrapSecuritySmoke, run.publicSessionIssuance)) return body;
      const blocked = Array.isArray(body.blockedBy) ? (body.blockedBy as { gate: string; reason: string }[]) : [];
      closedGates = blocked.length ? blocked.map((closed) => `${closed.gate}=${closed.reason}`).join(" ") : `status=${body.status} with no closed gate declared`;
      answer = `http=${response.status} ${closedGates}`;
    } catch (error) {
      if (error instanceof Error && error.message === "hub readiness binding mismatch") throw error;
    }
    progress=advanceLocalHubReadinessProgressV1(progress,localHubReadinessObservation(run,answer),Date.now(),stallBoundMs);
    await new Promise<void>((resolveDelay) => setTimeout(resolveDelay, 50));
  }
}

/** ⏳ Waits for one already-owned child without taking over its termination policy. */
export async function waitForChildExit(child: ChildProcess, deadlineMs = LOCAL_BOOTSTRAP_DEADLINE_MS + 2_000): Promise<void> {
  if (child.exitCode !== null) return;
  await Promise.race([new Promise<void>((resolveExit) => child.once("exit", () => resolveExit())), new Promise<void>((_, reject) => setTimeout(() => reject(new Error("hub child exit deadline exceeded")), deadlineMs))]);
}

/** 🧹 Stops and joins the exact privately owned child before retiring its created run root. */
export function finishLocalHub(run:LocalHubRun):Promise<void>{const scope=localHubRunsV1.get(run);if(!scope)throw Error("Actual local Hub child required");if(scope.finish)return scope.finish;if(scope.ledger.inside())throw Error("Local Hub run cannot close its own accepted operation");scope.finishing=true;scope.ledger.stop();const work=(async()=>{const failures:unknown[]=[];if(!scope.host.bodySettled)try{checkResourceLeaseControl(scope.control);}catch(error){failures.push(error);}try{run.pipe?.end();run.inferenceCheckpointPipe?.end();}catch(error){failures.push(error);}run.channelKey.fill(0);if(!scope.closed){let timer:ReturnType<typeof setTimeout>|undefined;try{await Promise.race([scope.terminal,new Promise<void>(done=>{timer=setTimeout(done,2000);})]);}finally{clearTimeout(timer);}if(!scope.closed)terminateOwnedChildTree(scope.child);}await scope.terminal;try{await scope.ledger.drain();}catch(error){failures.push(error);}scope.ledger.close();await Promise.allSettled([...scope.output]);if(scope.failurePresent&&!failures.includes(scope.failure))failures.push(scope.failure);failures.push(...scope.cleanup);try{const identity=await lstat(scope.runRoot,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink()||identity.dev!==scope.identity.dev||identity.ino!==scope.identity.ino)throw Error("Exact created Hub run inode required");await rm(scope.runRoot,{recursive:true});}catch(error){failures.push(error);}scope.host.runs.delete(run);scope.host.state=advanceLocalHubHostStateV1(scope.host.state,"run-close");if(failures.length)throwHubFailuresV1(failures);})();scope.finish=work;void work.catch(()=>{});return work;}
