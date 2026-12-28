import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {spawn, spawnSync} from "node:child_process";
import {existsSync, mkdirSync, realpathSync, mkdtempSync, rmSync, statSync, utimesSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {clearV1, planClearV1, readFleetStorageDetailV1, readFleetStorageV1, readPluginStorageV1, readStorageV1, storageCategoriesV1, storagePolicyV1, storageTargetsV1} from "./🟨️.mjs";
import fixture from "./🧪️storage.json";
import schema from "./🧬️storage.json";

const ajv = new Ajv2020({allErrors: true}).addSchema(schema, "storage");
const check = (name: string) => ajv.getSchema(`storage#/$defs/${name}`)!;
const POLICY = ["🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "⚡️caching", "💾️storage", "🔒️enforcement", "📦️budget"];
const day = 86_400_000;

const workspace = () => {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "storage-"));
  const worktree = join(root, "worktree"), mesh = join(root, "mesh"), entry = join(root, "entry"), home = join(root, "home");
  for (const folder of [worktree, mesh, entry, home]) mkdirSync(folder, {recursive: true});
  writeFileSync(join(entry, "entry.json"), JSON.stringify({worktree}));
  const policy = join(worktree, ...POLICY);
  mkdirSync(policy, {recursive: true});
  writeFileSync(join(policy, "🔣️policy.json"), JSON.stringify({partitions: {dependencies: {directory: ".cache/b/d", capacityBytes: 34359738368}, rust: {directory: ".cache/b/r"}, control: {directory: ".cache/b/c"}}}));
  const environment = {...process.env, HOME: home, SEMIO_FLEET_MESH_DIR: mesh, SEMIO_FLEET_ENTRY_DIR: entry};
  return {root, worktree, mesh, environment, dispose: () => rmSync(root, {force: true, recursive: true})};
};
const old = (file: string, ageMs = 3 * day) => utimesSync(file, new Date(Date.now() - ageMs), new Date(Date.now() - ageMs));
const blocks = (file: string) => statSync(file).blocks * 512;

test("the snapshot fixture and the closed target catalogue validate against the schema", () => {
  expect(check("storage")(fixture.snapshot)).toBe(true);
  expect(storagePolicyV1.unusedDays).toBe(14);
  expect(fixture.snapshot.plugins.every(row => check("plugin")(row))).toBe(true);
  const {categories, totalBytes, cacheBytes, sourceBytes, stateBytes} = fixture.snapshot;
  expect(categories.reduce((sum, row) => sum + row.bytes, 0)).toBe(totalBytes);
  for (const [kind, bytes] of [["cache", cacheBytes], ["source", sourceBytes], ["state", stateBytes]] as const) {
    expect(categories.filter(row => row.kind === kind).reduce((sum, row) => sum + row.bytes, 0)).toBe(bytes);
  }
  expect(storageTargetsV1.every(row => check("target")(row))).toBe(true);
  expect(storageTargetsV1.map(row => row.id)).toEqual(["run-logs", "entry-code", "rebuildable-caches", "build-views", "retained-births", "build-images", "worktree-cache", "build-outputs", "plugin-outputs", "dependency-generations", "repository-caches"]);
  const clearable = Object.values(storageCategoriesV1).map(row => row.clearable).filter(id => id !== null);
  expect(clearable.every(id => storageTargetsV1.some(row => row.id === id))).toBe(true);
});

test("the census folds into cache, source and state without counting a nested category twice", async () => {
  const space = workspace();
  try {
    writeFileSync(join(space.mesh, "disk.json"), JSON.stringify({atMs: fixture.snapshot.observedAtMs, categories: fixture.census}));
    mkdirSync(join(space.worktree, ".cache", "b", "d"), {recursive: true});
    writeFileSync(join(space.worktree, ".cache", "b", "d", "file.bin"), Buffer.alloc(8192));
    const read = await readStorageV1({worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, nowMs: fixture.snapshot.observedAtMs});
    expect(check("storage")(read)).toBe(true);
    expect(read.plugins).toEqual([]);
    for (const key of ["cacheBytes", "stateBytes", "sourceBytes", "totalBytes", "partial"] as const) expect(read[key]).toBe(fixture.expected[key]);
    expect(Object.fromEntries(read.categories.map(row => [row.id, row.bytes]))).toEqual(fixture.expected.categories);
    expect(read.categories.find(row => row.id === "run-logs")!.clearable).toBe("run-logs");
    expect(read.partitions.map(row => row.id)).toEqual(["dependencies", "rust"]);
    expect(read.partitions[0]).toMatchObject({path: ".cache/b/d", limitBytes: 34359738368});
    expect(read.partitions[0].bytes).toBeGreaterThanOrEqual(8192);
    expect(read.partitions[1].limitBytes).toBe(null);
    const stopped = new AbortController();
    stopped.abort();
    expect((await readStorageV1({worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, nowMs: fixture.snapshot.observedAtMs, signal: stopped.signal})).partial).toBe(true);
  } finally { space.dispose(); }
});

