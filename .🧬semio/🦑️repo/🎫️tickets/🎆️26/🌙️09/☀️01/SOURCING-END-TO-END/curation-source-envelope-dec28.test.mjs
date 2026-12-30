import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";
import expected from "./curation-source-envelope-dec28.json" with { type: "json" };
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🧬️schema/🔣️.json" with { type: "json" };
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { effectiveCargoSourceBoundaryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";

test("the release admits the curation library within its exact source envelope", async () => {
  const boundary = policy.storage.sourceBoundary;
  expect(new Ajv({ strict: true }).compile(schema)(boundary)).toBe(true);
  expect(boundary.unitLimits.filter(row => row.packageName === expected.packageName)).toEqual([expected]);
  const root = resolve(import.meta.dir, "../../../../../../../");
  const manifestDirectory = dirname(join(root, expected.manifest));
  const read = async path => {
    try { return await readFile(path); }
    catch (error) { if (error.code === "ENOENT") return null; throw error; }
  };
  const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_family="wasm"', 'target_endian="little"', 'target_pointer_width="32"', 'panic="abort"'];
  const inputs = await readRustSourceClosureV1([join(manifestDirectory, "🦀️.rs")], root, cfg, read, { manifestDirectory, generated() {} });
  const counts = rustSourceCountsV1(inputs);
  const selected = effectiveCargoSourceBoundaryV1(boundary, null, expected);
  const other = effectiveCargoSourceBoundaryV1(boundary, null, { ...expected, kind: "test" });
  const db = new Database(":memory:");
  try {
    const admitted = db.query("SELECT (? <= ? AND ? <= ? AND ? <= ?) AS admitted");
    for (const [limits, succeeds] of [[selected, 1], [other, 0]]) {
      const row = admitted.get(counts.files, limits.maxSourceFiles, counts.bytes, limits.maxSourceBytes, counts.lines, limits.maxActiveLines);
      expect(row?.admitted).toBe(succeeds);
    }
  } finally { db.close(); }
});
