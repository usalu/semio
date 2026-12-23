/** 🧵️ Sparse diff of `change-rule-edge`. */
import type {ChangeRuleEdge} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { edgeFault, edgeOf, patched, refused, same, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: ChangeRuleEdge, base: RewritingArtifact): MutationOutcome {
  const { edge } = payload;
  const current = edgeOf(base.rule, edge.var);
  if (!current) return refused("mutation.target-missing");
  if (same(current, edge)) return unchanged();
  const fault = edgeFault(base.rule, edge);
  return fault ? refused(fault[0]) : patched({ edges: setEntries([[edge.var, edge]]) });
}