test("the fleet projection reproduces the published partitions of every origin", () => {
  const root = mkdtempSync(join(tmpdir(), "storage-fleet-"));
  try {
    for (const [origin, file] of Object.entries(fixture.fleet.origins)) {
      mkdirSync(join(root, "v1", "origins", origin), {recursive: true});
      writeFileSync(join(root, "v1", "origins", origin, "partitions.json"), JSON.stringify(file));
    }
    mkdirSync(join(root, "v1", "origins", "g1-empty"), {recursive: true});
    const fleet = readFleetStorageV1({storeRoot: root, nowMs: 1797510000000});
    expect(fleet).toEqual(fixture.fleet.expected);
    expect(check("fleet")(fleet)).toBe(true);
    const detail = readFleetStorageDetailV1({storeRoot: root, nowMs: 1797510000000}).machines["g1-a1"];
    expect(detail.storage).toMatchObject(fixture.fleet.detail["g1-a1"]);
    expect(detail.ageMs).toBe(1000000);
    expect(readFleetStorageDetailV1({storeRoot: root}).machines["g1-a2"].partial).toBe(true);
    expect(readFleetStorageV1({storeRoot: join(root, "missing")})).toEqual({machines: {}});
  } finally { rmSync(root, {force: true, recursive: true}); }
});

test("the plan names what the real collector then frees: aged run logs go, young ones stay", async () => {
  const space = workspace();
  try {
    const runs = join(space.worktree, ".cache", "f", "runs");
    mkdirSync(runs, {recursive: true});
    const aged = join(runs, "aged.log"), young = join(runs, "young.log");
    writeFileSync(aged, Buffer.alloc(2_000_000, 1));
    writeFileSync(young, Buffer.alloc(1_000_000, 1));
    old(aged);
    const context = {worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment};
    const plan = await planClearV1("run-logs", context);
    expect(check("plan")(plan)).toBe(true);
    expect(plan.bytes).toBe(blocks(aged));
    expect(existsSync(aged)).toBe(true);
    const messages: unknown[] = [];
    const result = await clearV1("run-logs", {...context, progress: message => messages.push(message)});
    expect(check("clear")(result)).toBe(true);
    expect(result.cancelled).toBe(false);
    expect(result.freedBytes).toBe(plan.bytes);
    expect(existsSync(aged)).toBe(false);
    expect(existsSync(young)).toBe(true);
    expect(messages.length).toBeGreaterThan(0);
    await expect(planClearV1("unknown", context)).rejects.toThrow();
  } finally { space.dispose(); }
});

test("a cancelled clear never starts and a cancelled repo cache gc ends its process", async () => {
  const space = workspace();
  try {
    const script = join(space.root, "fake-repo.mjs");
    writeFileSync(script, "setInterval(()=>console.log('Removed 1 entries, 1.0 MiB'),40);");
    const early = new AbortController();
    early.abort();
    expect(await clearV1("run-logs", {worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, signal: early.signal})).toMatchObject({freedBytes: 0, cancelled: true});
    const controller = new AbortController(), started = Date.now();
    const result = await clearV1("repository-caches", {worktree: space.worktree, environment: space.environment, repo: [process.execPath, script], signal: controller.signal, progress: () => controller.abort()});
    expect(result.cancelled).toBe(true);
    expect(Date.now() - started).toBeLessThan(10_000);
    const gc = await planClearV1("dependency-generations", {worktree: space.worktree, environment: space.environment});
    expect(gc.bytes).toBe(0);
  } finally { space.dispose(); }
});

test("dependency generation clear delegates to the disk recovery writer's scoped repo command", async () => {
  const space = workspace();
  try {
    const row = fixture.dependencyClear;
    const script = join(space.root, "fake-repo.mjs");
    const policy = fileURLToPath(new URL("../../../📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json", import.meta.url));
    writeFileSync(script, [
      'import assert from "node:assert/strict";',
      'import {readFileSync} from "node:fs";',
      'const [policy, target, result, ...received] = process.argv.slice(2);',
      'const writers = JSON.parse(readFileSync(policy, "utf8")).definitions.Writers.const;',
      'const writer = writers.find(row => row.id === target);',
      'assert.deepEqual(received, ["--language=en", ...writer.command.split(" ").slice(1)]);',
      'console.log(JSON.stringify(received));',
      'console.log(result);',
    ].join("\n"));
    const result = await clearV1(row.target, {
      worktree: space.worktree,
      environment: space.environment,
      repo: [process.execPath, script, policy, row.target, row.output],
    });
    expect(result).toMatchObject({target: row.target, exitCode: 0, freedBytes: row.freedBytes, cancelled: false});
    expect(result.log.map(line => line.en)).toContain(JSON.stringify(row.arguments));
  } finally { space.dispose(); }
});

