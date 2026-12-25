/** ❔️ Sparse diff of `edit-condition`. */
import type {EditCondition} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { patched, refused, removeEntries, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: EditCondition, base: RewritingArtifact): MutationOutcome {
  const { group, newCondition } = payload;
  const current = group === undefined ? base.rule.condition : base.rule.groups?.find((entry) => entry.name === group)?.condition;
  if (current === newCondition) return unchanged();
  if (group === undefined) return patched({ condition: newCondition ?? null });
  if (newCondition === undefined) return patched({ groups: removeEntries([group]) });
  if (![...base.rule.nodes, ...base.rule.edges].some((element) => element.role === "forbid" && (element.group ?? "") === group)) return refused("mutation.target-missing");
  return patched({ groups: setEntries([[group, { name: group, condition: newCondition }]]) });
}
