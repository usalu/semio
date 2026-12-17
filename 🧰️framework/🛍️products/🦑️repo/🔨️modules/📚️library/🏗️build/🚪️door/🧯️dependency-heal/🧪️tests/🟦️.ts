import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readlinkSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { compileJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { dependencyHealContractV1, dependencyHealPlanV1, healDependencyTreeV1, inspectDependencyTreeV1 } from "../🟨️.mjs";
import { dependencyHealArgumentsV1, dependencyHealTextV1, registerDependencyHealResolverV1 } from "../🩹️repair/🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const kind = process.platform === "win32" ? "junction" : "dir";
const stampFile = [".cache", "b", "c", "dependency-stamp.v1.json"];
const python = process.platform === "win32" ? "python" : "python3";
const oracle = join(import.meta.dir, "🐍️.py"), contractPath = join(import.meta.dir, "..", "🔣️.json");

/** 🧪️ Builds a temp worktree whose scopes link into the local link root, then removes or damages the link targets as each scope's tree says. */
function worktree(trees: Readonly<Record<string, string>>): string {
  const root = mkdtempSync(join(tmpdir(), "heal-"));
  mkdirSync(join(root, ".cache", "b", "c"), { recursive: true });
  writeFileSync(join(root, ...stampFile), "{}\n");
  for (const scope of fixture.scopes) {
    const directory = join(root, scope.directory), tree = trees[scope.directory]!, image = join(root, ".cache", "b", "d", "m", "j", scope.hash), members = scope.manifest.workspaces;
    mkdirSync(directory, { recursive: true });
    writeFileSync(join(directory, "package.json"), JSON.stringify(scope.manifest));
    writeFileSync(join(directory, "bun.lock"), fixture.lock);
    for (const member of members) mkdirSync(join(directory, member), { recursive: true });
    if (tree === "cold") continue;
    [".", ...members].forEach((member, index) => {
      const link = join(directory, member === "." ? "" : member, "node_modules"), exists = tree !== "vanished" && !(tree === "foreign" && member !== "."), aim = tree === "foreign" && member !== "." ? join(root, "outside", member) : join(image, ...(member === "." ? ["node_modules"] : ["w", String(index - 1), "node_modules"]));
      if (exists) mkdirSync(aim, { recursive: true });
      symlinkSync(aim, link, kind);
    });
    if (scope.directory === "." && (tree === "intact" || tree === "drifted")) for (const [name, version] of Object.entries(fixture.locked)) install(directory, name, tree === "drifted" && name === "typescript" ? "1.0.0" : version);
  }
  return root;
}
const install = (directory: string, name: string, version: string): void => { const path = join(directory, "node_modules", name, "package.json"); mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, JSON.stringify({ name, version })); };

test("the contract matches its schema and every message exists in English and German", () => {
  expect(compileJsonSchemaSubset(schema, schema).validate(dependencyHealContractV1)).toEqual([]);
  expect(Object.values(dependencyHealContractV1.messages).every((row) => Object.keys(row as object).sort().join() === "de,en")).toBe(true);
  expect(dependencyHealTextV1({ LANG: "de_CH.UTF-8" }, "waiting")).toBe(dependencyHealContractV1.messages.waiting.de);
  expect(dependencyHealTextV1({ SEMIO_LANGUAGE: "en", LANG: "de" }, "waiting")).toBe(dependencyHealContractV1.messages.waiting.en);
  expect(dependencyHealTextV1({}, "waiting")).toBe(`${dependencyHealContractV1.messages.waiting.en} / ${dependencyHealContractV1.messages.waiting.de}`);
});

test("the install arguments are the lifecycle and backend policy of the bun manager without the lockfile freeze", () => {
  const args = dependencyHealArgumentsV1({}, "darwin");
  expect(args[0]).toBe("install");
  expect(args).not.toContain("--frozen-lockfile");
  expect(args).toContain("--ignore-scripts");
  expect(args).toContain("--backend=clonefile");
  expect(dependencyHealArgumentsV1({}, "linux")).toContain("--backend=copyfile");
  expect(args).not.toContain("--cache-dir");
  expect(dependencyHealArgumentsV1({ BUN_INSTALL_CACHE_DIR: "/c" }, "linux").slice(-2)).toEqual(["--cache-dir", "/c"]);
});

