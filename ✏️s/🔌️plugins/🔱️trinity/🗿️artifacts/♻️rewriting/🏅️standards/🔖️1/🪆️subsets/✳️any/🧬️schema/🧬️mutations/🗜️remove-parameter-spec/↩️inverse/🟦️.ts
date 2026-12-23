/** 🔋️ Concrete mutations of `remove-parameter-spec` built from the base, replayed in reverse order. */
import type {RemoveParameterSpec} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: RemoveParameterSpec, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "setParameterSpec", parameter: base.rule.parameters.find((row) => row.name === payload.name)! }];
}
