import {createHash} from "node:crypto";
import {existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
import {FLEET_WORKER_HOME_PLACEHOLDER_V1, FLEET_WORKER_USER_PLACEHOLDER_V1, workerPartsV1, type FleetTopologyV1} from "../../🗺️topology/🟦️.ts";
import {workerStatusImplementationV1, workerStatusServiceV1} from "../🟨️status.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const sources = (): string[] => readdirSync(here).filter(name => name.endsWith(".swift")).sort().map(name => join(here, name));
const APP = "SemioWorkerStatus.app", EXECUTABLE = "SemioWorkerStatus", BUNDLE = "tech.semio.fleet.worker-status.client";

/** 🔌️ What the lifecycle needs from the machine, replaceable by tests: the account, the service folder, a runner for `launchctl`, `xcrun`, `codesign`, `ditto` and the client, the identity probe and the drain request of the local interface, and a clock. */
export type WorkerStatusPortsV1 = Readonly<{
  uid: number;
  user: string;
  home: string;
  directory: string;
  run: (command: string, args: readonly string[], environment?: Readonly<Record<string, string>>) => Readonly<{status: number; stdout: string; stderr: string}>;
  identity: () => Promise<WorkerStatusIdentityV1 | undefined>;
  drain: () => Promise<boolean>;
  sign?: (bundle: string) => Promise<Readonly<{state: string; reason?: string}>>;
  sleep: (milliseconds: number) => Promise<void>;
}>;

/** 🪪️ The identity the running service reports (`🧬️service.json#/$defs/identity`). */
export type WorkerStatusIdentityV1 = Readonly<{pid: number; implementation: string; client: Readonly<{state: string; pid: number | null; restarts: number}>; draining: boolean}>;

/** 🧾️ The result of one lifecycle command: what happened, the label, the job state, the running identity and the bilingual notice. */
export type WorkerStatusResultV1 = Readonly<{action: "installed" | "unchanged" | "started" | "running" | "drained" | "stopped" | "rolled-back" | "restored" | "refused" | "failed"; label: string; loaded: boolean; jobPid: number | null; identity: WorkerStatusIdentityV1 | null; client: string | null; previous: boolean; notice: Readonly<{en: string; de: string}>}>;

const LABEL = workerStatusServiceV1.macos;
const xml = (text: string): string => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const paths = (ports: WorkerStatusPortsV1) => ({
  target: join(ports.home, "Library", "LaunchAgents", `${LABEL}.plist`),
  installed: join(ports.directory, APP),
  previous: join(ports.directory, "previous"),
  build: join(ports.directory, "build"),
});

/** 📄️ The agent definition of the account: the `status-definition` part of the topology with the home and account filled in and the environment the service and its client need (`SEMIO_WORKSPACE_ROOT`, `SEMIO_LANGUAGE`; there is no default language). */
export function renderWorkerStatusAgentV1(topology: FleetTopologyV1, groupId: string, input: Readonly<{home: string; user: string; worktree: string; language: "en" | "de"}>): string {
  const marker = "<key>EnvironmentVariables</key><dict>";
  const text = workerPartsV1(topology, groupId, "macos")["status-definition"]!.replaceAll(FLEET_WORKER_HOME_PLACEHOLDER_V1, xml(input.home.replace(/\/+$/u, ""))).replaceAll(FLEET_WORKER_USER_PLACEHOLDER_V1, xml(input.user));
  return text.replace(marker, `${marker}<key>SEMIO_WORKSPACE_ROOT</key><string>${xml(input.worktree)}</string><key>SEMIO_LANGUAGE</key><string>${input.language}</string>`);
}

/** 🔐️ The digest of every Swift source of the client and its bundle: the build folder of a client is `build/<digest>`, so the same sources are compiled once. */
export function workerStatusClientDigestV1(): string {
  const hash = createHash("sha256");
  for (const file of sources()) hash.update(file.slice(here.length)).update(readFileSync(file));
  return hash.update(infoPlist()).digest("hex").slice(0, 16);
}

const infoPlist = (): string => ['<?xml version="1.0" encoding="UTF-8"?>', '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">', '<plist version="1.0">', "<dict>",
  `<key>CFBundleIdentifier</key><string>${BUNDLE}</string>`, `<key>CFBundleExecutable</key><string>${EXECUTABLE}</string>`, "<key>CFBundleName</key><string>Semio Worker Status</string>",
  "<key>CFBundlePackageType</key><string>APPL</string>", "<key>CFBundleShortVersionString</key><string>1</string>", "<key>LSUIElement</key><true/>", "<key>LSMinimumSystemVersion</key><string>13.0</string>",
  "<key>NSHighResolutionCapable</key><true/>", "</dict>", "</plist>", ""].join("\n");

const digestOf = (app: string): string | undefined => {try {return readFileSync(join(app, "Contents", "Resources", "digest"), "utf8").trim();} catch {return undefined;}};
const executableOf = (app: string): string => join(app, "Contents", "MacOS", EXECUTABLE);

/** 🔨️ Compiles the menu bar client into `build/<digest>/SemioWorkerStatus.app` (AppKit only, signed with the stable identity of the machine through the `sign` port, ad hoc without it) unless that build exists, and proves it with the shared fixture `🧪️status.json`; returns the bundle or the reason it failed. */
export async function buildWorkerStatusClientV1(ports: WorkerStatusPortsV1, language: "en" | "de"): Promise<Readonly<{app: string; digest: string} | {error: string}>> {
  const digest = workerStatusClientDigestV1(), folder = join(paths(ports).build, digest), app = join(folder, APP);
  if (digestOf(app) !== digest) {
    const staging = join(folder, `staging-${process.pid}`), bundle = join(staging, APP);
    rmSync(staging, {recursive: true, force: true});
    mkdirSync(join(bundle, "Contents", "MacOS"), {recursive: true});
    mkdirSync(join(bundle, "Contents", "Resources"), {recursive: true});
    writeFileSync(join(bundle, "Contents", "Info.plist"), infoPlist());
    const compiled = ports.run("xcrun", ["swiftc", "-swift-version", "5", "-O", "-o", executableOf(bundle), ...sources(), "-framework", "AppKit"]);
    if (compiled.status !== 0) {rmSync(staging, {recursive: true, force: true}); return {error: `swiftc ${compiled.status}: ${compiled.stderr.trim().slice(0, 400)}`};}
    writeFileSync(join(bundle, "Contents", "Resources", "digest"), `${digest}\n`);
    const stable = ports.sign === undefined ? undefined : await ports.sign(bundle);
    if (stable?.state === "failed") {rmSync(staging, {recursive: true, force: true}); return {error: `signing: ${stable.reason ?? "refused"}`};}
    const signed = stable === undefined || stable.state === "unsupported" ? ports.run("codesign", ["--force", "--sign", "-", bundle]) : {status: 0, stdout: "", stderr: ""};
    if (signed.status !== 0) {rmSync(staging, {recursive: true, force: true}); return {error: `codesign ${signed.status}: ${signed.stderr.trim().slice(0, 400)}`};}
    rmSync(app, {recursive: true, force: true});
    renameSync(bundle, app);
    rmSync(staging, {recursive: true, force: true});
  }
  const proof = ports.run(executableOf(app), ["--self-test", join(here, "..", "🧪️status.json")], {SEMIO_LANGUAGE: language});
  return proof.status === 0 ? {app, digest} : {error: `self-test ${proof.status}: ${proof.stderr.trim().slice(0, 400)}`};
}

const loadedPid = (ports: WorkerStatusPortsV1): Readonly<{loaded: boolean; pid: number | null}> => {
  const out = ports.run("launchctl", ["print", `gui/${ports.uid}/${LABEL}`]);
  if (out.status !== 0) return {loaded: false, pid: null};
  const pid = /^\s*pid = (\d+)$/mu.exec(out.stdout);
  return {loaded: true, pid: pid === null ? null : Number(pid[1])};
};

const notice = (en: string, de: string) => ({en, de});

const result = (ports: WorkerStatusPortsV1, action: WorkerStatusResultV1["action"], identity: WorkerStatusIdentityV1 | undefined, text: Readonly<{en: string; de: string}>): WorkerStatusResultV1 => {
  const job = loadedPid(ports), at = paths(ports);
  return {action, label: LABEL, loaded: job.loaded, jobPid: job.pid, identity: identity ?? null, client: digestOf(at.installed) ?? null, previous: existsSync(join(at.previous, APP)) || existsSync(join(at.previous, "agent.plist")), notice: text};
};

/** ⏳️ Waits until the service answers with this implementation (up to 15 s) or, with `gone`, until it stops answering. */
async function settle(ports: WorkerStatusPortsV1, gone = false): Promise<WorkerStatusIdentityV1 | undefined> {
  const implementation = workerStatusImplementationV1();
  for (let attempt = 0; attempt < 60; attempt++) {
    const identity = await ports.identity();
    if (gone ? identity === undefined : identity !== undefined && identity.implementation === implementation && !identity.draining) return identity;
    await ports.sleep(250);
  }
  return gone ? undefined : await ports.identity();
}

const bootout = async (ports: WorkerStatusPortsV1): Promise<void> => {
  if (await ports.drain()) await settle(ports, true);
  if (loadedPid(ports).loaded) ports.run("launchctl", ["bootout", `gui/${ports.uid}/${LABEL}`]);
};

const boot = async (ports: WorkerStatusPortsV1): Promise<WorkerStatusIdentityV1 | undefined> => {
  const domain = `gui/${ports.uid}`;
  if (!loadedPid(ports).loaded) ports.run("launchctl", ["bootstrap", domain, paths(ports).target]);
  ports.run("launchctl", ["kickstart", `${domain}/${LABEL}`]);
  const identity = await settle(ports);
  return identity !== undefined && identity.implementation === workerStatusImplementationV1() && !identity.draining ? identity : undefined;
};

const place = (ports: WorkerStatusPortsV1, app: string, plist: string): void => {
  const at = paths(ports), next = `${at.installed}.next`;
  rmSync(next, {recursive: true, force: true});
  const copied = ports.run("ditto", [app, next]);
  if (copied.status !== 0) throw Error(`ditto ${copied.status}: ${copied.stderr.trim()}`);
  rmSync(at.installed, {recursive: true, force: true});
  renameSync(next, at.installed);
  mkdirSync(dirname(at.target), {recursive: true});
  writeFileSync(`${at.target}.next`, plist, {mode: 0o644});
  renameSync(`${at.target}.next`, at.target);
};

/** 📥️ Installs or refreshes the service of this account: builds and proves the client, keeps the installed client and agent as `previous/`, drains the running instance, swaps both in, boots the agent and waits until it answers with this implementation; when it does not, the previous pair is put back and started (`restored`), and without one the agent is removed (`failed`). An unchanged pair whose service answers is left alone. */
export async function installWorkerStatusV1(ports: WorkerStatusPortsV1, plist: string, language: "en" | "de"): Promise<WorkerStatusResultV1> {
  const built = await buildWorkerStatusClientV1(ports, language);
  if ("error" in built) return result(ports, "failed", await ports.identity(), notice(`The menu bar client could not be built: ${built.error}`, `Der Menüleisten-Client konnte nicht gebaut werden: ${built.error}`));
  const at = paths(ports), current = (() => {try {return readFileSync(at.target, "utf8");} catch {return undefined;}})(), running = await ports.identity();
  if (current === plist && digestOf(at.installed) === built.digest && running !== undefined && running.implementation === workerStatusImplementationV1() && !running.draining) return result(ports, "unchanged", running, notice("The worker status service is current and running", "Der Worker-Status-Dienst ist aktuell und läuft"));
  rmSync(at.previous, {recursive: true, force: true});
  mkdirSync(at.previous, {recursive: true});
  if (existsSync(at.installed)) ports.run("ditto", [at.installed, join(at.previous, APP)]);
  if (current !== undefined) writeFileSync(join(at.previous, "agent.plist"), current);
  await bootout(ports);
  place(ports, built.app, plist);
  const identity = await boot(ports);
  if (identity !== undefined) return result(ports, "installed", identity, notice(`The worker status service runs as pid ${identity.pid} with client ${built.digest}`, `Der Worker-Status-Dienst läuft als PID ${identity.pid} mit Client ${built.digest}`));
  return restore(ports, "the new service did not answer", "der neue Dienst antwortete nicht");
}

async function restore(ports: WorkerStatusPortsV1, en: string, de: string): Promise<WorkerStatusResultV1> {
  const at = paths(ports), app = join(at.previous, APP), agent = join(at.previous, "agent.plist");
  await bootout(ports);
  if (!existsSync(agent)) {
    rmSync(at.target, {force: true});
    return result(ports, "failed", undefined, notice(`The worker status service failed (${en}); there was no previous one, so its agent was removed`, `Der Worker-Status-Dienst ist fehlgeschlagen (${de}); es gab keinen vorherigen, daher wurde sein Agent entfernt`));
  }
  place(ports, existsSync(app) ? app : at.installed, readFileSync(agent, "utf8"));
  ports.run("launchctl", ["bootstrap", `gui/${ports.uid}`, at.target]);
  ports.run("launchctl", ["kickstart", `gui/${ports.uid}/${LABEL}`]);
  return result(ports, "restored", await ports.identity(), notice(`The worker status service failed (${en}); the previous one was put back`, `Der Worker-Status-Dienst ist fehlgeschlagen (${de}); der vorherige wurde wiederhergestellt`));
}

/** ▶️ Loads the installed agent when needed and starts it; `running` when it answers with this implementation. */
export async function startWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  if (!existsSync(paths(ports).target)) return result(ports, "refused", undefined, notice("The worker status service is not installed: run install first", "Der Worker-Status-Dienst ist nicht installiert: zuerst install ausführen"));
  const identity = await boot(ports);
  return identity === undefined ? result(ports, "failed", await ports.identity(), notice("The worker status service did not answer after its start", "Der Worker-Status-Dienst antwortete nach dem Start nicht"))
    : result(ports, "started", identity, notice(`The worker status service runs as pid ${identity.pid}`, `Der Worker-Status-Dienst läuft als PID ${identity.pid}`));
}

