/** 🖇️ Sparse diff of `create-rule-edge`. */
import type {CreateRuleEdge} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { declares, edgeFault, isVariable, patched, refused, setEntries, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: CreateRuleEdge, base: RewritingArtifact): MutationOutcome {
  const { edge } = payload;
  if (!isVariable(edge.var)) return refused("mutation.invariant");
  if (declares(base.rule, edge.var)) return refused("mutation.duplicate-id");
  const fault = edgeFault(base.rule, edge);
  return fault ? refused(fault[0]) : patched({ edges: setEntries([[edge.var, edge]]) });
}