for (const row of fixture.scenarios) test(`self-heal scenario ${row.id}: our decisions equal the independent Python oracle and only the key packages are bootstrapped outside every storage partition`, async () => {
  const root = worktree(row.trees), calls: { cwd: string; args: string[] }[] = [], said: string[] = [];
  try {
    const seen = inspectDependencyTreeV1(root), plan = dependencyHealPlanV1(seen);
    expect(seen.status).toBe(row.status);
    expect(seen.targets.length).toBe(row.targets);
    expect(seen.foreign.length).toBe(row.foreign);
    expect(plan).toEqual(row.plan);
    const judged = spawnSync(python, ["-I", oracle, root, contractPath], { encoding: "utf8" });
    expect(judged.status, judged.stderr).toBe(0);
    expect(JSON.parse(judged.stdout)).toEqual({ status: seen.status, targets: seen.targets.length, foreign: seen.foreign.length, packages: Object.fromEntries(seen.packages.map((entry) => [entry.name, entry.state])), plan });
    const link = join(root, "node_modules"), linked = existsSync(link) || (() => { try { return readlinkSync(link); } catch { return undefined; } })() !== undefined, aim = linked ? readlinkSync(link) : undefined;
    const result = await healDependencyTreeV1(root, { environment: { LANG: "en" }, write: (line) => said.push(line), run: async (_command, args, cwd) => { calls.push({ cwd, args: [...args] }); for (const [name, version] of Object.entries(fixture.locked)) install(cwd, name, version); } });
    expect(result.status).toBe(row.result);
    expect(calls.length).toBe(row.plan.length > 0 ? 1 : 0);
    for (const call of calls) {
      for (const flag of fixture.install) expect(call.args).toContain(flag);
      expect(call.cwd.startsWith(join(root, ...dependencyHealContractV1.bootstrap.directory))).toBe(true);
      expect(Object.keys(JSON.parse(readFileSync(join(call.cwd, "package.json"), "utf8")).dependencies).sort()).toEqual(Object.keys(fixture.locked).sort());
      expect(result.directory).toBe(call.cwd);
    }
    expect(linked ? readlinkSync(link) : undefined).toBe(aim);
    expect(existsSync(join(root, ...stampFile))).toBe(row.plan.length === 0);
    if (row.trees["."] === "vanished") expect(existsSync(join(root, ".cache", "b", "d", "m", "j", fixture.scopes[0]!.hash))).toBe(false);
    if (row.plan.length > 0) expect(said.length).toBeGreaterThan(1);
    if (row.result === "deferred") expect(inspectDependencyTreeV1(root).status).toBe("damaged");
    if (row.id === "foreign-link") expect(existsSync(join(root, "outside"))).toBe(false);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("a failed install is reported and a cancelled install ends with the cancelled code", async () => {
  const root = worktree({ ".": "vanished", extra: "vanished" });
  try {
    await expect(healDependencyTreeV1(root, { environment: { LANG: "en" }, write: () => {}, run: async () => { throw new Error("boom"); } })).rejects.toThrow("boom");
    const control = new AbortController();
    const pending = healDependencyTreeV1(root, { environment: { LANG: "en" }, write: () => {}, signal: control.signal, run: (_c, _a, _d, _e, _w, signal) => new Promise((_, reject) => signal.addEventListener("abort", () => reject(Object.assign(new Error("x"), { code: "cancelled" })))) });
    setTimeout(() => control.abort(), 20);
    await expect(pending).rejects.toMatchObject({ code: "cancelled" });
    expect(existsSync(join(root, ".cache", "b", "c", dependencyHealContractV1.lock.name))).toBe(false);
    expect(existsSync(join(root, ".cache", "b", "d"))).toBe(false);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("an install that leaves the key packages missing is refused as incomplete", async () => {
  const root = worktree({ ".": "vanished", extra: "vanished" });
  try { await expect(healDependencyTreeV1(root, { environment: { LANG: "en" }, write: () => {}, run: async () => {} })).rejects.toThrow(dependencyHealContractV1.messages.incomplete.en.split("{")[0]!); }
  finally { rmSync(root, { recursive: true, force: true }); }
});

test("the bypass variable leaves a damaged tree alone", async () => {
  const root = worktree({ ".": "vanished", extra: "vanished" });
  try { expect((await healDependencyTreeV1(root, { environment: { [dependencyHealContractV1.bypassVariable]: dependencyHealContractV1.bypassValue }, run: async () => { throw new Error("no"); } })).status).toBe("bypassed"); }
  finally { rmSync(root, { recursive: true, force: true }); }
});

test("the repair never touches a storage partition: it imports no storage owner and creates no link target", () => {
  const source = readFileSync(join(import.meta.dir, "..", "🩹️repair", "🟨️.mjs"), "utf8");
  expect(source).not.toContain("openRepositoryCachePartitionV1");
  expect(source).not.toContain("mkdirSync(row.target");
});

test("the resolver maps exactly the key packages to the bootstrap directory and nothing else", () => {
  const directory = mkdtempSync(join(tmpdir(), "heal-resolve-")), filters: RegExp[] = [], mapped: string[] = [];
  try {
    for (const [name, version] of Object.entries(fixture.locked)) { install(directory, name, version); writeFileSync(join(directory, "node_modules", name, "package.json"), JSON.stringify({ name, version, main: "index.js" })); writeFileSync(join(directory, "node_modules", name, "index.js"), ""); }
    writeFileSync(join(directory, "package.json"), "{}");
    const pattern = registerDependencyHealResolverV1(directory, Object.keys(fixture.locked), { plugin: (row: { setup: (build: { onResolve: (options: { filter: RegExp }, run: (args: { path: string }) => { path: string }) => void }) => void }) => row.setup({ onResolve: (options, run) => { filters.push(options.filter); mapped.push(run({ path: "typescript" }).path); } }) });
    expect(filters).toEqual([pattern]);
    expect(mapped[0]!.startsWith(directory) || mapped[0]!.includes("heal-resolve-")).toBe(true);
    expect(["typescript", "typescript/lib/x.js", "@iarna/toml"].every((specifier) => pattern.test(specifier))).toBe(true);
    expect(["typescript-eslint", "react", "@iarna/other"].some((specifier) => pattern.test(specifier))).toBe(false);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
