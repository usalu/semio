import {createHash, randomUUID} from "node:crypto";
import {accessSync, constants, closeSync, existsSync, fstatSync, mkdirSync, openSync, readdirSync, readFileSync, readSync, renameSync, rmSync, statSync, writeFileSync} from "node:fs";
import {dirname, isAbsolute, join} from "node:path";
import {fileURLToPath} from "node:url";
import {FLEET_WORKER_HOME_PLACEHOLDER_V1, FLEET_WORKER_USER_PLACEHOLDER_V1, workerPartsV1, type FleetTopologyV1} from "../../🗺️topology/🟦️.ts";
import {bootWorkerStatusV1, settleWorkerStatusV1, workerStatusAdmissionV1, workerStatusImplementationV1, workerStatusLifecycleV1, workerStatusServiceV1} from "../🟨️status.mjs";
import {isHostExecutableV1} from "../../../📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🟨️.mjs";
import {awaitWorkerStatusLifeV1, clearWorkerStatusEpisodeV1, workerStatusEpisodeV1, type WorkerStatusBlockedV1, type WorkerStatusEpisodeV1, type WorkerStatusLifeLookV1, type WorkerStatusLifeV1} from "../💓️life/🟦️.ts";
import type {HostRecordV1} from "../../../📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🚦️readiness/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const sources = (): string[] => readdirSync(here).filter(name => name.endsWith(".swift")).sort().map(name => join(here, name));
const APP = "SemioWorkerStatus.app", EXECUTABLE = "SemioWorkerStatus", BUNDLE = "tech.semio.fleet.worker-status.client";

/** 🔌️ What the lifecycle needs from the machine, replaceable by tests: the account, the service folder, a runner for `launchctl`, `xcrun`, `codesign`, `ditto` and the client, the identity probe and the drain request of the local interface, what is at the host path, a sink for progress lines, and a clock. */
export type WorkerStatusPortsV1 = Readonly<{
  uid: number;
  user: string;
  home: string;
  directory: string;
  run: (command: string, args: readonly string[], environment?: Readonly<Record<string, string>>) => Readonly<{status: number; stdout: string; stderr: string}>;
  identity: (signal?: AbortSignal) => Promise<WorkerStatusIdentityV1 | undefined>;
  probe?: () => Promise<string>;
  drain: () => Promise<boolean>;
  hostFile?: (path: string) => WorkerStatusHostFileV1;
  hostState?: (signal?: AbortSignal) => Promise<WorkerStatusHostStateV1>;
  progress?: (text: Readonly<{en: string; de: string}>) => void;
  sign?: (bundle: string) => Promise<Readonly<{state: string; reason?: string}>>;
  sleep: (milliseconds: number, signal?: AbortSignal) => Promise<void>;
  kill?: (pid: number) => boolean;
}>;

/** 🪪️ The identity the running service reports (`🧬️service.json#/$defs/identity`). */
export type WorkerStatusIdentityV1 = Readonly<{pid: number; startedAtMs: number; implementation: string; client: Readonly<{state: string; pid: number | null; restarts: number}>; draining: boolean}>;


/** 🧾️ The result of one lifecycle command: what happened, the label, the job state, the running identity and the bilingual notice. */
export type WorkerStatusResultV1 = Readonly<{action: WorkerStatusActionV1; label: string; loaded: boolean; jobPid: number | null; identity: WorkerStatusIdentityV1 | null; client: string | null; previous: boolean; notice: Readonly<{en: string; de: string}>; episode?: WorkerStatusEpisodeV1}>;

/** 🏷️ The outcome names of `🧬️service.json#/$defs/action`. */
export type WorkerStatusActionV1 = "installed" | "unchanged" | "started" | "running" | "drained" | "stopped" | "rolled-back" | "restored" | "refused" | "failed" | WorkerStatusBlockedV1;



/** 🏠️ What is at the host path (`🧬️service.json#/$defs/hostFile`). */
export type WorkerStatusHostFileV1 = "executable" | "missing" | "not-executable";

/** 🧷️ What the install reads of the record of the host readiness (`🧬️service.json#/$defs/hostState`, the `Record` of `🏠️host/🚦️readiness`). */
export type WorkerStatusHostStateV1 = Readonly<Pick<HostRecordV1, "state" | "en" | "de"> & Partial<Pick<HostRecordV1, "app" | "pending">>>;

/** 🛂️ The verdict of the host preflight (`🧬️service.json#/$defs/hostPreflight`). */
export type WorkerStatusHostPreflightV1 = "ready" | "host-missing" | "host-not-executable" | "host-not-first";



/** 🗂️ The binary and folder a consent-pending notice names (`🧬️service.json#/$defs/consentSubject`). */
export type WorkerStatusConsentSubjectV1 = Readonly<{binary: string; folder: string; directory: string}>;

