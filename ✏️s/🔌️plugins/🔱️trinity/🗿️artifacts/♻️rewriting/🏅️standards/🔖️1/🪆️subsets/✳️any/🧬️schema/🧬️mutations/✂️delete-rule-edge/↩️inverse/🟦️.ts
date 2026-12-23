/** 🩹️ Concrete mutations of `delete-rule-edge` built from the base, replayed in reverse order. */
import type {DeleteRuleEdge} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";
import { edgeOf } from "../../🧰️support/🟦️.ts";

export function inverse(payload: DeleteRuleEdge, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [
    ...base.rule.assignments.filter((assignment) => assignment.var === payload.var).map((assignment) => ({ mutation: "setAssignment" as const, assignment })),
    { mutation: "createRuleEdge", edge: edgeOf(base.rule, payload.var)! },
  ];
}
