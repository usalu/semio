/** ♻️ Concrete mutations of `delete-rule-node` built from the base, replayed in reverse order. */
import type {DeleteRuleNode} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";
import { incidentEdges, nodeOf } from "../../🧰️support/🟦️.ts";

export function inverse(payload: DeleteRuleNode, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const edges = incidentEdges(base.rule, payload.var);
  const owns = (variable: string) => variable === payload.var || edges.some((edge) => edge.var === variable);
  const point = base.ruleLayout[payload.var];
  return [
    ...(point ? [{ mutation: "changeRuleLayoutPoint" as const, key: payload.var, newPoint: point }] : []),
    ...base.rule.assignments.filter((assignment) => owns(assignment.var)).map((assignment) => ({ mutation: "setAssignment" as const, assignment })),
    ...edges.map((edge) => ({ mutation: "createRuleEdge" as const, edge })),
    { mutation: "createRuleNode", node: nodeOf(base.rule, payload.var)! },
  ];
}