/** 🩺️ The job state of launchd and the identity the service answers with. */
export async function workerStatusStateV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const identity = await ports.identity();
  return identity === undefined ? result(ports, "stopped", undefined, notice("The worker status service does not answer", "Der Worker-Status-Dienst antwortet nicht"))
    : result(ports, "running", identity, notice(`The worker status service runs as pid ${identity.pid}, client ${identity.client.state}`, `Der Worker-Status-Dienst läuft als PID ${identity.pid}, Client ${identity.client.state}`));
}

/** 🚰️ Lets the running service finish its requests and stop with 0: the agent stays loaded (it restarts only after a failure) and starts again at the next login or with start. */
export async function drainWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const asked = await ports.drain(), gone = asked ? await settle(ports, true) === undefined : true;
  return result(ports, gone ? "drained" : "failed", await ports.identity(), gone ? notice("The worker status service drained and stopped", "Der Worker-Status-Dienst wurde geleert und beendet") : notice("The worker status service still answers after its drain", "Der Worker-Status-Dienst antwortet nach dem Leeren noch"));
}

/** ⏹️ Drains the service and removes its job from launchd until the next login or start; the installed definition stays. */
export async function stopWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  await bootout(ports);
  return result(ports, "stopped", await ports.identity(), notice("The worker status service is stopped until the next login or start", "Der Worker-Status-Dienst ist bis zur nächsten Anmeldung oder zum nächsten Start beendet"));
}

