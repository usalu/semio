/** 📏️ Sparse diff of `change-rule-layout-point`. */
import type {ChangeRuleLayoutPoint} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, samePoint, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: ChangeRuleLayoutPoint, base: RewritingArtifact): MutationOutcome {
  if (samePoint(base.ruleLayout[payload.key], payload.newPoint)) return unchanged();
  return applied({ ruleLayout: setEntries([[payload.key, payload.newPoint]]) });
}
