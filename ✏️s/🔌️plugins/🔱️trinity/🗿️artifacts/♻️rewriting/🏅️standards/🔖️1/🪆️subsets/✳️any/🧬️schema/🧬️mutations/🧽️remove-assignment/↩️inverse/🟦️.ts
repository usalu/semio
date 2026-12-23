/** 🫧️ Concrete mutations of `remove-assignment` built from the base, replayed in reverse order. */
import type {RemoveAssignment} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: RemoveAssignment, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "setAssignment", assignment: base.rule.assignments.find((row) => row.var === payload.var && row.property === payload.property)! }];
}
