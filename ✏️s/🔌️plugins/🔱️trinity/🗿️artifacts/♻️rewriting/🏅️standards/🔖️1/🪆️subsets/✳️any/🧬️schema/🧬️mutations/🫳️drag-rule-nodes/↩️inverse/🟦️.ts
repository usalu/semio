/** 🛬️ Concrete mutations of `drag-rule-nodes` built from the base, replayed in reverse order. */
import type {DragRuleNodes} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";
import { ruleGraphPosition } from "../../🧰️support/🟦️.ts";

export function inverse(payload: DragRuleNodes, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const moved = payload.targets.filter((key) => ruleGraphPosition(base, key)).sort();
  return [{ mutation: "setRuleLayoutPoints", points: moved.flatMap((key) => (base.ruleLayout[key] ? [{ key, ...base.ruleLayout[key] }] : [])), cleared: moved.filter((key) => !base.ruleLayout[key]) }];
}