/** ⏪️ Swaps the installed client and agent with the previous ones and starts them, so a second rollback returns to the newer pair; refused without a previous pair. */
export async function rollbackWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const at = paths(ports), app = join(at.previous, APP), agent = join(at.previous, "agent.plist");
  if (!existsSync(agent)) return result(ports, "refused", await ports.identity(), notice("There is no previous worker status service to roll back to", "Es gibt keinen vorherigen Worker-Status-Dienst zum Zurücksetzen"));
  const swap = join(ports.directory, `swap-${process.pid}`);
  rmSync(swap, {recursive: true, force: true});
  mkdirSync(swap, {recursive: true});
  if (existsSync(at.installed)) ports.run("ditto", [at.installed, join(swap, APP)]);
  if (existsSync(at.target)) writeFileSync(join(swap, "agent.plist"), readFileSync(at.target));
  await bootout(ports);
  place(ports, existsSync(app) ? app : at.installed, readFileSync(agent, "utf8"));
  rmSync(at.previous, {recursive: true, force: true});
  renameSync(swap, at.previous);
  ports.run("launchctl", ["bootstrap", `gui/${ports.uid}`, at.target]);
  ports.run("launchctl", ["kickstart", `gui/${ports.uid}/${LABEL}`]);
  const identity = await settle(ports);
  return result(ports, identity === undefined ? "failed" : "rolled-back", identity, identity === undefined ? notice("The previous worker status service did not answer", "Der vorherige Worker-Status-Dienst antwortete nicht")
    : notice(`Rolled back: the previous worker status service runs as pid ${identity.pid}`, `Zurückgesetzt: der vorherige Worker-Status-Dienst läuft als PID ${identity.pid}`));
}
