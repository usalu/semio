/** 🚯️ Concrete mutations of `remove-rule-layout-point` built from the base, replayed in reverse order. */
import type {RemoveRuleLayoutPoint} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: RemoveRuleLayoutPoint, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "changeRuleLayoutPoint", key: payload.key, newPoint: base.ruleLayout[payload.key]! }];
}
