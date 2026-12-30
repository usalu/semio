/** 🧪️ Applies the native Rust source evaluator to Store report replay's feature-specific owners. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, relative } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import fixture from "./store-replay-boundary.json" with { type: "json" };

const root = resolve(process.argv[2] ?? ".");
const store = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store");
const manifest = async (owner: string) => Bun.TOML.parse(await readFile(resolve(store, owner, "📦️packages/🦀️rust/Cargo.toml"), "utf8")) as { features: Record<string, string[]> };
const composer = await manifest("⚙️engine");
const derived = await manifest("⚙️engine/🔭️derived-replay");
assert.deepEqual(composer.features[fixture.feature], [fixture.dependency + "/" + fixture.feature], "Store engine forwards the optional replay census");
assert.deepEqual(derived.features[fixture.feature], [], "Derived replay owns the optional feature");
const cfg = ["unix", 'target_arch=aarch64', 'target_os=macos', 'target_env=', 'target_vendor=apple', 'target_family=unix', 'target_pointer_width=64', 'target_endian=little'];
const analyses = createRustSourceAnalysisV1();
const read = (path: string) => readFile(path).catch(error => {
  if (error.code === "ENOENT") return null;
  throw error;
});

for (const row of fixture.cases) {
  const owner = resolve(store, row.owner);
  const flags = row.feature ? [...cfg, 'feature=' + fixture.feature] : cfg;
  const inputs = await readRustSourceClosureV1([resolve(owner, "🦀️.rs")], root, flags, read, { manifestDirectory: resolve(owner, "📦️packages/🦀️rust") }, analyses);
  const counts = rustSourceCountsV1(inputs);
  const files = inputs.filter(input => input.kind === "source").map(input => ({ path: relative(root, input.path), bytes: input.bytes }));
  const ownsCensus = files.some(input => input.path.endsWith("replay-census.rs"));
  console.log(JSON.stringify({ ...row, counts, censusObserved: ownsCensus, files }));
  assert.ok(counts.bytes <= fixture.maxSourceBytes && counts.files <= fixture.maxSourceFiles && counts.lines <= fixture.maxActiveLines, row.owner + " source boundary");
  assert.equal(ownsCensus, row.ownsCensus, row.owner + " replay census owner");
}
