import { afterAll, beforeAll, expect, mock, test } from "bun:test";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";
import { build } from "esbuild";
import fixture from "../../../../../../../✏️s/🔌️plugins/📸️remodel/🧪️tests/🧭️dev-route/🧫️local-site.json";
import { createRemodelViteConfig } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🧩️common.ts";
import { buildPlaygroundSession, renderPlaygroundSessionTypeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import { preparedLocalSiteCatalogV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🧭️session/🟦️.ts";
import identity from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🧩️session-catalog/🧬️schema/🔣️.json";

const generated = resolve(import.meta.dir, "🗑️generated", "remodel-local-site-contract");
const catalog = join(generated, "browser/release/static-sites/remodel/session");
const original = { ...process.env };
const admission = () => ({ maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: Date.now() + 30000, now: () => Date.now(), cancelled: () => false, progress: () => {} });
const projection = fixture as Parameters<typeof buildPlaygroundSession>[1];
const session = buildPlaygroundSession(fixture.variant, projection);
const captured: any[] = [];
createRemodelViteConfig(((options: unknown) => { captured.push(options); return async () => ({}); }) as never);
const options = captured[0];

beforeAll(() => {
  mkdirSync(join(catalog, "🎮️playground-session"), { recursive: true });
  writeFileSync(join(catalog, "🔌️plugins.json"), JSON.stringify(fixture.entries));
  writeFileSync(join(catalog, "🎠️playgrounds.json"), JSON.stringify(fixture.playgrounds));
  writeFileSync(join(catalog, "🎮️playground-session/🟦️.ts"), renderPlaygroundSessionTypeScript(fixture.variant, projection));
});

afterAll(() => {
  for (const key of ["SEMIO_LOCAL_SITE", "SEMIO_STATIC_SITE", "SEMIO_PLUGIN", "SEMIO_PLUGIN_CATALOG", "SEMIO_RENDERER", "SEMIO_BUILD_MODE", "S_HUB_URL"]) {
    if (original[key] === undefined) delete process.env[key]; else process.env[key] = original[key];
  }
  rmSync(generated, { recursive: true, force: true });
  mock.restore();
});

test("the Remodel contribution binds its held projection, not the ambient catalog", () => {
  expect(typeof options.localInventory).toBe("function");
  const selected = options.localInventory(catalog);
  expect(selected.plugins.map((row: { pluginId: string }) => row.pluginId)).toEqual(["remodel"]);
  expect(selected.playgrounds.map((row: { variant: string }) => row.variant)).toEqual(["remodel"]);
  expect(() => options.localInventory(join(generated, "missing"))).toThrow();
  const db = new Database(":memory:");
  try {
    const row = db.query("select count(*) n, min(json_extract(value,'$.pluginId')) id from json_each(?)").get(JSON.stringify(selected.plugins)) as { n: number; id: string };
    expect(row).toEqual({ n: 1, id: "remodel" });
  } finally { db.close(); }
});

test("the staged browser catalog refuses unrelated or substituted sessions", () => {
  const catalog = preparedLocalSiteCatalogV1(fixture.entries, fixture.playgrounds, session, identity, "https://example.test/", admission());
  expect(catalog.targets.map(row => row.pluginId)).toEqual(["remodel"]);
  expect(catalog.playgrounds[0]!.app).toBe(fixture.app);
  expect(() => preparedLocalSiteCatalogV1(fixture.entries, fixture.playgrounds, { ...session, variant: "other" }, identity, "https://example.test/", admission())).toThrow();
  expect(() => preparedLocalSiteCatalogV1([...fixture.entries, { ...fixture.entries[0]!, pluginId: "other", directoryName: "📦️other" }], fixture.playgrounds, session, identity, "https://example.test/", admission())).toThrow();
});

test("the actual release config uses the staged inventory and aliases", async () => {
  const ownersUrl = pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🏭️build-owners/🟦️.ts")).href;
  const owners = await import(ownersUrl);
  let selected: any;
  mock.module(ownersUrl, () => ({
    ...owners,
    repositoryCachePartitionRootDataV1: () => generated,
    frameworkOsEngineDeliveriesV1: () => [],
    frameworkOsSelectedEngineDeliveriesV1: () => [],
    viteCacheDirectory: () => join(generated, "vite"),
    productionBrowserArtifactsVitePlugin: (_workspace: string, plan: unknown) => { selected = plan; return { name: "test-browser-artifacts" }; },
  }));
  Object.assign(process.env, { SEMIO_LOCAL_SITE: "1", SEMIO_STATIC_SITE: "1", SEMIO_PLUGIN: "remodel", SEMIO_PLUGIN_CATALOG: catalog, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "release" });
  delete process.env.S_HUB_URL;
  const release = await import("../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/📦️release.ts");
  const config = await release.default({ command: "build", mode: "release" });
  const aliases = config.resolve!.alias as { find: string; replacement: string }[];
  expect(aliases.find(row => row.find === "@semio-tech/s-dev-catalog-ts")?.replacement).toBe(options.localCatalogModule);
  expect(aliases.find(row => row.find === "virtual:semio-playground-session")?.replacement).toBe(join(catalog, "🎮️playground-session/🟦️.ts"));
  expect(aliases.find(row => row.find === "virtual:semio-playground-plugins")?.replacement).toBe(join(catalog, "🔌️plugins.json"));
  expect(aliases.find(row => row.find === "virtual:semio-playground-variants")?.replacement).toBe(join(catalog, "🎠️playgrounds.json"));
  expect(selected.components.map((row: { pluginId: string }) => row.pluginId)).toEqual(["remodel"]);
  const bundled = await build({
    entryPoints: [resolve("✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🚀️entry/🟦️.ts")],
    alias: Object.fromEntries(aliases.filter(row => typeof row.find === "string" && ["@semio-tech/s-dev-catalog-ts", "virtual:semio-playground-session", "virtual:semio-playground-plugins", "virtual:semio-playground-variants"].includes(row.find)).map(row => [row.find, row.replacement])),
    bundle: true, write: false, metafile: true, packages: "external", format: "esm", logLevel: "silent",
  });
  const inputs = Object.keys(bundled.metafile!.inputs);
  expect(inputs.some(path => path.endsWith("📸️remodel/🧩️session-catalog/🌐️local.ts"))).toBe(true);
  expect(inputs.some(path => path.endsWith("session/🔌️plugins.json"))).toBe(true);
  expect(inputs.some(path => path.endsWith("session/🎠️playgrounds.json"))).toBe(true);
  expect(inputs.some(path => path.endsWith("session/🎮️playground-session/🟦️.ts"))).toBe(true);
  const extra = { ...fixture.entries[0]!, pluginId: "other", packageId: "semio:other", directoryName: "📦️other" };
  writeFileSync(join(catalog, "🔌️plugins.json"), JSON.stringify([...fixture.entries, extra]));
  try {
    await expect(release.default({ command: "build", mode: "release" })).rejects.toThrow("Exact local-site component inventory required");
  } finally {
    writeFileSync(join(catalog, "🔌️plugins.json"), JSON.stringify(fixture.entries));
  }
  process.env.SEMIO_PLUGIN_CATALOG = join(generated, "wrong");
  await expect(release.default({ command: "build", mode: "release" })).rejects.toThrow("exact managed session catalog");
  process.env.SEMIO_PLUGIN_CATALOG = catalog;
  const owner = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts");
  const incomplete = owner.createFrameworkOsDevConfig({ ...options, localInventory: undefined });
  await expect(incomplete({ command: "build", mode: "release" })).rejects.toThrow("Local-site distribution and catalog consumer required");
  const ordinary = owner.createFrameworkOsDevConfig({ ...options, inventory: options.localInventory(catalog), localCatalogModule: undefined, localInventory: undefined });
  const unscoped = await ordinary({ command: "build", mode: "release" });
  expect((unscoped.resolve!.alias as { find: string }[]).some(row => row.find === "@semio-tech/s-dev-catalog-ts")).toBe(false);
});
