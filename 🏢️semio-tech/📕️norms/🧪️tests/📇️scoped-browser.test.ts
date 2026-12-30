import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parseGeneratedCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
import { bundledPluginCacheVersionV1, createBundledPluginSource, resolvePlaygroundBoot } from "@semio-tech/framework";
import { repositoryCachePartitionRootDataV1 } from "@semio-tech/repo-lib/storage";
import { composeSpecificOsCatalogV1 } from "../../../✏️s/🧑‍💻dev/🧩️catalog/🟦️.ts";
import { normsBuildStampV1, readNormsBuildCatalogV1 } from "../🏗️builder/🌐️vite/📇️catalog/🟦️.ts";
import { normsBundleMetadataV1 } from "../🏗️builder/🌐️vite/📇️catalog/📦️metadata.ts";
import { NORMS_NPM_NOTICES_FILE } from "../🔨️modules/📦️assembly/🔏️stamp/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../../🎡️play/🧪️tests/🧪️scoped-runtime/🔣️.json" with { type: "json" };

const control = () => ({ maxBytes: 2_097_152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: 30000, now: () => 0, cancelled: () => false, progress: () => {} });
const input = { entries: fixture.entries.map(row => ({ ...row, role: "plugin" })), playgrounds: fixture.playgrounds };

test("scoped browser catalog admits only selected owners with their own module URLs", () => {
  const projection = parseGeneratedCatalogProjectionV1(input), { rows, catalog } = composeSpecificOsCatalogV1("https://example.test/", control(), undefined, projection);
  expect(rows.targets.map(row => row.pluginId)).toEqual(["fixture-a", "fixture-b", "fixture-c"]);
  expect(rows.playgrounds.map(row => row.variant)).toEqual(["din4108"]);
  expect(decodeURI(catalog.moduleUrl("fixture-a"))).toBe("https://example.test/🔌️plugin-modules/📕️fixture-a/🌉️bridge.js");
  expect(resolvePlaygroundBoot(catalog, "din4108").plugins.map(row => row.pluginId).sort()).toEqual(fixture.expectedIds);
  expect(() => catalog.moduleUrl("bim")).toThrow();
  expect(() => composeSpecificOsCatalogV1("https://example.test/", { ...control(), cancelled: () => true }, undefined, projection)).toThrow("cancelled");
  expect(() => composeSpecificOsCatalogV1("https://example.test/", control(), undefined, { ...projection, entries: projection.entries.slice(0, 1) })).toThrow("missing dependency");
});

test("a stamped site gives the preflight and plugin source the same persistent cache namespace", async () => {
  const key = "__SEMIO_BUNDLED_PLUGIN_CACHE_VERSION__", previous = Object.getOwnPropertyDescriptor(globalThis, key), fetch = globalThis.fetch;
  const release = "d".repeat(64), moduleUrl = "https://example.test/fixture/bridge.js";
  Object.defineProperty(globalThis, key, { configurable: true, value: release });
  globalThis.fetch = (async () => new Response(null)) as typeof fetch;
  try {
    const source = createBundledPluginSource([{ pluginId: "fixture", moduleUrl }]);
    const acquisition = { signal: new AbortController().signal };
    const bundled = await source.acquireModule("fixture", undefined, acquisition);
    expect(bundledPluginCacheVersionV1()).toBe(release);
    expect(new URL(bundled!.moduleUrl).searchParams.get("v")).toBe(bundledPluginCacheVersionV1());
    expect(bundled!.rebuiltAt).toBeGreaterThan(0);
    const rebuilt = await source.acquireModule("fixture", 42, acquisition);
    expect(new URL(rebuilt!.moduleUrl).searchParams.get("v")).toBe("42");
    expect(rebuilt!.rebuiltAt).toBe(42);
  } finally {
    globalThis.fetch = fetch;
    if (previous) Object.defineProperty(globalThis, key, previous);
    else Reflect.deleteProperty(globalThis, key);
  }
});

