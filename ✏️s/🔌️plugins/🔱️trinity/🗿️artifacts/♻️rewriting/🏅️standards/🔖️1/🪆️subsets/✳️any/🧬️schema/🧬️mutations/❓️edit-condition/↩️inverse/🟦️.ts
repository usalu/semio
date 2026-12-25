/** ⁉️ Concrete mutations of `edit-condition` built from the base, replayed in reverse order. */
import type {EditCondition} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: EditCondition, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const { group } = payload;
  const previous = group === undefined ? base.rule.condition : base.rule.groups?.find((entry) => entry.name === group)?.condition;
  return [{ mutation: "editCondition", ...(group === undefined ? {} : { group }), ...(previous === undefined ? {} : { newCondition: previous }) }];
}
