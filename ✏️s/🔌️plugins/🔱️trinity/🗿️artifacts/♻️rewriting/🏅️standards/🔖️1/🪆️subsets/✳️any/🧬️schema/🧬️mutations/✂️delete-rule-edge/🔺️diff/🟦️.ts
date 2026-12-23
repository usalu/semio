/** 🪚️ Sparse diff of `delete-rule-edge`. */
import type {DeleteRuleEdge} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { assignmentKeysOf, edgeOf, patched, removeEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: DeleteRuleEdge, base: RewritingArtifact): MutationOutcome {
  if (!edgeOf(base.rule, payload.var)) return unchanged();
  const assignments = assignmentKeysOf(base.rule, [payload.var]);
  return patched({ edges: removeEntries([payload.var]), ...(assignments.length ? { assignments: removeEntries(assignments) } : {}) });
}
