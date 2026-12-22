import {spawnSync} from "node:child_process";
import {existsSync} from "node:fs";
import {isAbsolute} from "node:path";
import {noticeLanguagesV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {provisionedPythonV1} from "../../../🏗️build/🧰️toolchains/🟦️.ts";
import {toolRootV1} from "../../../🧰️tools/🔎️resolve/🟦️.ts";
import protocol from "./🔣️.json" with {type: "json"};

/** 🔌️ What probing an interpreter touches, replaceable so every host and every failure is testable on any host. */
export type TestPythonPortV1 = Readonly<{run(command: string, args: readonly string[]): Readonly<{status: number | null; stdout: string}>; exists(path: string): boolean}>;

/** 🐍️ The answer: the interpreter that passed, or `null` with the reason (in both languages) and what was tried. */
export type TestPythonOutcomeV1 = Readonly<{path: string | null; tried: readonly string[]; problem: Readonly<{en: string; de: string}> | null}>;

/** 📌️ The packages the test oracles import, with the exact versions the repository lock pins. */
export const TEST_PYTHON_PACKAGES_V1: Readonly<Record<string, string>> = protocol.packages;

const text = (language: "en" | "de", key: keyof typeof protocol.messages, values: Readonly<Record<string, string>> = {}): string =>
  (protocol.messages[key] as Readonly<Record<string, string>>)[language]!.replace(/\{(\w+)\}/gu, (_, name: string) => values[name] ?? "");

const systemPort: TestPythonPortV1 = Object.freeze({
  run: (command, args) => {const done = spawnSync(command, [...args], {encoding: "utf8", timeout: protocol.probe.timeoutMilliseconds, windowsHide: true}); return {status: done.status, stdout: done.stdout ?? ""};},
  exists: path => existsSync(path),
});

/** 🔬️ Asks one interpreter for its Python version and the version of every pinned package, and names the first thing that is wrong in both languages; `null` when it is the interpreter of the lock. */
export function probeTestPythonV1(path: string, port: TestPythonPortV1 = systemPort): Readonly<{en: string; de: string}> | null {
  const say = (key: keyof typeof protocol.messages, values: Readonly<Record<string, string>>) => Object.freeze({en: text("en", key, values), de: text("de", key, values)});
  const done = port.run(path, ["-I", "-c", protocol.probe.code, ...Object.keys(protocol.packages)]);
  if (done.status !== 0) return say("start", {path});
  const found = new Map(done.stdout.split("\n").map(line => line.trim().split(" ")).filter(parts => parts.length === 2).map(parts => [parts[0]!, parts[1]!] as const));
  if (!/^3\./u.test(found.get("python") ?? "")) return say("major", {path});
  for (const [name, pinned] of Object.entries(protocol.packages)) {
    const version = found.get(name);
    if (version === undefined || version === "-") return say("package-missing", {path, package: name});
    if (version !== pinned) return say("package-differs", {path, package: name, found: version, pinned});
  }
  return null;
}

/** 🧭️ The one test Python of this checkout: the binding the runner hands over (`SEMIO_TEST_PYTHON_BINARY`), else the synchronized environment of the lock (`SEMIO_PYTHON`, then the one `repo dependencies sync --all` provisions for the checkout `root`, never a parent folder of it); each is probed for the pinned packages and the first that passes wins. No other interpreter is ever looked for: not the `PATH`, not a launcher, not a bare managed interpreter, so an oracle never runs on a Python that merely happens to be there. */
export function resolveTestPythonV1(root: string = toolRootV1(import.meta.dirname), environment: Readonly<Record<string, string | undefined>> = process.env, port: TestPythonPortV1 = systemPort, provisioned: (root: string) => string | null = checkout => provisionedPythonV1(checkout, "workspace", false)): TestPythonOutcomeV1 {
  const declared = [environment[protocol.variables.binding], environment[protocol.variables.synchronized], provisioned(root) ?? undefined].filter((path): path is string => path !== undefined && path !== "" && isAbsolute(path));
  const tried: string[] = [];
  let problem: Readonly<{en: string; de: string}> | null = null;
  for (const path of [...new Set(declared)]) {
    tried.push(path);
    if (!port.exists(path)) {problem = Object.freeze({en: text("en", "start", {path}), de: text("de", "start", {path})}); continue;}
    problem = probeTestPythonV1(path, port);
    if (problem === null) return Object.freeze({path, tried, problem: null});
  }
  return Object.freeze({path: null, tried, problem: problem ?? Object.freeze({en: text("en", "none"), de: text("de", "none")})});
}

/** 🗣️ The refusal in the language the language protocol chooses, one line per declared language when it chooses none. */
export function describeTestPythonV1(outcome: TestPythonOutcomeV1, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  return noticeLanguagesV1(protocol.languages as readonly ("en" | "de")[], environment).map(language => text(language, "unusable", {problem: outcome.problem?.[language] ?? "", tried: outcome.tried.join(", ") || "-"})).join("\n");
}
