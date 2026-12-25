import {spawn} from "node:child_process";
import {randomBytes} from "node:crypto";
import {chmodSync, closeSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {delimiter, isAbsolute, join} from "node:path";
import schema from "./🧬️dashboard.json" with {type: "json"};

/** ⏱️ The rules of the launcher (`🧬️dashboard.json#/$defs/policy`). */
export const dashboardPolicyV1 = Object.freeze(schema.$defs.policy.const);

export type DashboardLanguageV1 = "en" | "de";
export type DashboardViewV1 = "web" | "terminal";
export type DashboardVerbV1 = "web" | "tui" | "status" | "stop";
export type DashboardNoticeV1 = Readonly<{key: string; en: string; de: string}>;

/** 📨️ One line a dashboard verb answers (`🧬️dashboard.json#/$defs/event`). */
export type DashboardEventV1 =
  | Readonly<{state: "starting"; view: DashboardViewV1}>
  | Readonly<{state: "running"; view: "web"; url: string; reused: boolean; stoppable: boolean}>
  | Readonly<{state: "opened"; view: "terminal"}>
  | Readonly<{state: "stopped"; view: "web"}>
  | Readonly<{state: "failed"; view: DashboardViewV1; error: DashboardNoticeV1}>;

/** 🗃️ The record of the web dashboard this menu started, one per account (`🧬️dashboard.json#/$defs/record`). */
export type DashboardRecordV1 = Readonly<{version: 1; pid: number; dataDirectory: string; startedAtMs: number}>;

export type DashboardChildV1 = Readonly<{pid: number; exited: () => number | undefined}>;

/** 🔌️ What the launcher needs from the machine, replaceable by tests. */
export type DashboardPortsV1 = Readonly<{
  platform: NodeJS.Platform;
  environment: Readonly<Record<string, string | undefined>>;
  directory: string;
  worktree: string;
  language: DashboardLanguageV1;
  program: readonly string[];
  port: number;
  which: (name: string) => boolean;
  start: (argv: readonly string[], options: Readonly<{cwd: string; environment: Record<string, string>}>) => Promise<Readonly<{error?: string}>>;
  detach: (argv: readonly string[], options: Readonly<{cwd: string; environment: Record<string, string>; log: string}>) => DashboardChildV1;
  help: (argv: readonly string[], options: Readonly<{cwd: string; environment: Record<string, string>}>) => Promise<string | undefined>;
  alive: (pid: number) => boolean;
  terminate: (pid: number) => void;
  sleep: (milliseconds: number) => Promise<unknown>;
  now: () => number;
  startMs?: number;
  openMs?: number;
}>;

const TEXTS = {
  "dashboard.unsupported": ["The installed repo does not know `dashboard web` and `dashboard tui` yet; they arrive with the next repo binary", "Das installierte repo kennt `dashboard web` und `dashboard tui` noch nicht; sie kommen mit dem nächsten repo-Programm"],
  "dashboard.port-taken": ["Another program or a dashboard of another account answers on {address} and refuses this account's access token", "Unter {address} antwortet ein anderes Programm oder das Dashboard eines anderen Kontos und lehnt das Zugriffstoken dieses Kontos ab"],
  "dashboard.start-failed": ["The web dashboard did not start: {reason}", "Das Web-Dashboard startete nicht: {reason}"],
  "dashboard.no-browser": ["No browser could be opened ({reason}); the dashboard runs at {address}", "Es konnte kein Browser geöffnet werden ({reason}); das Dashboard läuft unter {address}"],
  "dashboard.no-desktop": ["There is no desktop session to open a terminal in", "Es gibt keine Desktop-Sitzung, in der ein Terminal geöffnet werden kann"],
  "dashboard.no-terminal": ["No terminal program was found; set TERMINAL", "Kein Terminalprogramm gefunden; TERMINAL setzen"],
  "dashboard.terminal-failed": ["The terminal could not be opened: {reason}", "Das Terminal konnte nicht geöffnet werden: {reason}"],
  "dashboard.not-ours": ["This web dashboard was not started from this menu; stop it where it was started", "Dieses Web-Dashboard wurde nicht aus diesem Menü gestartet; dort beenden, wo es gestartet wurde"],
  "dashboard.stop-failed": ["The web dashboard did not stop", "Das Web-Dashboard wurde nicht beendet"],
} as const;

/** 💬️ One bilingual notice of the launcher. */
export function dashboardNoticeV1(key: keyof typeof TEXTS, values: Readonly<Record<string, string>> = {}): DashboardNoticeV1 {
  const fill = (text: string): string => text.replace(/\{(\w+)\}/gu, (_, name: string) => values[name] ?? "");
  return {key, en: fill(TEXTS[key][0]), de: fill(TEXTS[key][1])};
}

/** 🌱️ The environment of everything the dashboard starts: the service bypass of the host capacity gate and its socket are not inherited, so builds stay admitted against memory. */
export function dashboardEnvironmentV1(environment: Readonly<Record<string, string | undefined>>, language: DashboardLanguageV1): Record<string, string> {
  const kept = Object.entries(environment).filter((entry): entry is [string, string] => entry[1] !== undefined && entry[0] !== "SEMIO_HOST_CAPACITY" && entry[0] !== "SEMIO_WORKER_STATUS_SOCKET");
  return {...Object.fromEntries(kept), SEMIO_LANGUAGE: language};
}

const vector = (text: string | undefined): string[] | undefined => {
  if (text === undefined || text === "") return undefined;
  const value: unknown = JSON.parse(text);
  if (!Array.isArray(value) || value.length === 0 || value.some(item => typeof item !== "string")) throw Error("A JSON argument vector is required / Ein JSON-Argumentvektor ist erforderlich");
  return value as string[];
};

/** 🌐️ How the default browser opens a local file; `SEMIO_DASHBOARD_URL_OPENER` (a JSON argument vector) replaces it, as in `repo dashboard`. */
export function dashboardBrowserPlanV1(platform: NodeJS.Platform, environment: Readonly<Record<string, string | undefined>>, target: string): string[] {
  const chosen = vector(environment.SEMIO_DASHBOARD_URL_OPENER);
  if (chosen) return [...chosen, target];
  if (platform === "win32") return ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", `Start-Process '${target.replaceAll("'", "''")}'`];
  return [platform === "darwin" ? "open" : "xdg-open", target];
}

/** 🎟️ A page only this account can read that sends the browser to the dashboard, so the token is neither a process argument nor a log line. */
export function dashboardRedirectV1(address: string, token: string): string {
  const url = `${address}/#token=${encodeURIComponent(token)}`;
  return `<!doctype html>\n<meta charset="utf-8">\n<meta name="referrer" content="no-referrer">\n<title>repo dashboard</title>\n<script>location.replace(${JSON.stringify(url).replaceAll("<", "\\u003c")});</script>\n`;
}

export type DashboardPlanV1 = Readonly<{argv: string[]; file?: Readonly<{name: string; content: string}>}>;

const shell = (text: string): string => `'${text.replaceAll("'", "'\\''")}'`;
const LINUX_TERMINALS: readonly Readonly<{name: string; argv: (worktree: string) => string[]}>[] = [
  {name: "x-terminal-emulator", argv: () => ["-e"]},
  {name: "gnome-terminal", argv: worktree => [`--working-directory=${worktree}`, "--"]},
  {name: "konsole", argv: worktree => ["--workdir", worktree, "-e"]},
  {name: "xfce4-terminal", argv: worktree => [`--working-directory=${worktree}`, "-x"]},
  {name: "xterm", argv: () => ["-e"]},
];

/** ⌨️ How `repo dashboard tui` opens in the worktree, with the same language and data folder as the web dashboard. Terminals do not reliably inherit an environment, so it travels in a script (macOS `.command`, Windows `.cmd`) or through `env` (Linux). `SEMIO_STATUS_TERMINAL` (a JSON argument vector) replaces the terminal.
 * @see https://learn.microsoft.com/windows/terminal/command-line-arguments */
export function dashboardTerminalPlanV1(input: Readonly<{platform: NodeJS.Platform; worktree: string; program: string; directory: string; dataDirectory: string; environment: Readonly<Record<string, string | undefined>>; language: DashboardLanguageV1; which: (name: string) => boolean}>): DashboardPlanV1 | Readonly<{error: DashboardNoticeV1}> {
  const {platform, worktree, program, environment, language, which, dataDirectory} = input;
  const settings = [`SEMIO_LANGUAGE=${language}`, `SEMIO_DASHBOARD_DATA=${dataDirectory}`];
  const command = ["env", "-u", "SEMIO_HOST_CAPACITY", ...settings, program, "dashboard", "tui"];
  const chosen = vector(environment.SEMIO_STATUS_TERMINAL);
  if (chosen) return {argv: [...chosen, ...command]};
  if (platform === "darwin") {
    const content = `#!/bin/sh\nunset SEMIO_HOST_CAPACITY\nexport SEMIO_LANGUAGE=${language}\nexport SEMIO_DASHBOARD_DATA=${shell(dataDirectory)}\ncd ${shell(worktree)} || exit 1\nexec ${shell(program)} dashboard tui\n`;
    return {argv: ["open", join(input.directory, "dashboard.command")], file: {name: "dashboard.command", content}};
  }
  if (platform === "win32") {
    const batch = (text: string): string => text.replaceAll("%", "%%");
    const content = ["@echo off", "chcp 65001 >nul", 'set "SEMIO_HOST_CAPACITY="', ...settings.map(setting => `set "${batch(setting)}"`), `cd /d "${batch(worktree)}"`, `"${batch(program)}" dashboard tui`, ""].join("\r\n");
    const script = ["cmd.exe", "/d", "/k", join(input.directory, "dashboard.cmd")];
    return {argv: which("wt.exe") ? ["wt.exe", "-d", worktree, ...script] : ["cmd.exe", "/d", "/c", "start", "", "/d", worktree, ...script], file: {name: "dashboard.cmd", content}};
  }
  if (!environment.DISPLAY && !environment.WAYLAND_DISPLAY) return {error: dashboardNoticeV1("dashboard.no-desktop")};
  if (environment.TERMINAL && which(environment.TERMINAL)) return {argv: [environment.TERMINAL, "-e", ...command]};
  const found = LINUX_TERMINALS.find(terminal => which(terminal.name));
  return found ? {argv: [found.name, ...found.argv(worktree), ...command]} : {error: dashboardNoticeV1("dashboard.no-terminal")};
}

/** 🗃️ The record in `directory`, `undefined` when there is none or it is not whole. */
export function dashboardRecordV1(directory: string): DashboardRecordV1 | undefined {
  try {
    const value = JSON.parse(readFileSync(join(directory, "web.json"), "utf8")) as DashboardRecordV1;
    return value.version === 1 && Number.isSafeInteger(value.pid) && value.pid > 1 && typeof value.dataDirectory === "string" ? value : undefined;
  } catch {return undefined;}
}

const addressOf = (ports: DashboardPortsV1): string => `http://127.0.0.1:${ports.port}`;
const privateData = (ports: DashboardPortsV1): string => ports.environment.SEMIO_DASHBOARD_DATA || join(ports.directory, "data");
const tokenOf = (data: string): string | undefined => {try {return readFileSync(join(data, "access"), "utf8").trim() || undefined;} catch {return undefined;}};

type Probe = Readonly<{state: "up"; dataDirectory: string; token: string} | {state: "down" | "foreign"}>;

/** 🩺️ Who answers on the dashboard port: ours when an authenticated route accepts a token of this account. */
const probe = async (ports: DashboardPortsV1): Promise<Probe> => {
  const supplied = ports.environment.SEMIO_DASHBOARD_TOKEN;
  const folders = [privateData(ports), dashboardRecordV1(ports.directory)?.dataDirectory, join(ports.worktree, ".cache", "dashboard")].filter((folder): folder is string => folder !== undefined);
  const candidates = [...new Set(folders)].map(dataDirectory => ({dataDirectory, token: supplied || tokenOf(dataDirectory)}));
  for (const candidate of [...candidates.filter(entry => entry.token), {dataDirectory: privateData(ports), token: undefined}]) {
    try {
      const answer = await fetch(`${addressOf(ports)}/api/preferences`, {headers: candidate.token ? {authorization: `Bearer ${candidate.token}`} : {}, redirect: "manual", signal: AbortSignal.timeout(dashboardPolicyV1.probeMs)});
      await answer.body?.cancel();
      if (candidate.token && answer.status !== 401 && answer.status !== 403) return {state: "up", dataDirectory: candidate.dataDirectory, token: candidate.token};
    } catch (error) {
      if ((error as Error).name !== "TimeoutError") return {state: "down"};
    }
  }
  return {state: "foreign"};
};

const owned = (ports: DashboardPortsV1, found: Probe): DashboardRecordV1 | undefined => {
  const record = dashboardRecordV1(ports.directory);
  return record && found.state === "up" && found.dataDirectory === record.dataDirectory && ports.alive(record.pid) ? record : undefined;
};

/** 🔒️ Takes the start lock of the account; a lock of a dead or overdue holder is removed. */
const lock = (ports: DashboardPortsV1): (() => void) | undefined => {
  const path = join(ports.directory, "web.lock");
  try {writeFileSync(path, String(process.pid), {flag: "wx", mode: 0o600});} catch {
    try {
      const holder = Number(readFileSync(path, "utf8")), age = ports.now() - statSync(path).mtimeMs;
      if (age > (ports.startMs ?? dashboardPolicyV1.startMs) || holder > 0 && !ports.alive(holder)) rmSync(path, {force: true});
    } catch {}
    return undefined;
  }
  return () => rmSync(path, {force: true});
};

const tail = (path: string): string => {try {return readFileSync(path, "utf8").trim().split("\n").slice(-3).join(" ").slice(0, 400);} catch {return "";}};

/** 🔎️ Whether the installed program knows the console verbs; `--help` only prints. */
const knows = async (ports: DashboardPortsV1, context: Readonly<{cwd: string; environment: Record<string, string>}>): Promise<boolean> =>
  (await ports.help([...ports.program, "dashboard", "web", "--help"], context))?.includes("| tui |") === true;

type Ensured = Readonly<{token: string; reused: boolean; stoppable: boolean} | {error: DashboardNoticeV1}>;

/** 🚀️ Reuses the answering dashboard or starts `repo dashboard web` once per account and waits until it answers. */
const ensureWeb = async (ports: DashboardPortsV1, context: Readonly<{cwd: string; environment: Record<string, string>}>): Promise<Ensured> => {
  const startMs = ports.startMs ?? dashboardPolicyV1.startMs, deadline = ports.now() + startMs, address = addressOf(ports);
  const reuse = (found: Probe): Ensured | undefined => found.state === "up" ? {token: found.token, reused: true, stoppable: owned(ports, found) !== undefined} : undefined;
  const failed = (reason: string): Ensured => ({error: dashboardNoticeV1("dashboard.start-failed", {reason})});
  let release: (() => void) | undefined;
  try {
    while (!release) {
      const found = reuse(await probe(ports));
      if (found) return found;
      release = lock(ports);
      if (release) break;
      if (ports.now() >= deadline) return failed("another start holds the lock / ein anderer Start hält die Sperre");
      await ports.sleep(dashboardPolicyV1.pollMs);
    }
    const before = await probe(ports);
    if (before.state === "foreign") return {error: dashboardNoticeV1("dashboard.port-taken", {address})};
    const found = reuse(before);
    if (found) return found;
    if (!await knows(ports, context)) return {error: dashboardNoticeV1("dashboard.unsupported")};
    const dataDirectory = privateData(ports), log = join(ports.directory, "web.log");
    mkdirSync(dataDirectory, {recursive: true, mode: 0o700});
    const child = ports.detach([...ports.program, "dashboard", "web", `127.0.0.1:${ports.port}`], {cwd: context.cwd, environment: {...context.environment, SEMIO_DASHBOARD_DATA: dataDirectory}, log});
    writeFileSync(join(ports.directory, "web.json"), JSON.stringify({version: 1, pid: child.pid, dataDirectory, startedAtMs: ports.now()} satisfies DashboardRecordV1), {mode: 0o600});
    while (ports.now() < deadline) {
      const started = await probe(ports);
      if (started.state === "up") return {token: started.token, reused: false, stoppable: true};
      const code = child.exited();
      if (code !== undefined) {rmSync(join(ports.directory, "web.json"), {force: true}); return failed(tail(log) || `exit ${code}`);}
      await ports.sleep(dashboardPolicyV1.pollMs);
    }
    ports.terminate(child.pid);
    rmSync(join(ports.directory, "web.json"), {force: true});
    return failed(tail(log) || `no answer within ${Math.round(startMs / 1000)} s / keine Antwort`);
  } finally {release?.();}
};

/** 🎛️ Runs one dashboard verb of the menu and reports each step as an event; returns the exit code. */
export async function runDashboardV1(verb: DashboardVerbV1, ports: DashboardPortsV1, emit: (event: DashboardEventV1) => void): Promise<number> {
  const view: DashboardViewV1 = verb === "tui" ? "terminal" : "web";
  const fail = (error: DashboardNoticeV1): number => {emit({state: "failed", view, error}); return 1;};
  const address = addressOf(ports), running = (reused: boolean, stoppable: boolean): void => emit({state: "running", view: "web", url: address, reused, stoppable});
  mkdirSync(ports.directory, {recursive: true, mode: 0o700});
  if (verb === "status" || verb === "stop") {
    const found = await probe(ports), record = owned(ports, found);
    if (verb === "status") {
      if (found.state === "up") running(true, record !== undefined);
      else emit({state: "stopped", view: "web"});
      return 0;
    }
    if (found.state === "up") {
      if (!record) return fail(dashboardNoticeV1("dashboard.not-ours"));
      ports.terminate(record.pid);
      const deadline = ports.now() + dashboardPolicyV1.openMs;
      while ((await probe(ports)).state === "up") {
        if (ports.now() >= deadline) return fail(dashboardNoticeV1("dashboard.stop-failed"));
        await ports.sleep(dashboardPolicyV1.pollMs);
      }
    }
    rmSync(join(ports.directory, "web.json"), {force: true});
    emit({state: "stopped", view: "web"});
    return 0;
  }
  emit({state: "starting", view});
  const context = {cwd: ports.worktree, environment: dashboardEnvironmentV1(ports.environment, ports.language)};
  try {
    if (verb === "tui") {
      const found = await probe(ports);
      const plan = dashboardTerminalPlanV1({...ports, program: ports.program.at(-1)!, dataDirectory: found.state === "up" ? found.dataDirectory : privateData(ports)});
      if ("error" in plan) return fail(plan.error);
      if (!await knows(ports, context)) return fail(dashboardNoticeV1("dashboard.unsupported"));
      if (plan.file) {const path = join(ports.directory, plan.file.name); writeFileSync(path, plan.file.content); chmodSync(path, 0o700);}
      const started = await ports.start(plan.argv, context);
      if (started.error !== undefined) return fail(dashboardNoticeV1("dashboard.terminal-failed", {reason: started.error}));
      emit({state: "opened", view: "terminal"});
      return 0;
    }
    const ensured = await ensureWeb(ports, context);
    if ("error" in ensured) return fail(ensured.error);
    for (const name of readdirSync(ports.directory).filter(name => name.startsWith("open-"))) {
      if (ports.now() - statSync(join(ports.directory, name)).mtimeMs > (ports.openMs ?? dashboardPolicyV1.openMs)) rmSync(join(ports.directory, name), {force: true});
    }
    const page = join(ports.directory, `open-${randomBytes(8).toString("hex")}.html`);
    writeFileSync(page, dashboardRedirectV1(address, ensured.token), {mode: 0o600, flag: "wx"});
    try {
      const opened = await ports.start(dashboardBrowserPlanV1(ports.platform, ports.environment, page), context);
      if (opened.error !== undefined) return fail(dashboardNoticeV1("dashboard.no-browser", {reason: opened.error, address}));
      running(ensured.reused, ensured.stoppable);
      await ports.sleep(ports.openMs ?? dashboardPolicyV1.openMs);
      return 0;
    } finally {rmSync(page, {force: true});}
  } catch (error) {
    return fail(dashboardNoticeV1(view === "web" ? "dashboard.start-failed" : "dashboard.terminal-failed", {reason: String((error as Error).message ?? error).slice(0, 400)}));
  }
}

/** 🧭️ The program that owns the dashboard: `SEMIO_DASHBOARD_CLI` (a JSON argument vector), else what `choose` finds on this machine. */
export const dashboardProgramV1 = (environment: Readonly<Record<string, string | undefined>>, choose: () => string): readonly string[] => vector(environment.SEMIO_DASHBOARD_CLI) ?? [choose()];

/** 🔌️ The ports of this machine: programs are looked up on `PATH`, terminals and browsers are started detached and count as open when they did not fail within `settleMs`, and the web dashboard is its own process group with its output in a private log. */
export function dashboardPortsV1(input: Readonly<{environment: Readonly<Record<string, string | undefined>>; directory: string; worktree: string; language: DashboardLanguageV1; program: readonly string[]; platform?: NodeJS.Platform; port?: number}>): DashboardPortsV1 {
  const {environment, directory, worktree, language, program, platform = process.platform, port = dashboardPolicyV1.port} = input;
  return {
    platform, environment, directory, worktree, language, program, port,
    which: name => (isAbsolute(name) ? [name] : (environment.PATH ?? environment.Path ?? "").split(delimiter).filter(Boolean).map(folder => join(folder, name))).some(path => existsSync(path)),
    start: (argv, options) => new Promise(done => {
      const [command, ...args] = argv;
      const child = spawn(command!, args, {cwd: options.cwd, env: options.environment, detached: true, stdio: "ignore"});
      const timer = setTimeout(() => done({}), dashboardPolicyV1.settleMs);
      child.on("error", error => {clearTimeout(timer); done({error: error.message});});
      child.on("exit", code => {clearTimeout(timer); done(code === 0 ? {} : {error: `${command} ${code}`});});
      child.unref();
    }),
    detach: (argv, options) => {
      const output = openSync(options.log, "w", 0o600), [command, ...args] = argv;
      let code: number | undefined;
      const child = spawn(command!, args, {cwd: options.cwd, env: options.environment, detached: true, stdio: ["ignore", output, output], windowsHide: true});
      child.on("error", () => {code = -1;});
      child.on("exit", status => {code = status ?? -1;});
      child.unref();
      closeSync(output);
      return {pid: child.pid ?? 0, exited: () => code};
    },
    help: (argv, options) => new Promise(done => {
      const [command, ...args] = argv;
      const child = spawn(command!, args, {cwd: options.cwd, env: options.environment, stdio: ["ignore", "pipe", "ignore"], windowsHide: true, timeout: dashboardPolicyV1.startMs});
      let out = "";
      child.stdout.on("data", (chunk: Buffer) => {out = (out + chunk.toString("utf8")).slice(-65536);});
      child.on("error", () => done(undefined));
      child.on("close", code => done(code === 0 ? out : undefined));
    }),
    alive: pid => {try {process.kill(pid, 0); return true;} catch (error) {return (error as {code?: string}).code === "EPERM";}},
    terminate: pid => {
      if (pid <= 1) return;
      if (platform === "win32") {spawn("taskkill.exe", ["/T", "/F", "/PID", String(pid)], {stdio: "ignore", windowsHide: true}).on("error", () => {}); return;}
      try {process.kill(-pid, "SIGTERM");} catch {try {process.kill(pid, "SIGTERM");} catch {}}
    },
    sleep: milliseconds => new Promise(done => setTimeout(done, milliseconds)),
    now: () => Date.now(),
  };
}
