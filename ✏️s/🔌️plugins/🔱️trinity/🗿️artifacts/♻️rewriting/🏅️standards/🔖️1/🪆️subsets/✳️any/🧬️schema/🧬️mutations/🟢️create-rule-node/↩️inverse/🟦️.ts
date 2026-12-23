/** ➖️ Concrete mutations of `create-rule-node` built from the base, replayed in reverse order. */
import type {CreateRuleNode} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: CreateRuleNode, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "deleteRuleNode", var: payload.node.var }];
}
