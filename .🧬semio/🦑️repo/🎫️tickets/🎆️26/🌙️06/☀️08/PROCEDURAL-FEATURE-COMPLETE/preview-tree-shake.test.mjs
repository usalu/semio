import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import test from "node:test";
import { build } from "vite";
import { previewTrialBuildV1 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🗂️catalog/availability.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const site = resolve(root, "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site");
const fixture = JSON.parse(await readFile(resolve(site, "🧪️tests/🧫️fixtures/empty-trial.json"), "utf8"));

test("preview build selection preserves unrelated build options", () => {
  for (const row of fixture.buildCases) {
    const base = { minify: "esbuild", rollupOptions: { treeshake: row.treeShake, preserveEntrySignatures: "strict" } };
    assert.deepEqual(previewTrialBuildV1(base, row.trial, row.targets), { ...base, rollupOptions: { ...base.rollupOptions, treeshake: row.expected } });
  }
});

test("actual preview entry retains plain icons and removes unused themed catalog", async () => {
  const runtime = resolve(root, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts");
  const assets = resolve(root, "🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts");
  const options = previewTrialBuildV1({ rollupOptions: { treeshake: false } }, true, 0);
  const output = await build({ configFile: false, logLevel: "silent", define: { "import.meta.vitest": "undefined", "import.meta.env.SEMIO_SITE_EMPTY_TRIAL": "true" }, resolve: { alias: [{ find: /^@semio-tech\/ui-react\/runtime$/u, replacement: runtime }, { find: /^@semio-tech\/assets$/u, replacement: assets }] }, build: { write: false, lib: { entry: resolve(site, "🟦️.tsx"), formats: ["es"] }, rollupOptions: { ...options.rollupOptions, external: (id) => ["react", "react/jsx-runtime", "react-dom/client"].includes(id) || id.endsWith(".css") } } });
  const chunk = (Array.isArray(output) ? output[0] : output).output.find((item) => item.type === "chunk");
  assert(chunk.code.includes("graph-dag"));
  assert(!chunk.code.includes("cylindric-capital"));
  assert(!Object.keys(chunk.modules).some((name) => name.includes("🌱️metabolism/🔣️icons/🤖️generated/🖼️icons")));
});