test("scoped bundle hooks emit exact identity and held main plus worker notices", () => {
  const base = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!base) throw Error("Ticket artifact directory required");
  mkdirSync(base, { recursive: true });
  const directory = mkdtempSync(join(base, "norms-notices-")), workspace = join(directory, "work"), site = join(workspace, "company", "norms");
  const packageRoot = (name: string) => join(workspace, "node_modules", name);
  const names = ["tailwindcss", "@bytecodealliance/preview2-shim", "@bytecodealliance/jco", "fixture-worker", "fixture-main"];
  for (const name of names) { const root = packageRoot(name); mkdirSync(root, { recursive: true }); writeFileSync(join(root, "package.json"), JSON.stringify({ name, version: "1.0.0", license: "MIT" })); writeFileSync(join(root, "LICENSE"), `License for ${name}\n`); }
  try {
  const stamp = { version: 1 as const, sourceCutDigest: "a".repeat(64), catalogOutputsDigest: "b".repeat(64), browserOutputsDigest: "d".repeat(64), projectionSha256: "c".repeat(64) };
  const plugins = normsBundleMetadataV1(site, undefined, stamp), emitted = new Map<string, string>();
  const context = { emitFile: (value: { fileName: string; source: string }) => { emitted.set(value.fileName, value.source); } };
  plugins.worker().generateBundle.call(context, {}, { worker: { type: "chunk", moduleIds: [join(packageRoot("fixture-worker"), "worker.js")] } });
  expect(emitted.size).toBe(0);
  plugins.main.generateBundle.call(context, {}, { main: { type: "chunk", moduleIds: [join(packageRoot("fixture-main"), "main.js")] } });
  plugins.identity!.generateBundle.call(context);
  const payload = JSON.parse(emitted.get(NORMS_NPM_NOTICES_FILE)!) as { version: number; notices: { name: string; licence: string; texts: { text: string }[] }[] };
  expect(new Ajv({ strict: true }).compile(schema.definitions.NpmNotices)(payload)).toBe(true);
  expect(payload.version).toBe(1);
  expect(payload.notices.map(row => row.name).sort()).toEqual([...names].sort());
  for (const notice of payload.notices) { expect(notice.licence).toBe("MIT"); expect(notice.texts[0]?.text).toBe(`License for ${notice.name}\n`); }
  expect(emitted.get("🔣️norms-release.json")).toBe(JSON.stringify(stamp) + "\n");
  expect(plugins.identity!.transformIndexHtml()).toEqual([{ tag: "meta", attrs: { name: "semio-norms-browser-release", content: stamp.browserOutputsDigest } }]);
  expect(emitted.has("🔣️norms-modules.json")).toBe(false);
  const tailwindManifest = join(packageRoot("tailwindcss"), "package.json");
  writeFileSync(tailwindManifest, JSON.stringify({ name: "wrong-package", version: "1.0.0", license: "MIT" }));
  expect(() => plugins.main.generateBundle.call(context, {}, {})).toThrow("tailwindcss");
  writeFileSync(tailwindManifest, JSON.stringify({ name: "tailwindcss", version: "1.0.0", license: "MIT" }));
  rmSync(packageRoot("fixture-worker"), { recursive: true });
  expect(() => plugins.main.generateBundle.call(context, {}, {})).toThrow();
  rmSync(packageRoot("tailwindcss"), { recursive: true });
  expect(() => normsBundleMetadataV1(site, undefined, stamp).main.generateBundle.call(context, {}, {})).toThrow();
  const legacy = normsBundleMetadataV1(site, undefined, null), plain = new Map<string, string>();
  legacy.main.generateBundle.call({ emitFile: value => { plain.set(value.fileName, value.source); } }, {}, {});
  expect(plain.size).toBe(0);
  expect(legacy.identity).toBeNull();
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("Norms build input is explicit, bounded and admitted", async () => {
  const base = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!base) throw Error("Ticket artifact directory required");
  mkdirSync(base, { recursive: true });
  const directory = mkdtempSync(join(base, "norms-browser-")), path = join(directory, "catalog.json");
  try {
    expect(readNormsBuildCatalogV1(undefined)).toBeNull();
    expect(() => readNormsBuildCatalogV1("relative.json")).toThrow();
    const text = JSON.stringify(input) + "\n";
    writeFileSync(path, text);
    const selected = readNormsBuildCatalogV1(path)!;
    expect(selected.projection).toEqual(parseGeneratedCatalogProjectionV1(input));
    expect(normsBuildStampV1(selected, "a".repeat(64), "b".repeat(64), "d".repeat(64))).toEqual({ version: 1, sourceCutDigest: "a".repeat(64), catalogOutputsDigest: "b".repeat(64), browserOutputsDigest: "d".repeat(64), projectionSha256: createHash("sha256").update(text).digest("hex") });
    expect(normsBuildStampV1(null, undefined, undefined, undefined)).toBeNull();
    expect(() => normsBuildStampV1(selected, "wrong", "b".repeat(64), "d".repeat(64))).toThrow();
    expect(() => normsBuildStampV1(null, "a".repeat(64), undefined, undefined)).toThrow();
    const keys = ["SEMIO_NORMS_CATALOG_INPUT", "SEMIO_NORMS_SOURCE_CUT", "SEMIO_NORMS_CATALOG_DIGEST", "SEMIO_NORMS_BROWSER_DIGEST", "SEMIO_NORMS_SCOPE", "SEMIO_VITE_CACHE_DIRECTORY"] as const;
    const previous = keys.map(key => process.env[key]);
    try {
      process.env.SEMIO_NORMS_CATALOG_INPUT = path; process.env.SEMIO_NORMS_SOURCE_CUT = "a".repeat(64); process.env.SEMIO_NORMS_CATALOG_DIGEST = "b".repeat(64); process.env.SEMIO_NORMS_SCOPE = "din4108";
      process.env.SEMIO_NORMS_BROWSER_DIGEST = "d".repeat(64);
      process.env.SEMIO_VITE_CACHE_DIRECTORY = join(repositoryCachePartitionRootDataV1(process.cwd(), "products"), "norms-fixture");
      const { default: config } = await import("../🏗️builder/🌐️vite/🟦️.ts");
      const built = await config({ command: "build", mode: "release", isSsrBuild: false, isPreview: false });
      expect(JSON.parse(String(built.define?.__SEMIO_NORMS_CATALOG__))).toEqual(selected.projection);
      expect(JSON.parse(String(built.define?.__SEMIO_BUNDLED_PLUGIN_CACHE_VERSION__))).toBe("d".repeat(64));
      expect((built.plugins as { name?: string }[]).map(plugin => plugin.name)).toContain("semio-norms-release-identity");
    } finally { keys.forEach((key, index) => { if (previous[index] === undefined) delete process.env[key]; else process.env[key] = previous[index]; }); }
    writeFileSync(path, JSON.stringify({ entries: [], playgrounds: [{}] }));
    expect(() => readNormsBuildCatalogV1(path)).toThrow();
    writeFileSync(path, " ".repeat(2_097_153));
    expect(() => readNormsBuildCatalogV1(path)).toThrow("bounded");
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
