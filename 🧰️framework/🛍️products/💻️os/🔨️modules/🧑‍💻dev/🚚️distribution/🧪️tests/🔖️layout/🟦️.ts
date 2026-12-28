import assert from "node:assert/strict";
import { test } from "bun:test";
import Ajv from "ajv";
import { rollup } from "rollup";
import { distributionAssetName, distributionChunkName, distributionLayoutWithBrowserEntryV1, DISTRIBUTION_LAYOUT } from "../../🟦️.ts";
import { resolve } from "node:path";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import layout from "../../📇️layout.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import entry from "./variant-entry.json" with { type: "json" };

test("the closed layout satisfies its schema under ajv", () => {
  const validate = new Ajv({ strict: false }).compile({ $ref: "#/$defs/DistributionLayout", $defs: schema.$defs });
  assert.equal(validate(layout), true, JSON.stringify(validate.errors));
});

test("the actual variant entry has one owner when emitted as a facade", () => {
  const workspace = resolve(import.meta.dir, "../../../../../../../..");
  const layout = distributionLayoutWithBrowserEntryV1(DISTRIBUTION_LAYOUT, workspace, "/@fs/" + resolve(workspace, entry.source).replaceAll("\\", "/"));
  const validate = new Ajv({ strict: false }).compile({ $ref: "#/$defs/DistributionLayout", $defs: schema.$defs });
  assert.equal(validate(layout), true, JSON.stringify(validate.errors));
  assert.equal(distributionChunkName(layout, { facadeModuleId: entry.source, moduleIds: [entry.source] }), entry.output);
  assert.throws(() => distributionLayoutWithBrowserEntryV1(DISTRIBUTION_LAYOUT, workspace, "/@fs/" + resolve(workspace, entry.foreign).replaceAll("\\", "/")));
  assert.throws(() => distributionChunkName(layout, { facadeModuleId: "unknown.ts", moduleIds: [] }), /Unowned/u);
});

test("Rollup's HTML-like entry and lazy facade have explicit owners", async () => {
  const workspace = resolve(import.meta.dir, "../../../../../../../..");
  const layout = distributionLayoutWithBrowserEntryV1(DISTRIBUTION_LAYOUT, workspace, "/@fs/" + resolve(workspace, entry.source).replaceAll("\\", "/"));
  const html = layout.entry.source, sources: Record<string, string> = {
    [html]: `import ${JSON.stringify(entry.source)};`,
    [entry.source]: `await import(${JSON.stringify(entry.source + "?lazy")});`,
    [entry.source + "?lazy"]: "export const value = 1;",
  };
  const bundle = await rollup({ input: html, plugins: [{ name: "fixture", resolveId(id) { return id in sources ? id : null; }, load(id) { return sources[id] ?? null; } }] });
  try {
    const result = await bundle.generate({ format: "es" });
    const facades = result.output.filter(chunk => chunk.type === "chunk").map(chunk => chunk.facadeModuleId);
    assert.ok(facades.includes(html));
    assert.equal(distributionChunkName(layout, { facadeModuleId: html, moduleIds: [] }), "🧶️bundles/🚀️bootstrap-[hash].js");
    assert.throws(() => distributionChunkName(layout, { facadeModuleId: entry.source + "?lazy", moduleIds: [] }), /Unowned/u);
  } finally { await bundle.close(); }
  const direct = await rollup({ input: entry.source, plugins: [{ name: "fixture", resolveId(id) { return id in sources ? id : null; }, load(id) { return sources[id] ?? null; } }] });
  try {
    const result = await direct.generate({ format: "es" });
    assert.ok(result.output.some(chunk => chunk.type === "chunk" && chunk.facadeModuleId === entry.source));
    assert.equal(distributionChunkName(layout, { facadeModuleId: entry.source, moduleIds: [] }), entry.output);
  } finally { await direct.close(); }
});

test("every chunk and asset a one-plugin playground build reports has exactly one owner", () => {
  for (const row of fixture.cases) {
    const name = row.type === "chunk" ? distributionChunkName(DISTRIBUTION_LAYOUT, row.facts as never) : distributionAssetName(DISTRIBUTION_LAYOUT, row.facts as never);
    assert.equal(name, row.output, JSON.stringify(row.facts));
  }
  for (const row of fixture.rejected) assert.throws(() => (row.type === "chunk" ? distributionChunkName(DISTRIBUTION_LAYOUT, row.facts as never) : distributionAssetName(DISTRIBUTION_LAYOUT, row.facts as never)), /Unowned/u);
});
