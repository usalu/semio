import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";

export const sectionScopeFilesV1 = Object.freeze([
  "bim-section-pagination-browser.ts", "bim-section-pagination-mounted.ts",
  "bim-section-pagination-ifc.ts", "bim-section-pagination-model.ts", "bim-outline-exact-pages.ts",
] as const);

/** 📐 Checks the one authored Section and all 70 targets in both candidate browser locales. */
export async function sectionPaginationProofV1(sourcePin: string, candidatePin: string, signal: AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(sourcePin, candidatePin, signal, {
    name: "section-pagination", files: sectionScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value), "Expected scoped Section results");
      assert.deepEqual(value.map(row => row.language), ["en", "de"]);
      assert.ok(value.every(row => typeof row.view === "string" && row.view.length > 0 && row.targets === 70),
        "Incomplete mounted Section result");
      return value as Array<{ language: "en" | "de"; view: string; targets: number }>;
    },
  }, options);
}

if (import.meta.main) {
  const [source, candidate, ...extra] = process.argv.slice(2);
  assert.ok(source && candidate && extra.length === 0, "Provide the final BIM source and compact candidate SHA-256 pins");
  const controller = new AbortController();
  const stop = () => controller.abort(new Error("Scoped Section pagination check interrupted"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try { console.log(JSON.stringify(await sectionPaginationProofV1(source, candidate, controller.signal))); }
  finally { process.off("SIGINT", stop); process.off("SIGTERM", stop); }
}
