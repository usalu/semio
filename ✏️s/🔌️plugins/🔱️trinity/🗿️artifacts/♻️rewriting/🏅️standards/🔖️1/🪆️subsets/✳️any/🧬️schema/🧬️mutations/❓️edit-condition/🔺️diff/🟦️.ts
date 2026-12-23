/** ❔️ Sparse diff of `edit-condition`. */
import type {EditCondition} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { patched, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: EditCondition, base: RewritingArtifact): MutationOutcome {
  if (base.rule.condition === payload.newCondition) return unchanged();
  return patched({ condition: payload.newCondition ?? null });
}
