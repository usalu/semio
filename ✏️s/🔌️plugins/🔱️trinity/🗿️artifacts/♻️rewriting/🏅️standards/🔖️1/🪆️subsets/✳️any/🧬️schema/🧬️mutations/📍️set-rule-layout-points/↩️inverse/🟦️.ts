/** 🧷️ Concrete mutations of `set-rule-layout-points` built from the base, replayed in reverse order. */
import type {SetRuleLayoutPoints} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: SetRuleLayoutPoints, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const changed = Object.keys(diff(payload, base).diff.ruleLayout!.entries).sort();
  return [{ mutation: "setRuleLayoutPoints", points: changed.flatMap((key) => (base.ruleLayout[key] ? [{ key, ...base.ruleLayout[key] }] : [])), cleared: changed.filter((key) => !base.ruleLayout[key]) }];
}
