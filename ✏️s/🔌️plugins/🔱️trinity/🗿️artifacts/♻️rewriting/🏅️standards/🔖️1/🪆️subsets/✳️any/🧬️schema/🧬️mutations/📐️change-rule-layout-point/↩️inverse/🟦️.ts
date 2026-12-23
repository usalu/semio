/** 📉️ Concrete mutations of `change-rule-layout-point` built from the base, replayed in reverse order. */
import type {ChangeRuleLayoutPoint} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: ChangeRuleLayoutPoint, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const old = base.ruleLayout[payload.key];
  return [old ? { mutation: "changeRuleLayoutPoint", key: payload.key, newPoint: old } : { mutation: "removeRuleLayoutPoint", key: payload.key }];
}
