import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { rootCommandRegistryV1 } from "../../../🟦️.ts";
import { dependencyProvisionPortsV1, ensureRootDependenciesV1, type DependencyProvisionPortsV1 } from "../../🟦️.ts";
import { currentDependencyStampV1, dependencyStampBypassedV1, dependencyStampContractV1, dependencyStampKeyV1, dependencyStampSourceKeyV1, readDependencyStampV1, sealDependencyStampV1, type DependencyStampPartsV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import locations from "./📂️locations.json" with { type: "json" };
import Ajv from "ajv";
import { compileJsonSchemaSubset } from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const registry = rootCommandRegistryV1();

test("the shared control locations are outside the dependency image", async () => {
  const valid = new Ajv({ strict: true }).compile({ type: "array", minItems: 2, maxItems: 2, items: { type: "object", additionalProperties: false, required: ["role", "path"], properties: { role: { enum: ["ensure", "store"] }, path: { type: "array", minItems: 4, maxItems: 4, items: { type: "string", pattern: "^[A-Za-z0-9._-]+$" } } } } });
  expect(valid(locations)).toBe(true);
  expect(locations.map((row) => row.path)).toEqual([dependencyStampContractV1.file, dependencyStampContractV1.storeFile]);
  const root = workspace(), image = join(root, ".cache", "b", "d", "m"), before = readdirSync(image).sort();
  try { for (const row of locations) await sealDependencyStampV1(root, "a".repeat(64), row.path); expect(readdirSync(image).sort()).toEqual(before); }
  finally { rmSync(root, { recursive: true, force: true }); }
});

test("a linked control ancestor cannot redirect stamp reads or publication", async () => {
  const root = mkdtempSync(join(tmpdir(), "stamp-root-")), foreign = mkdtempSync(join(tmpdir(), "stamp-foreign-"));
  try {
    mkdirSync(join(root, ".cache")); mkdirSync(join(foreign, "c"));
    symlinkSync(foreign, join(root, ".cache", "b"), process.platform === "win32" ? "junction" : "dir");
    const target = join(foreign, "c", "dependency-stamp.v1.json"), bytes = JSON.stringify({ protocol: "dependency-stamp/v1", key: "a".repeat(64) });
    writeFileSync(target, bytes);
    expect(await readDependencyStampV1(root)).toBeUndefined();
    await expect(sealDependencyStampV1(root, "b".repeat(64))).rejects.toThrow();
    expect(readFileSync(target, "utf8")).toBe(bytes);
  } finally { rmSync(root, { recursive: true, force: true }); rmSync(foreign, { recursive: true, force: true }); }
});

test("the fixture of the language-agnostic keys is valid and the implementation reproduces every key and source key", () => {
  expect(compileJsonSchemaSubset(schema, schema).validate(fixture)).toEqual([]);
  for (const row of fixture.cases) {
    expect(dependencyStampKeyV1(row.parts as DependencyStampPartsV1), row.name).toBe(row.key);
    expect(dependencyStampSourceKeyV1(row.parts as DependencyStampPartsV1), row.name).toBe(row.source);
  }
});

test("a changed source changes both keys, a published receipt changes only the full key and a reordered listing changes nothing", () => {
  const by = (name: string) => fixture.cases.find((row) => row.name === name)!, baseline = by("baseline");
  expect(by("manifest edited").key).not.toBe(baseline.key);
  expect(by("manifest edited").source).not.toBe(baseline.source);
  expect(by("lock edited").source).not.toBe(baseline.source);
  expect(by("new receipt published").key).not.toBe(baseline.key);
  expect(by("new receipt published").source).toBe(baseline.source);
  expect(by("generation directory replaced").source).toBe(baseline.source);
  expect(by("manifest order is irrelevant").key).toBe(baseline.key);
});

const workspace = (): string => {
  const root = mkdtempSync(join(tmpdir(), "stamp-"));
  mkdirSync(join(root, "a"));
  mkdirSync(join(root, ".cache", "b", "d", "m", "generation"), { recursive: true });
  mkdirSync(join(root, ".cache", "b", "c"), { recursive: true });
  mkdirSync(join(root, "store", "node_modules"), { recursive: true });
  symlinkSync(join(root, "store", "node_modules"), join(root, "node_modules"), "dir");
  writeFileSync(join(root, "package.json"), JSON.stringify({ workspaces: ["a"] }));
  writeFileSync(join(root, "a", "package.json"), "{}");
  writeFileSync(join(root, "bun.lock"), "lock");
  mkdirSync(join(root, "🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "🚀️launcher", "🗂️registry"), { recursive: true });
  writeFileSync(join(root, "🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "🚀️launcher", "🗂️registry", "🔣️.json"), JSON.stringify({ implementation: { entries: { build: { script: "door.ts", prefix: ["repo"] } } } }));
  writeFileSync(join(root, ".cache", "b", "d", "m", "generation", "s.x.receipt.json"), "{}");
  return root;
};

test("the stamp observes only the lockfile, the manifests and the generation directory and notices every edit of them", () => {
  const root = workspace();
  try {
    const first = currentDependencyStampV1(root)!;
    expect(first).toBeDefined();
    expect(currentDependencyStampV1(root)).toEqual(first);
    writeFileSync(join(root, "a", "package.json"), '{"name":"a"}');
    const edited = currentDependencyStampV1(root)!;
    expect(edited.source).not.toBe(first.source);
    writeFileSync(join(root, ".cache", "b", "d", "m", "generation", "s.y.receipt.json"), "{}");
    const published = currentDependencyStampV1(root)!;
    expect(published.source).toBe(edited.source);
    expect(published.key).not.toBe(edited.key);
    writeFileSync(join(root, "bun.lock"), "other");
    expect(currentDependencyStampV1(root)!.source).not.toBe(published.source);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("a workspace the stamp cannot vouch for yields no key so the complete verification decides", () => {
  const root = workspace();
  try {
    writeFileSync(join(root, "package.json"), JSON.stringify({ workspaces: ["*"] }));
    expect(currentDependencyStampV1(root)).toBeUndefined();
    writeFileSync(join(root, "package.json"), JSON.stringify({ workspaces: ["missing"] }));
    expect(currentDependencyStampV1(root)).toBeUndefined();
    rmSync(join(root, "bun.lock"));
    expect(currentDependencyStampV1(root)).toBeUndefined();
    expect(currentDependencyStampV1(join(root, "nowhere"))).toBeUndefined();
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("the dependency stamp observes receipts in the declared machine state", () => {
  const root = workspace(), state = join(root, "machine-state");
  const previous = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  const checkoutGeneration = join(root, ".cache", "b", "d", "m", "generation"), machineGeneration = join(state, "b", "d", "m", "generation");
  try {
    process.env.SEMIO_MACHINE_STATE_DIRECTORY = state;
    rmSync(checkoutGeneration, { recursive: true, force: true });
    expect(currentDependencyStampV1(root)).toBeUndefined();
    mkdirSync(machineGeneration, { recursive: true });
    writeFileSync(join(machineGeneration, "one.receipt.json"), "{}");
    const installed = currentDependencyStampV1(root);
    expect(installed).toBeDefined();
    writeFileSync(join(machineGeneration, "two.receipt.json"), "{}");
    expect(currentDependencyStampV1(root)?.source).toBe(installed?.source);
    expect(currentDependencyStampV1(root)?.key).not.toBe(installed?.key);
  } finally {
    if (previous === undefined) delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
    else process.env.SEMIO_MACHINE_STATE_DIRECTORY = previous;
    rmSync(root, { recursive: true, force: true });
  }
});

test("a sealed stamp round-trips through its file, a torn or foreign file reads as absent and the bypass variable is exact", async () => {
  const root = workspace();
  try {
    expect(await readDependencyStampV1(root)).toBeUndefined();
    await sealDependencyStampV1(root, "a".repeat(64));
    expect(await readDependencyStampV1(root)).toBe("a".repeat(64));
    expect(readFileSync(join(root, ...dependencyStampContractV1.file), "utf8")).toContain("dependency-stamp/v1");
    writeFileSync(join(root, ...dependencyStampContractV1.file), '{"protocol":"x","key":"');
    expect(await readDependencyStampV1(root)).toBeUndefined();
    expect(dependencyStampBypassedV1({ SEMIO_DEPENDENCIES_VERIFY: "full" })).toBe(true);
    expect(dependencyStampBypassedV1({ SEMIO_DEPENDENCIES_VERIFY: "1" })).toBe(false);
    expect(dependencyStampBypassedV1({})).toBe(false);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("the store stamp is its own file: sealing it never vouches for the ensure stamp and the reverse", async () => {
  const root = workspace(), store = dependencyStampContractV1.storeFile;
  try {
    expect(store).not.toEqual(dependencyStampContractV1.file);
    await sealDependencyStampV1(root, "b".repeat(64), store);
    expect(await readDependencyStampV1(root, store)).toBe("b".repeat(64));
    expect(await readDependencyStampV1(root)).toBeUndefined();
    await sealDependencyStampV1(root, "c".repeat(64));
    expect(await readDependencyStampV1(root, store)).toBe("b".repeat(64));
  } finally { rmSync(root, { recursive: true, force: true }); }
});

const harness = (root: string) => {
  const calls: string[] = [], ports: DependencyProvisionPortsV1 = { ...dependencyProvisionPortsV1, run: async () => { calls.push("run"); }, write: (line) => { calls.push(line); }, now: () => 0 };
  return { calls, ports, ensure: (environment: Record<string, string> = {}) => ensureRootDependenciesV1(root, registry, "dev", new AbortController().signal, { SEMIO_LANGUAGE: "en", ...environment }, ports) };
};

test("the first provisioning runs the complete verification and seals, the next ones return in O(1) without running anything", async () => {
  const root = workspace();
  try {
    const first = harness(root);
    await first.ensure();
    expect(first.calls.filter((call) => call === "run")).toHaveLength(1);
    expect(await readDependencyStampV1(root)).toBe(currentDependencyStampV1(root)!.key);
    const second = harness(root);
    await second.ensure();
    expect(second.calls.filter((call) => call === "run")).toEqual([]);
    expect(second.calls.join("\n")).toContain("sealed stamp");
    const german = harness(root);
    await ensureRootDependenciesV1(root, registry, "dev", new AbortController().signal, { SEMIO_LANGUAGE: "de" }, german.ports);
    expect(german.calls.join("\n")).toContain("versiegelter Stempel");
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("an edit of a manifest, an explicit full request and a missing stamp each run the complete verification again", async () => {
  const root = workspace();
  try {
    await harness(root).ensure();
    writeFileSync(join(root, "a", "package.json"), '{"name":"changed"}');
    const edited = harness(root);
    await edited.ensure();
    expect(edited.calls.filter((call) => call === "run")).toHaveLength(1);
    const forced = harness(root);
    await forced.ensure({ SEMIO_DEPENDENCIES_VERIFY: "full" });
    expect(forced.calls.filter((call) => call === "run")).toHaveLength(1);
    rmSync(join(root, ...dependencyStampContractV1.file));
    const missing = harness(root);
    await missing.ensure();
    expect(missing.calls.filter((call) => call === "run")).toHaveLength(1);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("a verification that publishes receipts still seals, but one whose sources moved meanwhile does not, and a failed or cancelled one never seals", async () => {
  const root = workspace();
  try {
    const ports: DependencyProvisionPortsV1 = { ...dependencyProvisionPortsV1, run: async () => { writeFileSync(join(root, ".cache", "b", "d", "m", "generation", "s.new.receipt.json"), "{}"); }, write: () => {}, now: () => 0 };
    await ensureRootDependenciesV1(root, registry, "dev", new AbortController().signal, { SEMIO_LANGUAGE: "en" }, ports);
    expect(await readDependencyStampV1(root)).toBe(currentDependencyStampV1(root)!.key);
    rmSync(join(root, ...dependencyStampContractV1.file));
    const moving: DependencyProvisionPortsV1 = { ...ports, run: async () => { writeFileSync(join(root, "bun.lock"), "moved"); } };
    await ensureRootDependenciesV1(root, registry, "dev", new AbortController().signal, { SEMIO_LANGUAGE: "en" }, moving);
    expect(await readDependencyStampV1(root)).toBeUndefined();
    const failing: DependencyProvisionPortsV1 = { ...ports, run: async () => { throw new Error("install failed"); } };
    expect(await ensureRootDependenciesV1(root, registry, "dev", new AbortController().signal, { SEMIO_LANGUAGE: "en" }, failing).catch((error: Error) => error.message)).toContain("install failed");
    expect(await readDependencyStampV1(root)).toBeUndefined();
    const controller = new AbortController(), cancelling: DependencyProvisionPortsV1 = { ...ports, run: async () => { controller.abort(new Error("stop")); throw new Error("aborted"); } };
    await ensureRootDependenciesV1(root, registry, "dev", controller.signal, { SEMIO_LANGUAGE: "en" }, cancelling).catch(() => undefined);
    expect(await readDependencyStampV1(root)).toBeUndefined();
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("stamp verification costs a bounded number of reads that does not grow with the installed tree", () => {
  const root = workspace();
  try {
    for (let index = 0; index < 3000; index++) writeFileSync(join(root, "store", "node_modules", `file-${index}`), "x");
    const started = performance.now();
    for (let round = 0; round < 20; round++) currentDependencyStampV1(root);
    expect((performance.now() - started) / 20).toBeLessThan(50);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
