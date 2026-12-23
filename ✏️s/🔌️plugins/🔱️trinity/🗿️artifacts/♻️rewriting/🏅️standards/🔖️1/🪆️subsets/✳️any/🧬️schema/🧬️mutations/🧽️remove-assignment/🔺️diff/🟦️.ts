/** 🧼️ Sparse diff of `remove-assignment`. */
import type {RemoveAssignment} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { patched, removeEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";
import { assignmentKey } from "../../../🔺️diff/🟦️.ts";

export function diff(payload: RemoveAssignment, base: RewritingArtifact): MutationOutcome {
  if (!base.rule.assignments.some((row) => row.var === payload.var && row.property === payload.property)) return unchanged();
  return patched({ assignments: removeEntries([assignmentKey(payload.var, payload.property)]) });
}
