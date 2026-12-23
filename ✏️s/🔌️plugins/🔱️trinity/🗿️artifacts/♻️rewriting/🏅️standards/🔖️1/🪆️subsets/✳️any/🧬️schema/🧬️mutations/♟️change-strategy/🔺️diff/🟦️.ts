/** ♞️ Sparse diff of `change-strategy`. */
import type {ChangeStrategy} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { patched, refused, same, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: ChangeStrategy, base: RewritingArtifact): MutationOutcome {
  const { newStrategy } = payload;
  if (Object.values(newStrategy.limits).some((limit) => limit === 0)) return refused("mutation.invariant");
  return same(base.rule.strategy, newStrategy) ? unchanged() : patched({ strategy: newStrategy });
}
