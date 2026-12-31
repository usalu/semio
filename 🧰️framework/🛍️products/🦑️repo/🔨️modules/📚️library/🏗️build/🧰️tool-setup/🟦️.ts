import {existsSync, realpathSync} from "node:fs";
import {homedir} from "node:os";
import {dirname, join, posix, win32} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import type {NativeToolV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import {pythonInterpreterDirectoryV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type: "json"};
import bootstrapPins from "../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json" with {type: "json"};
import document from "./🔣️.json" with {type: "json"};
import {toolchainMissingV1, toolchainQueriesV1, type ToolCompleteResultsV1, type ToolCompleteSpecV1, type ToolQueryResultV1} from "./🧩️complete/🟦️.ts";
import {toolSetupRefusalLinesV1} from "./🛑️refusal/🟦️.ts";
import {toolReceiptCurrentV1, toolReceiptKeptLineV1, type ToolReceiptStoreV1, type ToolReceiptV1} from "./🧾️receipts/🟦️.ts";
import {ToolStepStalledV1, retryToolStepV1, runToolStepV1, toolStepAttemptsV1, type ToolStepPortsV1, type ToolStepReporterV1} from "./📈️step-progress/🟦️.ts";
import { refuseBuildV1 } from "../📖️texts/🟦️.ts";

if (validateJsonSchemaSubset(schema, document, schema).length) throw new Error("Closed pinned tool table required / Geschlossene Tabelle der gepinnten Werkzeuge erforderlich");

/** 🧷️ How a pin is written: the value itself, or a pointer, pattern or row filter into the file that owns it. */
export type ToolPinV1 =
  | Readonly<{format: "value"; value: string}>
  | Readonly<{format: "json"; file: string; pointer: string}>
  | Readonly<{format: "regex"; file: string; pattern: string; flags?: string}>
  | Readonly<{format: "rows"; file: string; pointer: string; where: Readonly<Record<string, string>>; field: string; package?: string; from?: string}>;
/** 📍️ How a provisioned or installed copy is found. */
export type ToolLocateV1 =
  | Readonly<{kind: "provisioned"; family: "bun" | "bazel" | "cargo" | "binaryen" | "dotnet"; executable: string}>
  | Readonly<{kind: "provisioned"; family: "native"; tool: NativeToolV1; executable: string}>
  | Readonly<{kind: "path"; names: readonly string[]; directories: readonly string[]; windowsProgramDirectories?: readonly string[]}>
  | Readonly<{kind: "python"; interpreter: string}>
  | Readonly<{kind: "hook" | "bootstrap-node"}>;
/** 🧰️ How a missing or drifted tool is provisioned. */
export type ToolSetupKindV1 =
  | Readonly<{kind: "bun" | "bootstrap" | "bootstrap-node" | "rust" | "dotnet" | "bazel" | "binaryen"}>
  | Readonly<{kind: "native"; tool: NativeToolV1}>
  | Readonly<{kind: "python"; interpreter: string}>
  | Readonly<{kind: "script"; script: string; prepare: readonly string[]; verify?: readonly string[]}>;
/** 🔥️ One preparation of the table that is not a pinned tool. */
export type ToolStepV1 = (typeof document.steps)[number];
/** 🏓️ One row of the table. */
export type ToolRowV1 = Omit<(typeof document.tools)[number], "pin" | "locate" | "setup" | "platforms" | "complete"> & Readonly<{platforms?: readonly ("darwin" | "linux" | "win32")[]; complete?: ToolCompleteSpecV1; pin: ToolPinV1; locate: readonly ToolLocateV1[]; setup: ToolSetupKindV1}>;
/** 🧾️ The authored table of every pinned tool: pins as pointers, probes, locations and provisioners. */
export const TOOL_SETUP_V1: Omit<typeof document, "tools"> & Readonly<{tools: readonly ToolRowV1[]}> = document as unknown as Omit<typeof document, "tools"> & Readonly<{tools: readonly ToolRowV1[]}>;
/** 🩺️ The verdict on one tool. */
export type ToolStatusV1 = "ok" | "missing" | "differs" | "failed" | "deferred";
/** 📊️ What verification found for one tool on this machine. */
export type ToolReportV1 = Readonly<{id: string; pin: string; found: string | null; status: ToolStatusV1; location: string | null; message?: string}>;
/** 🔌️ Everything verification touches outside the pure table: files, child programs, the platform and the provisioned layouts; replaceable so every host and every failure is testable on any host. */
export type ToolContextV1 = Readonly<{
  root: string;
  toolsRoot: string;
  platform: NodeJS.Platform;
  environment: Readonly<Record<string, string | undefined>>;
  home: string;
  read(path: string): string;
  exists(path: string): boolean;
  list(directory: string): readonly string[];
  resolvePackage(name: string, from: string): string;
  capture(command: string, args: readonly string[], cwd: string, signal: AbortSignal): Promise<string>;
  provisioned(locate: Extract<ToolLocateV1, {kind: "provisioned"}>, pin: string): string | undefined;
  hook(row: ToolRowV1, pin: string, signal: AbortSignal): Promise<Readonly<{found: string | null; location: string | null; reason?: string}>>;
}>;

/** 🗣️ Renders one text of the table in the resolved language; without a resolvable language it renders every language, so no language is ever assumed. */
export function toolSetupMessageV1(key: keyof typeof document.messages.texts, values: Readonly<Record<string, string | number>> = {}, environment: Readonly<Record<string, string | undefined>> = process.env, args: readonly string[] = []): string {
  const text = document.messages.texts[key] as Readonly<Record<string, string>>, fill = (template: string) => template.replace(/\{([a-z]+)\}/gu, (_all, name: string) => String(values[name] ?? "{" + name + "}"));
  try {
    return fill(text[resolveLanguageV1(document.messages.languages, args, environment, () => []).language]!);
  } catch {
    return document.messages.languages.map(language => fill(text[language]!)).join(" / ");
  }
}

/** 🔎️ Finds one row by its id. */
export function toolRowV1(id: string, environment: Readonly<Record<string, string | undefined>> = process.env): ToolRowV1 {
  const row = TOOL_SETUP_V1.tools.find(candidate => candidate.id === id);
  if (!row) throw new Error(toolSetupMessageV1("unknown", {tool: id}, environment));
  return row;
}

/** 📋️ The rows of a selection in table order: `all` or the ids named. */
export function toolRowsV1(selection: "all" | readonly string[], environment: Readonly<Record<string, string | undefined>> = process.env): readonly ToolRowV1[] {
  const ids = selection === "all" ? document.groups.all : selection;
  return ids.map(id => toolRowV1(id, environment)).filter(row => selection !== "all" || row.platforms === undefined || (row.platforms as readonly string[]).includes(process.platform));
}

/** 📌️ The version of a tool whose pin is the value the table itself holds. */
export function toolPinValueV1(id: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  const pin = toolRowV1(id, environment).pin;
  if (pin.format !== "value") throw new Error(toolSetupMessageV1("pinfile", {tool: id, file: "tool table"}, environment));
  return pin.value;
}

const at = (value: unknown, pointer: string): unknown => pointer.split("/").slice(1).reduce<unknown>((current, key) => (current as Record<string, unknown> | undefined)?.[key], value);

/** 📖️ Reads the pin a row names from the pin file that owns it; the pin is never copied. */
export function resolvePinV1(row: ToolRowV1, context: Pick<ToolContextV1, "root" | "read" | "resolvePackage" | "environment">): string {
  const pin = row.pin, fail = (file: string): Error => new Error(toolSetupMessageV1("pinfile", {tool: row.id, file}, context.environment));
  if (pin.format === "value") return pin.value;
  const file = "package" in pin && pin.package !== undefined ? join(dirname(context.resolvePackage(pin.package, "from" in pin && pin.from !== undefined ? pin.from : pin.package)), ...pin.file.split("/")) : join(context.root, ...pin.file.split("/"));
  let value: unknown;
  try {
    const text = context.read(file);
    if (pin.format === "regex") return new RegExp(pin.pattern, "flags" in pin ? pin.flags : "").exec(text)?.[1] ?? (() => { throw fail(file); })();
    value = at(JSON.parse(text), pin.pointer);
  } catch (error) {
    throw error instanceof Error && error.message.includes(row.id) ? error : fail(file);
  }
  if (pin.format === "json") {
    if (typeof value !== "string") throw fail(file);
    return value;
  }
  const match = (Array.isArray(value) ? value : []).find(candidate => Object.entries(pin.where).every(([key, expected]) => String((candidate as Record<string, unknown>)[key]) === expected)) as Record<string, unknown> | undefined;
  if (typeof match?.[pin.field] !== "string") throw fail(file);
  return match[pin.field] as string;
}

/** ⚖️ Decides whether a found version satisfies a pin: equal, or the pin names a series (`3.14`) the found version belongs to. */
export function toolVersionMatchesV1(found: string, pin: string): boolean {
  return found === pin || found.startsWith(pin + ".");
}

const environmentValue = (environment:ToolContextV1["environment"], name:string, insensitive:boolean):string|undefined => environment[insensitive ? Object.keys(environment).find(key => key.toLowerCase() === name.toLowerCase()) ?? name : name];
const expand = (entry:string, context:ToolContextV1, path:typeof win32):string|undefined =>
  entry.startsWith("$") ? environmentValue(context.environment,entry.slice(1),context.platform === "win32") : entry.startsWith("~") ? path.join(context.home,entry.slice(1)) : entry;

const absoluteWindowsDirectory = (value:string|undefined):value is string => value !== undefined && /^[A-Za-z]:[/\\]/u.test(value);
const windowsNode = bootstrapPins.definitions.WindowsNodeInstallation.const;

function windowsBootstrapNodeV1(pin:string,environment:ToolContextV1["environment"]):string|undefined {
  const root = environmentValue(environment,windowsNode.environment,true);
  if (absoluteWindowsDirectory(root) && new RegExp(windowsNode.versionPattern,"u").test(pin))
    return win32.join(root,...windowsNode.directories,windowsNode.versionPrefix+pin,windowsNode.executable);
}

function windowsProgramDirectoriesV1(environment:ToolContextV1["environment"], names:readonly string[]):string[] {
  const directories:string[] = [];
  for (const name of ["ProgramW6432","ProgramFiles"]) {
    const root = environmentValue(environment,name,true);
    if (absoluteWindowsDirectory(root)) directories.push(...names.map(directory => win32.join(root,directory)));
  }
  return directories;
}

function pythonInterpreter(context: ToolContextV1, series: string): string | undefined {
  const directory = pythonInterpreterDirectoryV1(context.toolsRoot), windows = context.platform === "win32";
  const matches = context.list(directory).filter(name => name.startsWith("cpython-" + series + ".")).sort().reverse();
  for (const name of matches) {
    const candidate = windows ? join(directory, name, "python.exe") : join(directory, name, "bin", "python3");
    if (context.exists(join(directory, name, ".toolchain.json")) && context.exists(candidate)) return candidate;
  }
  return undefined;
}

/** 📦️ Finds the `package.json` of a package the way Node resolves it from an installed package: in the `node_modules` directories above the real directory of `from`. */
export function resolveSiblingPackageV1(root: string, name: string, from: string): string {
  for (let current = dirname(realpathSync(join(root, "node_modules", from))); ; current = dirname(current)) {
    const candidate = join(current, name, "package.json");
    if (existsSync(candidate)) return candidate;
    if (dirname(current) === current) throw new Error(name);
  }
}

/** ⏮️ Finds the first copy of a tool the row's locators name: provisioned in the tools partition first, then installed on the machine. */
export function locateToolV1(row: ToolRowV1, pin: string, context: ToolContextV1): string | undefined {
  const windows = context.platform === "win32", path = windows ? win32 : posix, suffix = windows ? ".exe" : "";
  for (const locate of row.locate) {
    if (locate.kind === "bootstrap-node" && windows) {
      const found = windowsBootstrapNodeV1(pin,context.environment);
      if (found !== undefined && context.exists(found)) return found;
    } else if (locate.kind === "provisioned") {
      const found = context.provisioned(locate, pin);
      if (found !== undefined && context.exists(found)) return found;
    } else if (locate.kind === "python") {
      const found = pythonInterpreter(context, pin);
      if (found !== undefined) return found;
    } else if (locate.kind === "path") {
      const directories = locate.directories.map(entry => expand(entry,context,path)).filter((entry): entry is string => entry !== undefined);
      if (windows && locate.windowsProgramDirectories !== undefined) directories.push(...windowsProgramDirectoriesV1(context.environment,locate.windowsProgramDirectories));
      directories.push(...(environmentValue(context.environment,"PATH",true) ?? "").split(path.delimiter).filter(Boolean));
      for (const directory of directories) for (const name of locate.names) {
        const candidate = path.join(directory, name.endsWith(suffix) ? name : name + suffix);
        if (context.exists(candidate)) return candidate;
      }
    }
  }
  return undefined;
}

/** 📦️ A successful issued probe's complete observed text before version interpretation. */
export type ToolProbeOutputV1 = Readonly<{pin:string;location:string;output:string}>;

/** 🔎️ Resolves and observes one tool under the caller's issued control. */
export async function observeToolV1(row: ToolRowV1, context: ToolContextV1, signal: AbortSignal): Promise<ToolReportV1|ToolProbeOutputV1> {
  signal.throwIfAborted();
  let pin: string;
  try {
    pin = resolvePinV1(row, context);
  } catch (error) {
    return Object.freeze({id: row.id, pin: "-", found: null, status: "failed", location: null, message: (error as Error).message});
  }
  let location: string | undefined;
  try {
    if (row.probe.mode === "hook") {
      const result = await context.hook(row, pin, signal);
      return Object.freeze({id: row.id, pin, found: result.found, location: result.location, status: result.found === null ? "missing" : toolVersionMatchesV1(result.found, pin) ? "ok" : "differs", ...result.reason === undefined ? {} : {message: result.reason}});
    }
    location = locateToolV1(row, pin, context);
    if (location === undefined) return Object.freeze({id: row.id, pin, found: null, location: null, status: "missing"});
    const output = await context.capture(location, row.probe.arguments.map(argument => argument.replace("{pin}", pin)), context.root, signal);
    return Object.freeze({pin,location,output});
  } catch (error) {
    signal.throwIfAborted();
    if ((error as Error).name === "ToolHookTimeout" || (error as Error).name === "ToolHookHeld") throw error;
    return Object.freeze({id: row.id, pin, found: null, location: location ?? null, status: "failed", message: (error as Error).message});
  }
}

/** 🆚️ Compares an issued probe with its pin using the retained tool policy. */
export function finishToolProbeV1(row:ToolRowV1,observed:ToolReportV1|ToolProbeOutputV1,signal:AbortSignal):ToolReportV1 {
  signal.throwIfAborted();
  if (!("output" in observed)) return observed;
  const {pin,location,output}=observed;
  try {
    if (row.probe.mode === "hook") throw refuseBuildV1("failed","tool-setup.verification-hook-has-no-tool-output");
    if (row.probe.mode === "listed") {
      const listed = new RegExp(row.probe.pattern.replace("{pin}", pin.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")), "mu").exec(output)?.[1] ?? null;
      return Object.freeze({id: row.id, pin, found: listed, location, status: listed === null ? "differs" : "ok"});
    }
    const found = new RegExp(row.probe.pattern, "mu").exec(output)?.[1] ?? null;
    return Object.freeze({id: row.id, pin, found, location, status: found === null ? "failed" : toolVersionMatchesV1(found, pin) ? "ok" : "differs"});
  } catch(error) {
    signal.throwIfAborted();
    return Object.freeze({id:row.id,pin,found:null,location,status:"failed",message:(error as Error).message});
  }
}

/** 🎯️ Verifies one selected tool before returning a report. */
export async function verifyToolV1(row: ToolRowV1, context: ToolContextV1, signal: AbortSignal): Promise<ToolReportV1> {
  const report = finishToolProbeV1(row,await observeToolV1(row,context,signal),signal);
  return report.status === "ok" && row.complete !== undefined && report.location !== null ? completeToolV1(row, row.complete, report, context, signal) : report;
}

/** 🧩️ Requires an installed copy that matches its pin to hold what the row declares (programs that run, the components and targets of its manifest); an incomplete copy is reported missing and names what it lacks. */
export async function completeToolV1(row: ToolRowV1, spec: ToolCompleteSpecV1, report: ToolReportV1, context: ToolContextV1, signal: AbortSignal): Promise<ToolReportV1> {
  const location = report.location!, queries = toolchainQueriesV1(spec, report.pin);
  const ask = async (args: readonly string[]): Promise<ToolQueryResultV1> => {
    try {
      return {exit: 0, output: await context.capture(location, args, context.root, signal)};
    } catch (error) {
      signal.throwIfAborted();
      return {exit: 1, output: (error as Error).message};
    }
  };
  const programs: Record<string, ToolQueryResultV1> = {};
  for (const query of queries.programs) programs[query.program] = await ask(query.arguments);
  const results: ToolCompleteResultsV1 = {programs, components: await ask(queries.components), targets: await ask(queries.targets)};
  const pin = row.pin as Extract<ToolPinV1, {format: "regex"}>;
  let manifest = "";
  try {
    manifest = context.read(join(context.root, ...pin.file.split("/")));
  } catch {
    return report;
  }
  const missing = toolchainMissingV1(spec, manifest, results);
  return missing.length === 0 ? report : Object.freeze({...report, status: "missing" as const, message: toolSetupMessageV1("incomplete", {tool: row.id, pin: report.pin, missing: missing.join(", ")}, context.environment)});
}

/** ✅️ Verifies every row of a selection one after the other; a cancelled signal stops between tools. */
export async function verifyToolsV1(rows: readonly ToolRowV1[], context: ToolContextV1, signal: AbortSignal): Promise<readonly ToolReportV1[]> {
  const reports: ToolReportV1[] = [];
  for (const row of rows) reports.push(await verifyToolV1(row, context, signal));
  return Object.freeze(reports);
}

/** 🖨️ Renders the verification report as aligned lines in the resolved language, the verdict last. */
export function renderToolReportV1(reports: readonly ToolReportV1[], environment: Readonly<Record<string, string | undefined>> = process.env): readonly string[] {
  const lines = [toolSetupMessageV1("header", {}, environment)];
  for (const report of reports) lines.push([report.id.padEnd(14), report.pin.padEnd(21), (report.found ?? "-").padEnd(21), toolSetupMessageV1(report.status, {}, environment).padEnd(9), report.message ?? report.location ?? "-"].join(" "));
  const problems = reports.filter(report => report.status !== "ok").length;
  lines.push(problems === 0 ? toolSetupMessageV1("clean", {count: reports.length}, environment) : toolSetupMessageV1("drift", {count: problems, total: reports.length}, environment));
  return Object.freeze(lines);
}

/** ⚠️ Warns when the Bun that runs the tools is not the pinned one, which the verification of the provisioned copy cannot show. */
export function runtimeWarningV1(reports: readonly ToolReportV1[], running: string | undefined, environment: Readonly<Record<string, string | undefined>> = process.env): string | undefined {
  const bun = reports.find(report => report.id === "bun");
  return bun === undefined || running === undefined || toolVersionMatchesV1(running, bun.pin) ? undefined : toolSetupMessageV1("runtime", {found: running, pin: bun.pin}, environment);
}

/** 🏃️ Names the Bun that runs the tools, where it lives and the pinned one, so a report always says which runtime judged it. */
export function runningRuntimeLineV1(reports: readonly ToolReportV1[], running: string, executable: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  return toolSetupMessageV1("running", {found: running, path: executable, pin: reports.find(report => report.id === "bun")?.pin ?? "-"}, environment);
}

/** 🖥️ What setting up one tool needs from the machine: the provisioner of its kind, which tells the reporter the step it is in (`download`, `extract`, `verify`, `install`) and what it has handled. */
export type ToolProvisionerV1 = (row: ToolRowV1, pin: string, signal: AbortSignal, report: ToolStepReporterV1) => Promise<void>;

/** 🧾️ The receipts a setup keeps: the store, the fingerprint of the located copy of a tool (`undefined` when it cannot be read) and the clock. A tool whose receipt is current is not verified again, so a stopped stage resumes at the tool that did not finish. */
export type ToolSetupReceiptsV1 = Readonly<{store: ToolReceiptStoreV1; fingerprint: (row: ToolRowV1, location: string | null) => string | undefined; now: () => number}>;

/** ✅️ The receipt of a tool when it still vouches for the copy it names: same pin, same size and time of the file, not older than a day. A tool that must hold more than its own program (`complete`) has none. Never throws. */
export function currentToolReceiptV1(row: ToolRowV1, context: Pick<ToolContextV1, "root" | "read" | "resolvePackage" | "environment">, receipts: ToolSetupReceiptsV1): ToolReceiptV1 | undefined {
  if (row.complete !== undefined) return undefined;
  try {
    const receipt = receipts.store.read(row.id);
    return receipt !== undefined && toolReceiptCurrentV1(receipt, {id: row.id, pin: resolvePinV1(row, context), fingerprint: receipts.fingerprint(row, receipt.location), nowMs: receipts.now()}) ? receipt : undefined;
  } catch {
    return undefined;
  }
}

/** 🖊️ Leaves the receipt of a tool that was verified just now; a copy that cannot be read leaves none. Never throws. */
export function rememberToolV1(row: ToolRowV1, report: ToolReportV1, receipts: ToolSetupReceiptsV1): void {
  if (report.status !== "ok" || report.found === null) return;
  const fingerprint = receipts.fingerprint(row, report.location);
  if (fingerprint === undefined) return;
  try { receipts.store.write({version: 1, id: row.id, pin: report.pin, found: report.found, location: report.location, fingerprint, verifiedAtMs: receipts.now()}); } catch {}
}

/** 🎛️ What a setup adds to the table: the ports of the watched steps (clock, timer, line sink, disk measurement), the check of the volume before a tool is downloaded, the removal of abandoned download areas (before the first tool and after each provisioning), the ports of a retry after a stall and the receipts of the verified tools. */
export type ToolSetupOptionsV1 = Readonly<{steps?: ToolStepPortsV1; preflight?: (row: ToolRowV1) => void; cleanup?: (signal: AbortSignal) => Promise<unknown>; retry?: Parameters<typeof retryToolStepV1>[2]; receipts?: ToolSetupReceiptsV1}>;

/** ⛓️ Whether the pin of a row is written in a package of the installed dependencies and those are not installed yet. */
export function toolPinAwaitsDependenciesV1(row: ToolRowV1, context: Pick<ToolContextV1, "root" | "exists">): boolean {
  return row.pin.format === "rows" && row.pin.package !== undefined && !context.exists(join(context.root, "node_modules", row.pin.from ?? row.pin.package));
}

/** 📥️ Provisions every tool of a selection that does not match its pin, then verifies it again; a tool installed by the bootstrap script is reported, not installed, and a provisioned tool that still differs fails the whole setup. */
export async function setupToolsV1(rows: readonly ToolRowV1[], context: ToolContextV1, provision: ToolProvisionerV1, signal: AbortSignal, log: (line: string) => void, deadlineMilliseconds: number = document.provision.deadlineSeconds * 1000, options: ToolSetupOptionsV1 = {}): Promise<readonly ToolReportV1[]> {
  const reports: ToolReportV1[] = [];
  const verify = (row: ToolRowV1): Promise<ToolReportV1> => row.probe.mode === "hook" ? verifyToolV1(row, context, signal) : runToolStepV1({tool: row.id, step: "verify", signal}, stop => verifyToolV1(row, context, stop), options.steps);
  await options.cleanup?.(signal).catch(() => undefined);
  const receipts = options.receipts;
  const kept = (row: ToolRowV1): ToolReportV1 | undefined => {
    const receipt = receipts === undefined ? undefined : currentToolReceiptV1(row, context, receipts);
    if (receipt === undefined) return undefined;
    log(toolReceiptKeptLineV1(receipt, receipts!.now()));
    return Object.freeze({id: row.id, pin: receipt.pin, found: receipt.found, location: receipt.location, status: "ok" as const});
  };
  const remember = (row: ToolRowV1, report: ToolReportV1): void => { if (receipts !== undefined) rememberToolV1(row, report, receipts); };
  for (const row of rows) {
    signal.throwIfAborted();
    const settled = kept(row);
    if (settled !== undefined) {
      reports.push(settled);
      continue;
    }
    log(toolSetupMessageV1("verifying", {tool: row.id}, context.environment));
    const before = await verify(row);
    if (before.status === "ok") {
      log(toolSetupMessageV1("skipped", {tool: row.id, found: before.found ?? before.pin}, context.environment));
      remember(row, before);
      reports.push(before);
      continue;
    }
    if (before.status === "failed" && before.pin === "-") {
      if (!toolPinAwaitsDependenciesV1(row, context)) throw new Error(before.message);
      const pin = row.pin as Extract<ToolPinV1, {format: "rows"}>, message = toolSetupMessageV1("postponed", {tool: row.id, package: pin.from ?? pin.package ?? row.id}, context.environment);
      log(message);
      reports.push(Object.freeze({...before, status: "deferred" as const, message}));
      continue;
    }
    if (row.setup.kind === "bootstrap") {
      log(toolSetupMessageV1("manual", {tool: row.id, pin: before.pin}, context.environment));
      for (const line of toolSetupRefusalLinesV1([before])) log(line);
      reports.push(before);
      continue;
    }
    options.preflight?.(row);
    log(toolSetupMessageV1("step", {tool: row.id, pin: before.pin}, context.environment));
    try {
      await retryToolStepV1({tool: row.id, attempts: toolStepAttemptsV1(row.setup.kind), signal}, async () => {
        const bounded = AbortSignal.any([signal, AbortSignal.timeout(deadlineMilliseconds)]);
        try {
          await runToolStepV1({tool: row.id, step: "install", signal: bounded}, (stop, report) => provision(row, before.pin, stop, report), options.steps);
        } catch (error) {
          signal.throwIfAborted();
          if (!bounded.aborted || error instanceof ToolStepStalledV1) throw error;
          throw new Error(toolSetupMessageV1("deadline", {tool: row.id, pin: before.pin, seconds: Math.round(deadlineMilliseconds / 1000)}, context.environment), {cause: error});
        }
      }, options.retry);
    } finally {
      await options.cleanup?.(signal).catch(() => undefined);
    }
    const after = await verify(row);
    if (after.status !== "ok") throw new Error(toolSetupMessageV1("mismatch", {tool: row.id, found: after.found ?? "-", pin: after.pin}, context.environment) + (after.message === undefined ? "" : toolSetupMessageV1("mismatchReason", {message: after.message}, context.environment)));
    log(toolSetupMessageV1("done", {tool: row.id, found: after.found ?? after.pin}, context.environment));
    remember(row, after);
    reports.push(after);
  }
  return Object.freeze(reports);
}

/** 🧊️ Reads the closed readiness warm scope; an absent scope keeps manual setup warm. */
export function toolWarmScopeV1(environment:Readonly<Record<string,string|undefined>>):"all"|"required"{const policy=schema.definitions.WarmScope.const,value=environment[policy.environment];if(value===undefined)return "all";if(value===policy.required)return "required";throw refuseBuildV1("invalid","tool-setup.closed-tool-setup-warm-scope-required");}

/** 🪜️ Selects required steps for cold readiness and every step for manual setup. */
export function toolWarmStepsForScopeV1(steps:readonly ToolStepV1[],scope:"all"|"required"):readonly ToolStepV1[]{return scope==="all"?steps:steps.filter(step=>!step.optional);}

/** 🪜️ The steps of the table that apply to a platform, in table order. */
export function toolStepsV1(platform: NodeJS.Platform): readonly ToolStepV1[] {
  return document.steps.filter(step => (step.platforms as readonly string[]).includes(platform));
}

/** 🔥️ What preparing one step needs from the machine: the preparer of its kind, which may take as long as the step allows. */
export type ToolStepRunnerV1 = (step: ToolStepV1, signal: AbortSignal) => Promise<void>;

/** 🌡️ Prepares the steps one after the other and says so in the resolved language; a cancelled signal stops between steps and inside a step, an optional step that fails is reported and the setup goes on, a required one fails the setup. */
export async function warmToolStepsV1(steps: readonly ToolStepV1[], run: ToolStepRunnerV1, signal: AbortSignal, log: (line: string) => void, environment: Readonly<Record<string, string | undefined>> = process.env): Promise<readonly Readonly<{id: string; status: "ready" | "failed"; message?: string}>[]> {
  const results: Readonly<{id: string; status: "ready" | "failed"; message?: string}>[] = [];
  for (const step of steps) {
    signal.throwIfAborted();
    log(toolSetupMessageV1("warm", {step: step.id, summary: toolStepSummaryV1(step, environment)}, environment));
    try {
      await run(step, AbortSignal.any([signal, AbortSignal.timeout(step.timeoutSeconds * 1000)]));
      log(toolSetupMessageV1("warmed", {step: step.id}, environment));
      results.push(Object.freeze({id: step.id, status: "ready" as const}));
    } catch (error) {
      signal.throwIfAborted();
      if (!step.optional) throw error;
      const message = toolSetupMessageV1("warmFailed", {step: step.id, reason: String((error as Error)?.message ?? error).split("\n")[0]!.slice(0, 300)}, environment);
      log(message);
      results.push(Object.freeze({id: step.id, status: "failed" as const, message}));
    }
  }
  return Object.freeze(results);
}

/** 🏷️ The summary of a step in the resolved language, or in every language when none resolves. */
export function toolStepSummaryV1(step: ToolStepV1, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  try {
    return step.summary[resolveLanguageV1(document.messages.languages, [], environment, () => []).language as "en" | "de"];
  } catch {
    return document.messages.languages.map(language => step.summary[language as "en" | "de"]).join(" / ");
  }
}

/** 🏠️ The default home directory of a context. */
export const toolHomeV1 = (): string => homedir();
