/** 🚮️ Sparse diff of `remove-rule-layout-point`. */
import type {RemoveRuleLayoutPoint} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, removeEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: RemoveRuleLayoutPoint, base: RewritingArtifact): MutationOutcome {
  if (!Object.hasOwn(base.ruleLayout, payload.key)) return unchanged();
  return applied({ ruleLayout: removeEntries([payload.key]) });
}
