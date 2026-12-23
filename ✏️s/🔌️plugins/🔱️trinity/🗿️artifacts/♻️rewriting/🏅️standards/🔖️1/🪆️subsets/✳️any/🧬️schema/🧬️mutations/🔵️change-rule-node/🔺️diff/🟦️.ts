/** 🔧️ Sparse diff of `change-rule-node`. */
import type {ChangeRuleNode} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { incidenceFault, nodeHolds, nodeOf, patched, refused, same, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: ChangeRuleNode, base: RewritingArtifact): MutationOutcome {
  const { node } = payload;
  if (!nodeHolds(node)) return refused("mutation.invariant");
  const current = nodeOf(base.rule, node.var);
  if (!current) return refused("mutation.target-missing");
  if (same(current, node)) return unchanged();
  const fault = incidenceFault(base.rule, node);
  return fault ? refused(fault[0]) : patched({ nodes: setEntries([[node.var, node]]) });
}
