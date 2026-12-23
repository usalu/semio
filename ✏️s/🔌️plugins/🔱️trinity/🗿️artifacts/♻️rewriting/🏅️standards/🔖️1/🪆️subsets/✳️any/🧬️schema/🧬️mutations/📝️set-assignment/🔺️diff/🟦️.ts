/** 🖊️ Sparse diff of `set-assignment`. */
import type {SetAssignment} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { declares, isIdentifier, patched, refused, same, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";
import { assignmentKey } from "../../../🔺️diff/🟦️.ts";

export function diff(payload: SetAssignment, base: RewritingArtifact): MutationOutcome {
  const { assignment } = payload;
  if (!isIdentifier(assignment.property)) return refused("mutation.invariant");
  if (!declares(base.rule, assignment.var)) return refused("mutation.target-missing");
  const current = base.rule.assignments.find((row) => row.var === assignment.var && row.property === assignment.property);
  if (same(current, assignment)) return unchanged();
  return patched({ assignments: setEntries([[assignmentKey(assignment.var, assignment.property), assignment]]) });
}