test("a build output that a process holds open is kept while its unheld sibling is removed", async () => {
  const space = workspace();
  const git = (...args: string[]) => spawnSync("git", args, {cwd: space.worktree, encoding: "utf8"});
  const holder = spawn(process.execPath, ["-e", "const fs=require('node:fs');fs.openSync(process.argv[1],'r');console.log('open');setInterval(()=>{},1000)", join(space.worktree, "held", "dist", "held.bin")], {stdio: ["ignore", "pipe", "ignore"]});
  try {
    git("init", "-q");
    writeFileSync(join(space.worktree, ".gitignore"), "dist/\n");
    for (const name of ["held", "free"]) {
      mkdirSync(join(space.worktree, name, "dist"), {recursive: true});
      const file = join(space.worktree, name, "dist", `${name}.bin`);
      writeFileSync(file, Buffer.alloc(1_000_000, 2));
      old(file, 3 * day);
      old(join(space.worktree, name, "dist"), 3 * day);
    }
    holder.kill();
    const open = spawn(process.execPath, ["-e", "const fs=require('node:fs');fs.openSync(process.argv[1],'r');console.log('open');setInterval(()=>{},1000)", join(space.worktree, "held", "dist", "held.bin")], {stdio: ["ignore", "pipe", "ignore"]});
    await new Promise(done => open.stdout.once("data", done));
    try {
      const context = {worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment};
      const plan = await planClearV1("build-outputs", context);
      expect(plan.exact).toBe(true);
      const result = await clearV1("build-outputs", context);
      expect(existsSync(join(space.worktree, "held", "dist", "held.bin"))).toBe(true);
      expect(existsSync(join(space.worktree, "free", "dist"))).toBe(false);
      expect(result.freedBytes).toBeGreaterThan(0);
    } finally { open.kill(); }
  } finally { holder.kill(); space.dispose(); }
});

const pluginWorkspace = () => {
  const space = workspace(), plugins = join(space.worktree, "✏️s", "🔌️plugins");
  spawnSync("git", ["init", "-q"], {cwd: space.worktree});
  writeFileSync(join(space.worktree, ".gitignore"), "dist/\nnode_modules/\n");
  const make = (id: string, ageMs: number, dependencies: Record<string, string>) => {
    mkdirSync(join(plugins, id, "dist"), {recursive: true});
    writeFileSync(join(plugins, id, "package.json"), JSON.stringify({name: id, dependencies}));
    const file = join(plugins, id, "dist", "out.bin");
    writeFileSync(file, Buffer.alloc(1_000_000, 3));
    old(file, ageMs);
    old(join(plugins, id, "dist"), ageMs);
    return file;
  };
  mkdirSync(join(space.worktree, "node_modules", "only-old"), {recursive: true});
  writeFileSync(join(space.worktree, "node_modules", "only-old", "index.js"), Buffer.alloc(300_000, 4));
  mkdirSync(join(space.worktree, "node_modules", "shared"), {recursive: true});
  writeFileSync(join(space.worktree, "node_modules", "shared", "index.js"), Buffer.alloc(50_000, 4));
  const files = {old: make("old", 40 * day, {"only-old": "1.0.0", shared: "1.0.0", "@semio-tech/x": "workspace:*"}), recent: make("recent", 2 * day, {shared: "1.0.0"}), busy: make("busy", 40 * day, {shared: "1.0.0"})};
  return {...space, plugins, files, context: {worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment}};
};
const holdOpen = async (file: string) => {
  const child = spawn(process.execPath, ["-e", "const fs=require('node:fs');fs.openSync(process.argv[1],'r');console.log('open');setInterval(()=>{},1000)", file], {stdio: ["ignore", "pipe", "ignore"]});
  await new Promise(done => child.stdout.once("data", done));
  return child;
};