const LABEL = workerStatusServiceV1.macos, LIFE_LABEL = `${LABEL}.life`;
const xml = (text: string): string => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const paths = (ports: WorkerStatusPortsV1) => ({
  target: join(ports.home, "Library", "LaunchAgents", `${LABEL}.plist`),
  installed: join(ports.directory, APP),
  previous: join(ports.directory, "previous"),
  build: join(ports.directory, "build"),
  life: join(ports.directory, "life"),
});

/** 📄️ The agent definition of the account: the `status-definition` part of the topology with the home and account filled in and the environment the service and its client need (`SEMIO_WORKSPACE_ROOT`, `SEMIO_LANGUAGE`; there is no default language; the admission bypass of `🧬️service.json#/$defs/admission`, so that `repo` does not queue the service behind the stage that installs it). */
export function renderWorkerStatusAgentV1(topology: FleetTopologyV1, groupId: string, input: Readonly<{home: string; user: string; worktree: string; language: "en" | "de"}>): string {
  const marker = "<key>EnvironmentVariables</key><dict>";
  const text = workerPartsV1(topology, groupId, "macos")["status-definition"]!.replaceAll(FLEET_WORKER_HOME_PLACEHOLDER_V1, xml(input.home.replace(/\/+$/u, ""))).replaceAll(FLEET_WORKER_USER_PLACEHOLDER_V1, xml(input.user));
  const admission = Object.entries(workerStatusAdmissionV1.environment).map(([name, value]) => `<key>${xml(name)}</key><string>${xml(value)}</string>`).join("");
  return text.replace(marker, `${marker}<key>SEMIO_WORKSPACE_ROOT</key><string>${xml(input.worktree)}</string><key>SEMIO_LANGUAGE</key><string>${input.language}</string>${admission}`);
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
export async function buildWorkerStatusClientV1(ports: WorkerStatusPortsV1, language: "en" | "de", signal?: AbortSignal): Promise<Readonly<{app: string; digest: string} | {error: string}>> {
  signal?.throwIfAborted();
  const digest = workerStatusClientDigestV1(), folder = join(paths(ports).build, digest), app = join(folder, APP);
  if (digestOf(app) !== digest) {
    const staging = join(folder, `staging-${process.pid}`), bundle = join(staging, APP);
    rmSync(staging, {recursive: true, force: true});
    try {
      mkdirSync(join(bundle, "Contents", "MacOS"), {recursive: true});
      mkdirSync(join(bundle, "Contents", "Resources"), {recursive: true});
      writeFileSync(join(bundle, "Contents", "Info.plist"), infoPlist());
      const compiled = ports.run("xcrun", ["swiftc", "-swift-version", "5", "-O", "-o", executableOf(bundle), ...sources(), "-framework", "AppKit"]);
      if (compiled.status !== 0) return {error: `swiftc ${compiled.status}: ${compiled.stderr.trim().slice(0, 400)}`};
      writeFileSync(join(bundle, "Contents", "Resources", "digest"), `${digest}\n`);
      const stable = ports.sign === undefined ? undefined : await ports.sign(bundle);
      signal?.throwIfAborted();
      if (stable?.state === "failed") return {error: `signing: ${stable.reason ?? "refused"}`};
      const signed = stable === undefined || stable.state === "unsupported" ? ports.run("codesign", ["--force", "--sign", "-", bundle]) : {status: 0, stdout: "", stderr: ""};
      if (signed.status !== 0) return {error: `codesign ${signed.status}: ${signed.stderr.trim().slice(0, 400)}`};
      rmSync(app, {recursive: true, force: true});
      renameSync(bundle, app);
    } finally {rmSync(staging, {recursive: true, force: true});}
  }
  const proof = ports.run(executableOf(app), ["--self-test", join(here, "..", "🧪️status.json")], {SEMIO_LANGUAGE: language});
  return proof.status === 0 ? {app, digest} : {error: `self-test ${proof.status}: ${proof.stderr.trim().slice(0, 400)}`};
}

const loadedPid = (ports: WorkerStatusPortsV1, label: string = LABEL): Readonly<{loaded: boolean; pid: number | null}> => {
  const out = ports.run("launchctl", ["print", `gui/${ports.uid}/${label}`]);
  if (out.status !== 0) return {loaded: false, pid: null};
  const pid = /^\s*pid = (\d+)$/mu.exec(out.stdout);
  return {loaded: true, pid: pid === null ? null : Number(pid[1])};
};

const notice = (en: string, de: string) => ({en, de});

const result = (ports: WorkerStatusPortsV1, action: WorkerStatusResultV1["action"], identity: WorkerStatusIdentityV1 | undefined, text: Readonly<{en: string; de: string}>): WorkerStatusResultV1 => {
  const job = loadedPid(ports), at = paths(ports);
  return {action, label: LABEL, loaded: job.loaded, jobPid: job.pid, identity: identity ?? null, client: digestOf(at.installed) ?? null, previous: existsSync(join(at.previous, APP)) || existsSync(join(at.previous, "agent.plist")), notice: text};
};

const bootout = async (ports: WorkerStatusPortsV1): Promise<void> => {
  if (await ports.drain()) await settleWorkerStatusV1(ports, {gone: true});
  if (loadedPid(ports).loaded) ports.run("launchctl", ["bootout", `gui/${ports.uid}/${LABEL}`]);
};

const AGENT_LOG = (ports: WorkerStatusPortsV1): string => join(ports.home, "Library", "Logs", "semio-fleet-worker-status.log");
const logSize = (ports: WorkerStatusPortsV1): number => {try {return statSync(AGENT_LOG(ports)).size;} catch {return 0;}};

const logSince = (ports: WorkerStatusPortsV1, from: number): readonly string[] => {
  let handle: number | undefined;
  try {
    handle = openSync(AGENT_LOG(ports), "r");
    const size = fstatSync(handle).size, start = size < from ? 0 : Math.max(from, size - 4096), buffer = Buffer.alloc(size - start);
    readSync(handle, buffer, 0, buffer.length, start);
    return buffer.toString("utf8").split("\n").map(line => line.trim()).filter(line => line !== "").slice(-5).map(line => line.slice(0, 240));
  } catch {return [];} finally {if (handle !== undefined) try {closeSync(handle);} catch {}}
};

/** 🩻️ The concrete trouble of a service (or of its life probe `label`) that stays silent, never empty: what `launchctl` refused, the launchd job state (state, pid, runs, last exit code, last terminating signal), what the socket probe met and the last lines the agent wrote to its log after `logFrom`. */
export async function workerStatusTroubleV1(ports: WorkerStatusPortsV1, launch: string, logFrom: number, label: string = LABEL): Promise<string> {
  const printed = ports.run("launchctl", ["print", `gui/${ports.uid}/${label}`]), fields = ["state", "pid", "runs", "last exit code", "last terminating signal", "job state"];
  const job = printed.status !== 0 ? `launchd: not loaded (${printed.status}: ${printed.stderr.trim().slice(0, 120)})` : `launchd ${fields.flatMap(field => {const hit = new RegExp(`^\\s*${field} = (.+)$`, "mu").exec(printed.stdout); return hit === null ? [] : [`${field}=${hit[1]!.trim()}`];}).join(" ")}`;
  const probed = ports.probe === undefined || label !== LABEL ? "" : await ports.probe().catch((error: unknown) => `probe failed: ${String(error)}`);
  const lines = logSince(ports, logFrom);
  return [launch, job, probed === "" ? "" : `socket ${probed}`, lines.length === 0 ? "agent log: nothing written since the start" : `agent log: ${lines.join(" | ")}`].filter(part => part !== "").join("; ");
}

const boot = async (ports: WorkerStatusPortsV1, signal?: AbortSignal): Promise<Readonly<{identity: WorkerStatusIdentityV1 | undefined; trouble: string}>> => {
  const domain = `gui/${ports.uid}`, logFrom = logSize(ports);
  const booted = await bootWorkerStatusV1({identity: () => ports.identity(signal), sleep: (milliseconds: number) => ports.sleep(milliseconds, signal)}, () => {
    const trouble: string[] = [], failed = (command: string, out: Readonly<{status: number; stderr: string}>) => {if (out.status !== 0) trouble.push(`launchctl ${command} ${out.status}: ${out.stderr.trim().slice(0, 200)}`);};
    if (!loadedPid(ports).loaded) failed("bootstrap", ports.run("launchctl", ["bootstrap", domain, paths(ports).target]));
    failed("kickstart", ports.run("launchctl", ["kickstart", `${domain}/${LABEL}`]));
    return trouble.join("; ");
  });
  return booted.identity === undefined ? {identity: undefined, trouble: await workerStatusTroubleV1(ports, booted.trouble, logFrom)} : booted;
};

const silent = (trouble: string): Readonly<{en: string; de: string}> => notice(`the new service did not answer: ${trouble}`, `der neue Dienst antwortete nicht: ${trouble}`);

/** 🔗️ The link to the repo program that the service definitions of the topology name (`🗺️topology` `REPO`); the program choice replaces exactly this argument. */
export const WORKER_STATUS_LINK_V1 = "/usr/local/bin/repo";

/** 🔍️ The programs the agent may run, most wanted first: the link `WORKER_STATUS_LINK_V1` that the service definitions name, the launcher of the account and the command of the account. The native dispatcher refuses to run through a link outside its installation (`Managed repository installation required`), so a link that points at it cannot start any service. */
export const workerStatusProgramsV1 = (home: string): readonly string[] => [WORKER_STATUS_LINK_V1, join(home, ".local", "share", "semio", "launcher", "bin", "repo"), join(home, ".local", "bin", "repo")];

/** 🧪️ The first of `candidates` that answers `--version` with 0, or the refusal of every one of them. */
export function pickWorkerStatusProgramV1(run: WorkerStatusPortsV1["run"], candidates: readonly string[]): Readonly<{program: string} | {error: string}> {
  const refusals: string[] = [];
  for (const candidate of candidates) {
    const out = run(candidate, ["--version"]);
    if (out.status === 0) return {program: candidate};
    refusals.push(`${candidate}: ${out.status} ${(out.stderr.trim() || out.stdout.trim()).split("\n")[0]!.slice(0, 160)}`);
  }
  return {error: refusals.join("; ")};
}

/** 🧵️ The agent definition with `program` in place of the first argument of its `ProgramArguments` that is `link`: a host program in front of it (the consent host of `🏡️resident/🔐️consent/🏠️host`) and every other argument stay; without that argument the definition is unchanged.
 * @see ../🧪️program.json `replace` */
export const withWorkerStatusProgramV1 = (plist: string, program: string, link: string = WORKER_STATUS_LINK_V1): string => plist.replace(/(<key>ProgramArguments<\/key><array>)(.*?)(<\/array>)/su, (_, head: string, items: string, tail: string) => `${head}${items.replace(`<string>${xml(link)}</string>`, () => `<string>${xml(program)}</string>`)}${tail}`);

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

const ENTITIES: Readonly<Record<string, string>> = {amp: "&", lt: "<", gt: ">", quot: "\"", apos: "'"};
const text = (escaped: string | undefined): string | undefined => escaped === undefined || /&(?!amp;|lt;|gt;|quot;|apos;)/u.test(escaped) ? undefined : escaped.replace(/&(amp|lt|gt|quot|apos);/gu, (_, name: string) => ENTITIES[name]!);
const firstProgram = (plist: string): string | undefined => text(/<key>ProgramArguments<\/key>\s*<array>\s*<string>([^<]*)<\/string>/u.exec(plist)?.[1]);
const SCRIPT = "./📜️script.ts";

/** 🔎️ What is at `path`: an executable regular file, nothing, or something that cannot be executed. */
export function workerStatusHostFileV1(path: string): WorkerStatusHostFileV1 {
  try {
    if (!statSync(path).isFile()) return "not-executable";
    accessSync(path, constants.X_OK);
    return "executable";
  } catch (error) {return ["ENOENT", "ENOTDIR"].includes((error as {code?: string}).code ?? "") ? "missing" : "not-executable";}
}

/** 🛂️ The host preflight of a rendered definition before anything is drained: its first program must be the absolute path of the consent host and that an executable file.
 * @see ../🧬️service.json `#/$defs/hostPreflight`
 * @see ../🧪️host-preflight.json */
export function workerStatusHostPreflightV1(plist: string, file: (path: string) => WorkerStatusHostFileV1 = workerStatusHostFileV1): WorkerStatusHostPreflightV1 {
  const path = firstProgram(plist);
  if (path === undefined || !isAbsolute(path) || !isHostExecutableV1(path)) return "host-not-first";
  const found = file(path);
  return found === "executable" ? "ready" : found === "missing" ? "host-missing" : "host-not-executable";
}


/** 🗂️ The binary macOS holds responsible for the service (its first program, the consent host) and the protected folder of the home that holds its working directory (Documents, Desktop or Downloads, else the working directory itself); the home is the `HOME` the definition sets, else `home`.
 * @see ../🧬️service.json `#/$defs/consentSubject`
 * @see https://support.apple.com/guide/mac-help/control-access-to-files-and-folders-on-mac-mchld5a35146/mac */
export function workerStatusConsentSubjectV1(plist: string, home: string): WorkerStatusConsentSubjectV1 {
  const directory = text(/<key>WorkingDirectory<\/key>\s*<string>([^<]*)<\/string>/u.exec(plist)?.[1]) ?? "", base = (text(/<key>EnvironmentVariables<\/key>\s*<dict>(?:(?!<\/dict>).)*?<key>HOME<\/key>\s*<string>([^<]*)<\/string>/su.exec(plist)?.[1]) ?? home).replace(/\/+$/u, "");
  const folder = ["Documents", "Desktop", "Downloads"].map(name => `${base}/${name}`).find(protectedFolder => directory === protectedFolder || directory.startsWith(`${protectedFolder}/`));
  return {binary: firstProgram(plist) ?? "", folder: folder ?? directory, directory};
}

/** 🧫️ The life probe of a rendered definition: the label `<label>.life`, `KeepAlive` false and `life <marker>` in place of the arguments after `./📜️script.ts`, so it runs once through the same host, program, working directory and environment without binding the socket or starting the client; undefined without that script argument.
 * @see ../🧬️service.json `#/$defs/life` */
export function workerStatusLifeAgentV1(plist: string, marker: string): string | undefined {
  const items: readonly string[] = /<key>ProgramArguments<\/key><array>(.*?)<\/array>/su.exec(plist)?.[1]?.match(/<string>[^<]*<\/string>/gu) ?? [], script = items.indexOf(`<string>${SCRIPT}</string>`);
  if (script < 0) return undefined;
  return plist.replace(`<key>Label</key><string>${LABEL}</string>`, () => `<key>Label</key><string>${LIFE_LABEL}</string>`).replace("<key>KeepAlive</key><true/>", "<key>KeepAlive</key><false/>")
    .replace(/(<key>ProgramArguments<\/key><array>)(.*?)(<\/array>)/su, (_, head: string, __: string, tail: string) => `${head}${[...items.slice(0, script + 1), "<string>life</string>", `<string>${xml(marker)}</string>`].join("")}${tail}`);
}

const lifeAgentOf = (ports: WorkerStatusPortsV1): string => join(paths(ports).life, "agent.plist");

const dropLife = (ports: WorkerStatusPortsV1): void => {
  if (loadedPid(ports, LIFE_LABEL).loaded) ports.run("launchctl", ["bootout", `gui/${ports.uid}/${LIFE_LABEL}`]);
  rmSync(paths(ports).life, {recursive: true, force: true});
};

const lookAtLife = (ports: WorkerStatusPortsV1, marker: string, elapsedMilliseconds: number): WorkerStatusLifeLookV1 => {
  const out = ports.run("launchctl", ["print", `gui/${ports.uid}/${LIFE_LABEL}`]), loaded = out.status === 0;
  return {marked: existsSync(marker), loaded, running: loaded && /^\s*state = running$/mu.test(out.stdout), exited: loaded && /^\s*last exit code = -?\d+/mu.test(out.stdout), elapsedMilliseconds};
};





const proveLife = async (ports: WorkerStatusPortsV1, plist: string, signal?: AbortSignal): Promise<Readonly<{verdict: WorkerStatusLifeV1; trouble: string}>> => {
  const agent = lifeAgentOf(ports), logFrom = logSize(ports), held = (() => {try {return readFileSync(agent, "utf8");} catch {return undefined;}})();
  const heldMarker = held === undefined ? undefined : text(/<string>life<\/string><string>([^<]*)<\/string><\/array>/u.exec(held)?.[1]);
  const kept = heldMarker !== undefined && held === workerStatusLifeAgentV1(plist, heldMarker) && loadedPid(ports, LIFE_LABEL).loaded;
  const marker = kept ? heldMarker : join(paths(ports).life, `${randomUUID()}.json`);
  let launch = "";
  if (!kept) {
    dropLife(ports);
    const life = workerStatusLifeAgentV1(plist, marker);
    if (life === undefined) return {verdict: "failed", trouble: `the definition names no ${SCRIPT} to probe`};
    mkdirSync(paths(ports).life, {recursive: true});
    writeFileSync(agent, life, {mode: 0o644});
    const out = ports.run("launchctl", ["bootstrap", `gui/${ports.uid}`, agent]);
    if (out.status !== 0) launch = `launchctl bootstrap ${out.status}: ${out.stderr.trim().slice(0, 200)}`;
  }
  try {
    const verdict = await awaitWorkerStatusLifeV1(ports, elapsed => lookAtLife(ports, marker, elapsed), signal);
    if (verdict === "held") return {verdict, trouble: ""};
    const trouble = verdict === "alive" ? "" : await workerStatusTroubleV1(ports, launch, logFrom, LIFE_LABEL);
    dropLife(ports);
    return {verdict, trouble};
  } catch (error) {
    dropLife(ports);
    throw error;
  }
};

const hostNotice = (state: Exclude<WorkerStatusHostPreflightV1, "ready">, program: string): Readonly<{en: string; de: string}> => {
  const ensure = "repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/📜️script.ts ensure";
  return state === "host-missing" ? notice(`The consent host ${program} does not exist; the running worker status service is left alone. Run ${ensure}`, `Der Zustimmungs-Host ${program} existiert nicht; der laufende Worker-Status-Dienst bleibt unberührt. ${ensure} ausführen`)
    : state === "host-not-executable" ? notice(`The consent host ${program} is not an executable file; the running worker status service is left alone. Run ${ensure}`, `Der Zustimmungs-Host ${program} ist keine ausführbare Datei; der laufende Worker-Status-Dienst bleibt unberührt. ${ensure} ausführen`)
    : notice(`The service definition does not start the consent host first (${program}); the running worker status service is left alone`, `Die Dienstdefinition startet den Zustimmungs-Host nicht zuerst (${program}); der laufende Worker-Status-Dienst bleibt unberührt`);
};

const consentNotice = (subject: WorkerStatusConsentSubjectV1, cause: "silent" | "grant-pending" = "silent"): Readonly<{en: string; de: string}> => {
  const seconds = workerStatusLifecycleV1.lifeMilliseconds / 1000;
  if (cause === "grant-pending") return notice(`The consent host waits for its macOS grant, so the worker status service is not changed: allow ${subject.binary} access to ${subject.folder} (System Settings > Privacy & Security > Files and Folders; the service works in ${subject.directory}). The running service stays as it is`,
    `Der Zustimmungs-Host wartet auf seine macOS-Freigabe, daher wird der Worker-Status-Dienst nicht geändert: ${subject.binary} den Zugriff auf ${subject.folder} erlauben (Systemeinstellungen > Datenschutz & Sicherheit > Dateien und Ordner; der Dienst arbeitet in ${subject.directory}). Der laufende Dienst bleibt unverändert`);
  return notice(`The new worker status service shows no sign of life after ${seconds} s although it keeps running: macOS most likely waits for the Files and Folders consent. Allow ${subject.binary} access to ${subject.folder} (System Settings > Privacy & Security > Files and Folders; the service works in ${subject.directory}). The running service stays as it is, the new one stays loaded and the next install takes over once it answers`,
    `Der neue Worker-Status-Dienst zeigt nach ${seconds} s kein Lebenszeichen, obwohl er weiterläuft: macOS wartet höchstwahrscheinlich auf die Zustimmung für Dateien und Ordner. ${subject.binary} den Zugriff auf ${subject.folder} erlauben (Systemeinstellungen > Datenschutz & Sicherheit > Dateien und Ordner; der Dienst arbeitet in ${subject.directory}). Der laufende Dienst bleibt unverändert, der neue bleibt geladen und die nächste Installation übernimmt, sobald er antwortet`);
};

const blocked = (ports: WorkerStatusPortsV1, state: WorkerStatusBlockedV1, identity: WorkerStatusIdentityV1 | undefined, text: Readonly<{en: string; de: string}>): WorkerStatusResultV1 => {
  const episode = workerStatusEpisodeV1(ports.directory, state);
  return {...result(ports, state, identity, text), episode};
};

const settled = (ports: WorkerStatusPortsV1, outcome: WorkerStatusResultV1): WorkerStatusResultV1 => {
  dropLife(ports);
  clearWorkerStatusEpisodeV1(ports.directory);
  return outcome;
};

const stageWorkerStatus = async (ports: WorkerStatusPortsV1, rendered: string, language: "en" | "de", signal?: AbortSignal): Promise<Readonly<{failure: Readonly<{en: string; de: string}>; blocked?: WorkerStatusBlockedV1} | {failure?: undefined; built: Readonly<{app: string; digest: string}>; plist: string}>> => {
  const host = ports.hostState === undefined ? undefined : await ports.hostState(signal);
  signal?.throwIfAborted();
  if (host?.state === "missing" || host?.state === "not-applicable") return {failure: notice(`${host.en} The running worker status service is left alone.`, `${host.de} Der laufende Worker-Status-Dienst bleibt unberührt.`), blocked: host.state === "missing" ? "host-missing" : "host-not-applicable"};
  if (host?.state === "grant-pending") {
    const consent = consentNotice(workerStatusConsentSubjectV1(rendered, ports.home), "grant-pending");
    return {failure: notice(`${host.en} ${consent.en}`, `${host.de} ${consent.de}`), blocked: "consent-pending"};
  }
  const preflight = workerStatusHostPreflightV1(rendered, ports.hostFile);
  if (preflight !== "ready") return {failure: hostNotice(preflight, firstProgram(rendered) ?? "-"), blocked: preflight};
  const built = await buildWorkerStatusClientV1(ports, language, signal);
  signal?.throwIfAborted();
  if ("error" in built) return {failure: notice(`The menu bar client could not be built: ${built.error}`, `Der Menüleisten-Client konnte nicht gebaut werden: ${built.error}`)};
  const chosen = pickWorkerStatusProgramV1(ports.run, workerStatusProgramsV1(ports.home));
  if ("error" in chosen) return {failure: notice(`No repo program can run the service, the running one is left alone: ${chosen.error}`, `Kein repo-Programm kann den Dienst ausführen, der laufende bleibt unberührt: ${chosen.error}`)};
  return {built, plist: withWorkerStatusProgramV1(rendered, chosen.program)};
};

/** 📥️ Installs or refreshes the service of this account (`🧬️service.json#/$defs/action`): the host preflight fails fast and touches nothing (host-missing, host-not-executable, host-not-first); the client is built and proved; a changed pair first proves its sign of life through the life probe with progress lines, and a probe that keeps running silent is consent-pending (the running service and the probe stay, reported once per episode); only then the installed pair is kept as `previous/`, the running instance drained, the new pair swapped in and booted until a fresh service answers (a silent one is started again with a doubling backoff, `bootWorkerStatusV1`); a silent or cancelled boot puts the previous pair back (`restored`), and without one the agent stays loaded for launchd and the next attempt (`failed`). An unchanged pair whose service answers is left alone. */
export async function installWorkerStatusV1(ports: WorkerStatusPortsV1, rendered: string, language: "en" | "de", signal?: AbortSignal): Promise<WorkerStatusResultV1> {
  const staged = await stageWorkerStatus(ports, rendered, language, signal);
  signal?.throwIfAborted();
  if (staged.failure !== undefined) return staged.blocked === undefined ? result(ports, "failed", await ports.identity(signal), staged.failure) : blocked(ports, staged.blocked, await ports.identity(signal), staged.failure);
  const {built, plist} = staged;
  const at = paths(ports), current = (() => {try {return readFileSync(at.target, "utf8");} catch {return undefined;}})(), running = await ports.identity(signal);
  signal?.throwIfAborted();
  const sameInstallation = current === plist && digestOf(at.installed) === built.digest;
  if (sameInstallation && running !== undefined && running.implementation === workerStatusImplementationV1() && !running.draining) return settled(ports, result(ports, "unchanged", running, notice("The worker status service is current and running", "Der Worker-Status-Dienst ist aktuell und läuft")));
  const life = await proveLife(ports, plist, signal);
  if (life.verdict === "held") return blocked(ports, "consent-pending", running, consentNotice(workerStatusConsentSubjectV1(plist, ports.home)));
  if (life.verdict !== "alive") return result(ports, "failed", running, notice(`The new worker status service gave no sign of life (${life.verdict}), the running one is left alone: ${life.trouble}`, `Der neue Worker-Status-Dienst gab kein Lebenszeichen (${life.verdict}), der laufende bleibt unberührt: ${life.trouble}`));
  rmSync(at.previous, {recursive: true, force: true});
  mkdirSync(at.previous, {recursive: true});
  if (existsSync(at.installed)) ports.run("ditto", [at.installed, join(at.previous, APP)]);
  if (current !== undefined) writeFileSync(join(at.previous, "agent.plist"), current);
  await bootout(ports);
  place(ports, built.app, plist);
  const {identity, trouble} = await (async () => {
    try {return await boot(ports, signal);} catch (error) {
      if (signal?.aborted) await restore(ports, "the install was cancelled before the new service answered", "die Installation wurde abgebrochen, bevor der neue Dienst antwortete");
      throw error;
    }
  })();
  signal?.throwIfAborted();
  if (identity !== undefined) return settled(ports, result(ports, "installed", identity, notice(`The worker status service runs as pid ${identity.pid} with client ${built.digest}`, `Der Worker-Status-Dienst läuft als PID ${identity.pid} mit Client ${built.digest}`)));
  const reason = silent(trouble);
  return restore(ports, reason.en, reason.de, signal);
}

async function restore(ports: WorkerStatusPortsV1, en: string, de: string, signal?: AbortSignal): Promise<WorkerStatusResultV1> {
  const at = paths(ports), app = join(at.previous, APP), agent = join(at.previous, "agent.plist");
  if (!existsSync(agent)) return result(ports, "failed", await ports.identity(), notice(`The worker status service failed (${en}); there was no previous one, so its agent stays loaded and the next attempt starts it again`, `Der Worker-Status-Dienst ist fehlgeschlagen (${de}); es gab keinen vorherigen, daher bleibt sein Agent geladen und der nächste Versuch startet ihn erneut`));
  await bootout(ports);
  place(ports, existsSync(app) ? app : at.installed, readFileSync(agent, "utf8"));
  const {identity, trouble} = await boot(ports, signal);
  signal?.throwIfAborted();
  return result(ports, "restored", identity, identity === undefined
    ? notice(`The worker status service failed (${en}); the previous one was put back but does not answer either: ${trouble}`, `Der Worker-Status-Dienst ist fehlgeschlagen (${de}); der vorherige wurde wiederhergestellt, antwortet aber ebenfalls nicht: ${trouble}`)
    : notice(`The worker status service failed (${en}); the previous one was put back and runs as pid ${identity.pid}`, `Der Worker-Status-Dienst ist fehlgeschlagen (${de}); der vorherige wurde wiederhergestellt und läuft als PID ${identity.pid}`));
}

/** 🪟️ Rebuilds and swaps only the menu bar client and ends the running one, which the service starts again. The agent definition, the service and the consent host stay as they are, so macOS sees no new program that would ask for a permission; refused without an installed service.
 * @see ../🎛️dashboard/🧬️dashboard.json */
export async function refreshWorkerStatusClientV1(ports: WorkerStatusPortsV1, language: "en" | "de", signal?: AbortSignal): Promise<WorkerStatusResultV1> {
  const at = paths(ports);
  if (!existsSync(at.installed) || !existsSync(at.target)) return result(ports, "refused", await ports.identity(signal), notice("The worker status service is not installed: run install first", "Der Worker-Status-Dienst ist nicht installiert: zuerst install ausführen"));
  const built = await buildWorkerStatusClientV1(ports, language, signal);
  signal?.throwIfAborted();
  if ("error" in built) return result(ports, "failed", await ports.identity(signal), notice(`The menu bar client could not be built: ${built.error}`, `Der Menüleisten-Client konnte nicht gebaut werden: ${built.error}`));
  if (digestOf(at.installed) === built.digest) return result(ports, "unchanged", await ports.identity(signal), notice("The menu bar client is current", "Der Menüleisten-Client ist aktuell"));
  rmSync(at.previous, {recursive: true, force: true});
  mkdirSync(at.previous, {recursive: true});
  ports.run("ditto", [at.installed, join(at.previous, APP)]);
  writeFileSync(join(at.previous, "agent.plist"), readFileSync(at.target));
  const next = `${at.installed}.next`;
  rmSync(next, {recursive: true, force: true});
  const copied = ports.run("ditto", [built.app, next]);
  if (copied.status !== 0) return result(ports, "failed", await ports.identity(signal), notice(`The menu bar client could not be copied: ${copied.stderr.trim()}`, `Der Menüleisten-Client konnte nicht kopiert werden: ${copied.stderr.trim()}`));
  rmSync(at.installed, {recursive: true, force: true});
  renameSync(next, at.installed);
  const identity = await ports.identity(signal), pid = identity?.client.pid ?? null;
  const restarted = pid !== null && (ports.kill?.(pid) ?? false);
  return result(ports, "installed", identity, restarted ? notice(`The menu bar client ${built.digest} is in place and the service starts it again`, `Der Menüleisten-Client ${built.digest} ist eingesetzt, der Dienst startet ihn neu`)
    : notice(`The menu bar client ${built.digest} is in place; it shows after the next start of the service`, `Der Menüleisten-Client ${built.digest} ist eingesetzt; er erscheint nach dem nächsten Start des Dienstes`));
}

/** ▶️ Loads the installed agent when needed and starts it; `started` when a freshly started service answers. */
export async function startWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  if (!existsSync(paths(ports).target)) return result(ports, "refused", undefined, notice("The worker status service is not installed: run install first", "Der Worker-Status-Dienst ist nicht installiert: zuerst install ausführen"));
  const {identity, trouble} = await boot(ports);
  return identity === undefined ? result(ports, "failed", await ports.identity(), notice(`The worker status service did not answer after its start: ${trouble}`, `Der Worker-Status-Dienst antwortete nach dem Start nicht: ${trouble}`))
    : result(ports, "started", identity, notice(`The worker status service runs as pid ${identity.pid}`, `Der Worker-Status-Dienst läuft als PID ${identity.pid}`));
}

