import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Database } from "bun:sqlite";
import { resolveLocalSiteClosureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🟦️.ts";
import catalogue from "./pages-catalogue.json" with { type: "json" };

const workspace = resolve(process.argv[2] ?? ".");
const root = "🌎️hub/🧩️compositions/🪵️sourcing";
const extensions = "✏️s/🔌️plugins/🪵️sourcing/🧩️extensions";
const manifest = "🧩️component/📦️packages/🦀️rust/Cargo.toml";
const paths = [root, ...(await readdir(resolve(workspace, extensions), { withFileTypes: true }))
  .filter(entry => entry.isDirectory() && existsSync(join(workspace, extensions, entry.name, manifest))).map(entry => join(extensions, entry.name))];
const rows = await Promise.all(paths.map(async path => {
  const input = Bun.TOML.parse(await readFile(resolve(workspace, path, manifest), "utf8")) as any;
  const semio = input.package.metadata.semio;
  const pluginId = input.package.metadata.component.package.split(":")[1];
  return { pluginId, dependsOn: [...new Set([...(semio.extends ? [semio.extends] : []), ...(semio["depends-on"] ?? [])])],
    consumes: semio.consumes ?? [], contributes: semio.contributes ?? [], ...(semio.extends ? { extends: semio.extends } : {}) };
}));
const expected = ["sourcing", ...[...catalogue.typology, ...catalogue.recipe].map(id => "sourcing-module-" + id)].sort();
const actual = resolveLocalSiteClosureV1({
  version: 1, variant: "sourcing", hubUrl: null, playground: { pluginId: "sourcing", app: "s.sourcing.curation@1/*#editor" },
  declared: expected, source: rows, verified: rows,
});
const oracle = new Database(":memory:");
try {
  const projected = oracle.query("SELECT json_extract(c.value,'$.pluginId') AS id FROM json_each(?) c WHERE EXISTS (SELECT 1 FROM json_each(c.value,'$.contributes') t WHERE t.value='sourcing.module') ORDER BY id").all(JSON.stringify(rows)) as { id: string }[];
  assert.deepEqual(actual, expected);
  assert.deepEqual(projected.map(row => row.id), expected.filter(id => id !== "sourcing"));
  console.log({ authoredComponentClosure: actual.length, topicProviders: projected.length });
} finally { oracle.close(); }
