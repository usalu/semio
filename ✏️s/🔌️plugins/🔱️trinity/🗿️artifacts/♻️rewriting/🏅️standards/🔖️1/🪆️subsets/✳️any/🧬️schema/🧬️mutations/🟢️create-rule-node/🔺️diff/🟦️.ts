/** ➕️ Sparse diff of `create-rule-node`. */
import type {CreateRuleNode} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { declares, nodeHolds, patched, refused, setEntries, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: CreateRuleNode, base: RewritingArtifact): MutationOutcome {
  const { node } = payload;
  if (!nodeHolds(node)) return refused("mutation.invariant");
  if (declares(base.rule, node.var)) return refused("mutation.duplicate-id");
  return patched({ nodes: setEntries([[node.var, node]]) });
}
