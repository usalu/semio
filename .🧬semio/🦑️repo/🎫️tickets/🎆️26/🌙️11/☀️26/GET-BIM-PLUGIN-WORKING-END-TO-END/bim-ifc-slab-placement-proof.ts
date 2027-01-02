import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";

export const ifcSlabPlacementScopeFilesV1 = Object.freeze([
  "bim-ifc-slab-placement-browser.ts", "bim-ifc-slab-placement-fixture.ts", "bim-ifc-slab-placement-model.ts", "bim-mounted-ifc-model.ts",
] as const);

/** 🧾 Binds the bilingual IFC slab placement check to one sealed candidate. */
export async function ifcSlabPlacementProofV1(source: string, candidate: string, signal: AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(source, candidate, signal, {
    name: "ifc-slab-placement", files: ifcSlabPlacementScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value), "Expected scoped IFC slab results");
      assert.deepEqual(value.map(row => row.language), ["en", "de"]);
      assert.ok(value.every(row => row.slabs === 2), "Incomplete mounted IFC slab result");
      return value as Array<{ language: "en" | "de"; slabs: number }>;
    },
  }, options);
}

if (import.meta.main) {
  const [source, candidate, ...rest] = process.argv.slice(2);
  assert.ok(source && candidate && rest.length === 0, "Provide final source and compact candidate SHA-256 pins");
  const stop = new AbortController();
  const cancel = () => stop.abort(new Error("IFC slab proof interrupted"));
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try { console.log(JSON.stringify(await ifcSlabPlacementProofV1(source, candidate, stop.signal))); }
  finally { process.off("SIGINT", cancel); process.off("SIGTERM", cancel); }
}
