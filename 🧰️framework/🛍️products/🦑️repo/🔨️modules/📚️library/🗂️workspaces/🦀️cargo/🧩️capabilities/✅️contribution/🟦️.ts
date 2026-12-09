import { strict as assert } from "node:assert";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { selectCargoCapabilityTargetsV1 } from "../🟦️.ts";
import corpus from "../🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

/** ✅️ Proves present-target selection and the link schema against the shared language-agnostic corpus with the framework validator; `../🧪️tests/🟦️.ts` repeats the schema verdicts with an independent third-party validator. */
export function runCargoCapabilityContributionChecks(): number {
  assert.deepEqual(validateJsonSchemaSubset(schema, corpus.links), []);
  for (const vector of corpus.cases) {
    const selected = selectCargoCapabilityTargetsV1(corpus.links, new Set<string>(vector.present));
    const oracle = corpus.links.groups.flatMap((group: { targets: { package: string; feature: string }[] }) => group.targets.filter((target) => vector.present.includes(target.package))).map((target: { feature: string }) => target.feature);
    assert.deepEqual(selected.map((target) => target.feature), oracle);
    assert.deepEqual(oracle, vector.expected);
  }
  assert(validateJsonSchemaSubset(schema, { ...corpus.links, unknown: true }).length > 0);
  assert.throws(() => selectCargoCapabilityTargetsV1({ ...corpus.links, unknown: true } as never, new Set()));
  return corpus.cases.length + 2;
}
