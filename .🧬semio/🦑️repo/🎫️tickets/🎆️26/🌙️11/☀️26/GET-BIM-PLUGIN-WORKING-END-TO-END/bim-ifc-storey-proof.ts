import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";
import { checkIfcStoreyMeasurementsV1 } from "./bim-ifc-storey-model.ts";
import spec from "./bim-ifc-storey-spec.ts";

export const ifcStoreyScopeFilesV1 = Object.freeze([
  "bim-ifc-storey-browser.ts",
  "bim-ifc-storey-model.ts",
  "bim-ifc-storey-spec.ts",
  "bim-mounted-ifc-model.ts",
] as const);

/** 🧾 Requires one measured result for each exact fixture and editor language. */
export function checkIfcStoreyResultsV1(value: unknown) {
  assert.ok(Array.isArray(value));
  const order = ["en", "de"].flatMap(language => spec.fixtures.map(fixture => [language, fixture.kind]));
  assert.deepEqual(value.map(row => [row?.language, row?.fixture]), order);
  return value.map(({ language, fixture, measurements }) => ({ language, fixture, measurements: checkIfcStoreyMeasurementsV1(measurements) }));
}

/** 🔏 Publishes scope evidence bound to the exact sealed BIM candidate. */
export function ifcStoreyProofV1(sourcePin: string, candidatePin: string, signal: AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(sourcePin, candidatePin, signal, {
    name: "ifc-storey",
    files: ifcStoreyScopeFilesV1,
    checkResults: checkIfcStoreyResultsV1,
  }, options);
}

if (import.meta.main) {
  const [source, candidate, ...extra] = process.argv.slice(2);
  assert.ok(source && candidate && extra.length === 0, "Provide final source and candidate pins");
  const controller = new AbortController();
  const stop = () => controller.abort(new Error("Scoped Storey proof interrupted"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    console.log(JSON.stringify(await ifcStoreyProofV1(source, candidate, controller.signal)));
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}
