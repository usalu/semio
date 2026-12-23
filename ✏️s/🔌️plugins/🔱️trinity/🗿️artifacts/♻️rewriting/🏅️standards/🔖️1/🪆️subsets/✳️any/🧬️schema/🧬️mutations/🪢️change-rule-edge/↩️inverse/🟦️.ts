/** 🔙️ Concrete mutations of `change-rule-edge` built from the base, replayed in reverse order. */
import type {ChangeRuleEdge} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";
import { edgeOf } from "../../🧰️support/🟦️.ts";

export function inverse(payload: ChangeRuleEdge, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "changeRuleEdge", edge: edgeOf(base.rule, payload.edge.var)! }];
}
