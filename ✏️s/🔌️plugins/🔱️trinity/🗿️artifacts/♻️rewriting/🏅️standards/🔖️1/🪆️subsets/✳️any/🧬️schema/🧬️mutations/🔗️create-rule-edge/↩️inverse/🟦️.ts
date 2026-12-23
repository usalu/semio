/** ⛓️‍💥️ Concrete mutations of `create-rule-edge` built from the base, replayed in reverse order. */
import type {CreateRuleEdge} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: CreateRuleEdge, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "deleteRuleEdge", var: payload.edge.var }];
}
