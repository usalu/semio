/** ↪️ Concrete mutations of `change-rule-node` built from the base, replayed in reverse order. */
import type {ChangeRuleNode} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";
import { nodeOf } from "../../🧰️support/🟦️.ts";

export function inverse(payload: ChangeRuleNode, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "changeRuleNode", node: nodeOf(base.rule, payload.node.var)! }];
}