/** 🩺️ The job state of launchd and the identity the service answers with. */
export async function workerStatusStateV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const identity = await ports.identity();
  return identity === undefined ? result(ports, "stopped", undefined, notice("The worker status service does not answer", "Der Worker-Status-Dienst antwortet nicht"))
    : result(ports, "running", identity, notice(`The worker status service runs as pid ${identity.pid}, client ${identity.client.state}`, `Der Worker-Status-Dienst läuft als PID ${identity.pid}, Client ${identity.client.state}`));
}

/** 🚰️ Lets the running service finish its requests and stop: the agent stays loaded with `KeepAlive`, so launchd starts a fresh instance after its throttle; only `stop` (bootout) keeps it stopped. */
export async function drainWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const asked = await ports.drain(), gone = asked ? await settleWorkerStatusV1(ports, {gone: true}) === undefined : true;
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
  const {identity, trouble} = await boot(ports);
  return result(ports, identity === undefined ? "failed" : "rolled-back", identity, identity === undefined ? notice(`The previous worker status service did not answer: ${trouble}`, `Der vorherige Worker-Status-Dienst antwortete nicht: ${trouble}`)
    : notice(`Rolled back: the previous worker status service runs as pid ${identity.pid}`, `Zurückgesetzt: der vorherige Worker-Status-Dienst läuft als PID ${identity.pid}`));
}
