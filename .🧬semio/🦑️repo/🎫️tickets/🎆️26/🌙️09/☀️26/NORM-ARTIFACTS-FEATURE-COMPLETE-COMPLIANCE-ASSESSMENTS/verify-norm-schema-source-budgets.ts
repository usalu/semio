/** 🧰️ Checks the exact EN 1993 source identities against the compiler boundary policy. */
import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { readFile } from "node:fs/promises";
import fixture from "./norm-schema-source-budgets.json" with { type: "json" };

const root = process.cwd();
const paths = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/";
const { readRustSourceClosureV1 } = await import(pathToFileURL(join(root, paths, "🟦️.ts")).href);
const { effectiveCargoSourceBoundaryV1, cargoSourceBoundaryExcessV1 } = await import(pathToFileURL(join(root, paths, "🎟️admission/🟦️.ts")).href);
const policyPath = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json");
const policy = (await Bun.file(policyPath).json()).storage.sourceBoundary;
const defaults = { version: 1, ...fixture.default };
assert.deepEqual(effectiveCargoSourceBoundaryV1(policy, undefined), defaults);

for (const row of fixture.units) {
  const manifest = Bun.TOML.parse(await Bun.file(row.manifest).text()) as { lib: { path: string }; package: { name: string } };
  assert.equal(manifest.package.name, row.packageName);
  const manifestDirectory = resolve(root, dirname(row.manifest));
  const sources = await readRustSourceClosureV1([resolve(manifestDirectory, manifest.lib.path)], root, [], path => readFile(path), {
    manifestDirectory, generated: () => undefined,
  });
  const observed = {
    files: sources.length,
    bytes: sources.reduce((total: number, entry: { bytes: number }) => total + entry.bytes, 0),
    lines: sources.reduce((total: number, entry: { activeLines: number }) => total + entry.activeLines, 0),
  };
  assert.equal(observed.files, row.files);
  assert.equal(observed.bytes, row.observedBytes);
  assert.deepEqual(cargoSourceBoundaryExcessV1(defaults, observed), ["bytes"]);
  const limit = effectiveCargoSourceBoundaryV1(policy, undefined, row);
  assert.deepEqual(limit, { ...defaults, maxSourceBytes: row.maxSourceBytes }, row.packageName);
  assert.deepEqual(cargoSourceBoundaryExcessV1(limit, observed), []);
  assert.deepEqual(effectiveCargoSourceBoundaryV1(policy, undefined, { ...row, kind: "test" }), defaults);
}
console.log("Three EN 1993 schema closures fit their scoped byte budgets.");
