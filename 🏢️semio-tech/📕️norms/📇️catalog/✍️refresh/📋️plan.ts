import { validateJsonSchemaSubset } from "../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { requireNormsReleasePlanV1 } from "../🔧️producer/📋️plan.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

type Owner = Readonly<{ pluginId: string; name: string; manifest: string }>;

/** 🎯️ Restricts release describe to the exact authored component IDs and package owners. */
export function normsRefreshSelectionV1(value: unknown): Readonly<{ segments: readonly string[]; requirePlan: (members: readonly Readonly<{ name: string; manifest: string }>[]) => void; requireOutcome: (outcome: Readonly<{ staged: readonly string[]; failed: readonly unknown[] }>) => void }> {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Declared Norms component selection required");
  const owners = value as readonly Owner[], ids = owners.map(owner => owner.pluginId);
  if (new Set(ids).size !== ids.length) throw Error("Distinct Norms component IDs required");
  const expected = owners.map(({ name, manifest }) => ({ name, manifest }));
  requireNormsReleasePlanV1(expected, expected);
  const expectedStages = new Set(expected.map(({ name }) => `${name}:release`));
  if (expectedStages.size !== expected.length) throw Error("Distinct Norms release component names required");
  return Object.freeze({
    segments: Object.freeze([...ids, "--profile", "release", "--facet", "model", "--snapshot-sources"]),
    requirePlan: members => requireNormsReleasePlanV1(expected, members),
    requireOutcome: outcome => {
      const staged = new Set(outcome.staged);
      if (outcome.failed.length || outcome.staged.length !== expected.length || !expectedStages.isSubsetOf(staged)) {
        throw Error("The Norms release descriptor refresh is incomplete");
      }
    },
  });
}