test("the plugin list sizes the rebuildable caches, the exclusive packages, the last use and the held and unused flags", async () => {
  const space = pluginWorkspace();
  const holder = await holdOpen(space.files.busy);
  try {
    const read = await readPluginStorageV1({...space.context, budgetMs: 30000});
    expect(read.plugins.every(row => check("plugin")(row))).toBe(true);
    const by = Object.fromEntries(read.plugins.map(row => [row.id, row]));
    expect(Object.keys(by).sort()).toEqual(["busy", "old", "recent"]);
    expect(by.old.bytes).toBe(blocks(space.files.old));
    expect(by.old).toMatchObject({unused: true, held: false});
    expect(by.recent).toMatchObject({unused: false, held: false});
    expect(by.busy).toMatchObject({unused: true, held: true});
    expect(by.old.exclusiveDependencyBytes).toBeGreaterThanOrEqual(300_000);
    expect(by.recent.exclusiveDependencyBytes).toBe(0);
    expect(Math.abs(by.recent.lastUsedMs! - (Date.now() - 2 * day))).toBeLessThan(60_000);
    expect(existsSync(join(space.mesh, "plugins.json"))).toBe(true);
    const full = await readStorageV1({...space.context, budgetMs: 30000});
    expect(check("storage")(full)).toBe(true);
    expect(full.plugins.map(row => row.id).sort()).toEqual(["busy", "old", "recent"]);
  } finally { holder.kill(); space.dispose(); }
});

test("plugin outputs are planned and cleared per scope or for the unused plugins only, and a held output stays", async () => {
  const space = pluginWorkspace();
  const holder = await holdOpen(space.files.busy);
  try {
    const dist = (id: string) => join(space.plugins, id, "dist");
    const recent = await planClearV1("plugin-outputs", {...space.context, scope: "recent"});
    expect(check("plan")(recent)).toBe(true);
    expect(recent).toMatchObject({scope: "recent", scopes: ["recent"], exact: true});
    expect(recent.bytes).toBe(blocks(space.files.recent));
    const unused = await planClearV1("plugin-outputs", space.context);
    expect([...unused.scopes!].sort()).toEqual(["busy", "old"]);
    expect(unused.bytes).toBe(blocks(space.files.old));
    expect(existsSync(dist("old"))).toBe(true);
    await expect(planClearV1("plugin-outputs", {...space.context, scope: "missing"})).rejects.toThrow();
    const stopped = new AbortController();
    stopped.abort();
    expect(await clearV1("plugin-outputs", {...space.context, scope: "recent", signal: stopped.signal})).toMatchObject({freedBytes: 0, cancelled: true});
    expect(existsSync(dist("recent"))).toBe(true);
    const messages: unknown[] = [];
    const scoped = await clearV1("plugin-outputs", {...space.context, scope: "recent", progress: message => messages.push(message)});
    expect(check("clear")(scoped)).toBe(true);
    expect(scoped.freedBytes).toBe(recent.bytes);
    expect(existsSync(dist("recent"))).toBe(false);
    expect(existsSync(dist("old"))).toBe(true);
    expect(messages.length).toBeGreaterThan(1);
    const swept = await clearV1("plugin-outputs", space.context);
    expect(swept.freedBytes).toBe(unused.bytes);
    expect(existsSync(dist("old"))).toBe(false);
    expect(existsSync(space.files.busy)).toBe(true);
  } finally { holder.kill(); space.dispose(); }
});

test("freedBytes counts only what this clear removed, a plan past its budget says partial, and the volume change is reported apart", async () => {
  const space = workspace();
  try {
    const runs = join(space.worktree, ".cache", "f", "runs");
    mkdirSync(runs, {recursive: true});
    const aged = join(runs, "aged.log");
    writeFileSync(aged, Buffer.alloc(1_000_000, 1));
    old(aged);
    const context = {worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment};
    const expected = blocks(aged);
    const short = await planClearV1("run-logs", {...context, budgetMs: 0});
    expect(short).toMatchObject({partial: true, exact: false});
    expect(check("plan")(short)).toBe(true);
    const full = await planClearV1("run-logs", context);
    expect(full).toMatchObject({partial: false, exact: true, bytes: expected});
    let decoy = false;
    const result = await clearV1("run-logs", {...context, progress: () => {
      if (!decoy) { decoy = true; writeFileSync(join(space.root, "decoy.bin"), Buffer.alloc(40_000_000, 9)); }
    }});
    expect(result.freedBytes).toBe(expected);
    expect(result.freedBytes).toBe(full.bytes);
    expect(result.volumeDeltaBytes === null || Number.isInteger(result.volumeDeltaBytes)).toBe(true);
    expect(check("clear")(result)).toBe(true);
  } finally { space.dispose(); }
});
