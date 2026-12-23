/** ⁉️ Concrete mutations of `edit-condition` built from the base, replayed in reverse order. */
import type {EditCondition} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: EditCondition, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [base.rule.condition === undefined ? { mutation: "editCondition" } : { mutation: "editCondition", newCondition: base.rule.condition }];
}
