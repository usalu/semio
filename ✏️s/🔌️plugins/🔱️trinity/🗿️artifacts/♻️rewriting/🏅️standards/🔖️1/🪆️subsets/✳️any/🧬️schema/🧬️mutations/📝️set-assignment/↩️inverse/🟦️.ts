/** 🧾️ Concrete mutations of `set-assignment` built from the base, replayed in reverse order. */
import type {SetAssignment} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: SetAssignment, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const { var: variable, property } = payload.assignment;
  const old = base.rule.assignments.find((row) => row.var === variable && row.property === property);
  return [old ? { mutation: "setAssignment", assignment: old } : { mutation: "removeAssignment", var: variable, property }];
}
