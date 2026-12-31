import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const [session2d, session3d] = process.argv.slice(2);
assert.ok(session2d && session3d, "Supply the two managed local-site session roots.");
const workspace = process.cwd();
const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const catalog = await import(pathToFileURL(resolve(workspace, registry, "📖️catalog-view/🟦️.ts")).href);
const contribution = "✏️s/🧑‍💻dev/🎭️variants/🪺️nest";
const declaration = JSON.parse(await readFile(resolve(workspace, contribution, "🌐️site/🔣️.json"), "utf8"));
const { default: createConfig } = await import(pathToFileURL(resolve(workspace, contribution, "🏗️builder/🌐️vite/🟦️.ts")).href);
const rows = new Ajv({ strict: true }).compile({
  type: "array", minItems: 1, items: { type: "object", properties: { pluginId: { const: "nest" } }, required: ["pluginId"] },
});
Object.assign(process.env, {
  SEMIO_STATIC_SITE: "1",
  SEMIO_LOCAL_SITE: "1",
  SEMIO_RENDERER: "react",
  SEMIO_BUILD_MODE: "release",
  SEMIO_SITE_ENGINES: declaration.engines.join(","),
});
for (const [variant, sessionRoot] of [["nest2d", session2d], ["nest3d", session3d]]) {
  const root = resolve(sessionRoot);
  const app = `s.nest.${variant}@1/*#editor`;
  assert.throws(() => catalog.readRequiredCatalogProjectionV1(root), { code: "ENOENT" });
  for (const name of ["🔌️plugins.json", "🎠️playgrounds.json"]) {
    assert.ok(rows(JSON.parse(await readFile(join(root, name), "utf8"))), rows.errors?.[0]?.message);
  }
  const inventory = catalog.catalogBuildInventoryV1(catalog.readSessionCatalogProjectionV1(root));
  assert.deepEqual(inventory.plugins.map((row) => row.pluginId), ["nest"]);
  assert.equal(inventory.playgrounds.find((row) => row.variant === variant)?.app, app);
  Object.assign(process.env, { SEMIO_PLUGIN_CATALOG: root, SEMIO_PLUGIN: variant });
  const result = await createConfig({ command: "build", mode: "release" });
  assert.equal(result.define["import.meta.env.VITE_SEMIO_PLUGIN"], JSON.stringify(variant));
  assert.ok(result.resolve.alias.some(({ find, replacement }) => find === "virtual:semio-playground-plugins" && replacement === join(root, "🔌️plugins.json")));
  console.log(`${variant}: held catalog admitted, Vite release config loaded for ${app}`);
}
