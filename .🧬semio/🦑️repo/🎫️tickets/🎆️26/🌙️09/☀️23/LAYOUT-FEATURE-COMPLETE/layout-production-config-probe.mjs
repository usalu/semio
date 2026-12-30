import { readFile, realpath } from "node:fs/promises";
import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { loadConfigFromFile } from "vite";

const fixture = JSON.parse(await readFile(new URL("./layout-production-config.json", import.meta.url), "utf8"));
const configFile = resolve(fixture.contributionConfig);
const catalogRoot = await realpath(process.env.SEMIO_PLUGIN_CATALOG);
const { config } = await loadConfigFromFile(
  { command: "build", mode: "release", isSsrBuild: false, isPreview: false },
  configFile,
  process.cwd(),
  "silent",
  undefined,
  "native",
);
assert.ok(config.plugins.some(plugin => plugin?.name === fixture.artifactPlugin));
for (const [find, file] of Object.entries(fixture.catalogAliases)) {
  const alias = config.resolve.alias.find(alias => alias.find === find);
  assert.ok(alias, `missing alias ${find}`);
  assert.equal(await realpath(alias.replacement), join(catalogRoot, file));
}
console.log("Layout production component stage and prepared catalog aliases resolved through Vite");
