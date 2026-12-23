/** 🗑️ Sparse diff of `delete-rule-node`. */
import type {DeleteRuleNode} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, assignmentKeysOf, incidentEdges, nodeOf, removeEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: DeleteRuleNode, base: RewritingArtifact): MutationOutcome {
  if (!nodeOf(base.rule, payload.var)) return unchanged();
  const edges = incidentEdges(base.rule, payload.var).map((edge) => edge.var);
  const assignments = assignmentKeysOf(base.rule, [payload.var, ...edges]);
  return applied({
    rule: { nodes: removeEntries([payload.var]), ...(edges.length ? { edges: removeEntries(edges) } : {}), ...(assignments.length ? { assignments: removeEntries(assignments) } : {}) },
    ruleLayout: Object.hasOwn(base.ruleLayout, payload.var) ? removeEntries([payload.var]) : null,
  });
}
