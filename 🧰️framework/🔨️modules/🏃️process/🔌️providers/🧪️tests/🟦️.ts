import { expect, test } from "bun:test";
import Ajv from "ajv";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { validateJsonSchemaSubset } from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { SCRIPT_PROVIDERS_ENV, SCRIPT_PROVIDER_ROOT_V1, defineScriptProviderV1, loadScriptProviderSyncV1, loadScriptProviderV1, readScriptProviderMapV1, writeScriptProviderMapV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

interface Probe { ping(value: number): number | string }
const probe = defineScriptProviderV1<Probe>("probe-port", ["ping"]);

test("provider designation corpus agrees between the framework validator and Ajv", () => {
  const ajv = new Ajv({ strict: false }), validate = ajv.compile(schema);
  for (const row of fixture.designations) {
    expect(validate(row.value), row.id).toBe(row.valid);
    expect(validateJsonSchemaSubset(schema, row.value).length === 0, row.id).toBe(row.valid);
  }
  const validateName = ajv.compile(schema.properties.providers.propertyNames);
  for (const row of fixture.names) {
    const accepts = (() => { try { defineScriptProviderV1(row.name, ["ping"]); return true; } catch { return false; } })();
    expect(accepts, JSON.stringify(row.name)).toBe(row.valid);
    expect(validateName(row.name), JSON.stringify(row.name)).toBe(row.valid);
  }
});

test("a designation is written relative to the implementation root and refuses paths outside it", () => {
  const root = join(tmpdir(), "semio-providers-root");
  const wire = writeScriptProviderMapV1({ "probe-port": join(root, "x", "provider.ts") }, root);
  expect(readScriptProviderMapV1({ [SCRIPT_PROVIDERS_ENV]: wire }).providers["probe-port"]).toBe("x/provider.ts");
  expect(writeScriptProviderMapV1({ "probe-port": "x/provider.ts" }, root)).toBe(wire);
  expect(() => readScriptProviderMapV1({})).toThrow("Script provider designation required");
  expect(() => readScriptProviderMapV1({ [SCRIPT_PROVIDERS_ENV]: "{" })).toThrow("Complete script provider designation required");
  expect(() => readScriptProviderMapV1({ [SCRIPT_PROVIDERS_ENV]: JSON.stringify({ version: 1, providers: { "probe-port": join(root, "x.ts") } }) })).toThrow("Complete script provider designation required");
  expect(SCRIPT_PROVIDER_ROOT_V1).toBe(resolve(import.meta.dirname, "../../../../.."));
  expect(existsSync(join(SCRIPT_PROVIDER_ROOT_V1, "🧰️framework", "🔨️modules", "🏃️process", "🔌️providers", "🟦️.ts"))).toBe(true);
});

test("a designation issued in one root loads the implementation of the root the child runs from and never a second copy", async () => {
  const directory = mkdtempSync(join(tmpdir(), "semio-providers-roots-"));
  try {
    const source = "globalThis.__semioRootLoads = (globalThis.__semioRootLoads ?? []).concat(import.meta.url);\nexport const provider = { ping: () => import.meta.url };\n";
    for (const row of fixture.roots) {
      const issued = join(directory, row.id, row.issuedRoot), child = join(directory, row.id, row.childRoot);
      for (const root of new Set([issued, child])) { mkdirSync(join(root, dirname(row.designated)), { recursive: true }); writeFileSync(join(root, row.designated), source); }
      const environment = { [SCRIPT_PROVIDERS_ENV]: writeScriptProviderMapV1({ "probe-port": join(issued, row.designated) }, issued) };
      const expected = pathToFileURL(join(directory, row.id, row.loadedFrom, row.designated)).href;
      expect((await loadScriptProviderV1(probe, environment, child)).ping(0), row.id).toBe(expected);
      expect(loadScriptProviderSyncV1(probe, environment, child).ping(0), row.id).toBe(expected);
    }
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("a designation that points outside the implementation root fails loudly in English and German", async () => {
  const root = mkdtempSync(join(tmpdir(), "semio-providers-outside-"));
  try {
    for (const row of fixture.outside) {
      const attempt = row.via === "write"
        ? async () => writeScriptProviderMapV1({ "probe-port": resolve(root, row.path) }, root)
        : async () => loadScriptProviderV1(probe, { [SCRIPT_PROVIDERS_ENV]: JSON.stringify({ version: 1, providers: { "probe-port": row.path } }) }, root);
      await expect(attempt(), row.id).rejects.toThrow(row.message);
    }
    expect(() => loadScriptProviderSyncV1(probe, { [SCRIPT_PROVIDERS_ENV]: JSON.stringify({ version: 1, providers: { "probe-port": "." } }) }, root)).toThrow("Skript-Provider probe-port liegt ausserhalb der Implementierungswurzel");
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("the designated module is loaded once, checked against the declared functions and refused otherwise", async () => {
  const directory = mkdtempSync(join(tmpdir(), "semio-providers-"));
  try {
    const good = join(directory, "good.ts"), missing = join(directory, "missing.ts"), absent = join(directory, "absent.ts");
    writeFileSync(good, "globalThis.__semioProviderLoads = (globalThis.__semioProviderLoads ?? 0) + 1;\nexport const provider = { ping: (value: number) => value + 1 };\n");
    writeFileSync(missing, "export const provider = { pong: () => 0 };\n");
    writeFileSync(absent, "export const other = {};\n");
    const environment = (path: string) => ({ [SCRIPT_PROVIDERS_ENV]: writeScriptProviderMapV1({ "probe-port": path }, directory) });
    const first = await loadScriptProviderV1(probe, environment(good), directory), second = await loadScriptProviderV1(probe, environment(good), directory);
    expect(first.ping(1)).toBe(2);
    expect(second).toBe(first);
    expect((globalThis as { __semioProviderLoads?: number }).__semioProviderLoads).toBe(1);
    await expect(loadScriptProviderV1(probe, environment(missing), directory)).rejects.toThrow("lacks ping");
    await expect(loadScriptProviderV1(probe, environment(absent), directory)).rejects.toThrow("must export provider");
    await expect(loadScriptProviderV1(probe, { [SCRIPT_PROVIDERS_ENV]: writeScriptProviderMapV1({ "other-port": good }, directory) }, directory)).rejects.toThrow("probe-port is not designated");
    expect(pathToFileURL(good).href.startsWith("file://")).toBe(true);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("the synchronous loader checks the declared functions, shares the module cache with the asynchronous loader and refuses otherwise", async () => {
  const directory = mkdtempSync(join(tmpdir(), "semio-providers-sync-"));
  try {
    const good = join(directory, "good.ts"), missing = join(directory, "missing.ts"), absent = join(directory, "absent.ts");
    writeFileSync(good, "globalThis.__semioSyncProviderLoads = (globalThis.__semioSyncProviderLoads ?? 0) + 1;\nexport const provider = { ping: (value: number) => value + 1 };\n");
    writeFileSync(missing, "export const provider = { pong: () => 0 };\n");
    writeFileSync(absent, "export const other = {};\n");
    const environment = (path: string) => ({ [SCRIPT_PROVIDERS_ENV]: writeScriptProviderMapV1({ "probe-port": path }, directory) });
    const first = loadScriptProviderSyncV1(probe, environment(good), directory), second = loadScriptProviderSyncV1(probe, environment(good), directory);
    expect(first.ping(1)).toBe(2);
    expect(second).toBe(first);
    expect(await loadScriptProviderV1(probe, environment(good), directory)).toBe(first);
    expect((globalThis as { __semioSyncProviderLoads?: number }).__semioSyncProviderLoads).toBe(1);
    expect(() => loadScriptProviderSyncV1(probe, environment(missing), directory)).toThrow("lacks ping");
    expect(() => loadScriptProviderSyncV1(probe, environment(absent), directory)).toThrow("must export provider");
    expect(() => loadScriptProviderSyncV1(probe, { [SCRIPT_PROVIDERS_ENV]: writeScriptProviderMapV1({ "other-port": good }, directory) }, directory)).toThrow("probe-port is not designated");
    expect(() => loadScriptProviderSyncV1(probe, {}, directory)).toThrow("Script provider designation required");
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
