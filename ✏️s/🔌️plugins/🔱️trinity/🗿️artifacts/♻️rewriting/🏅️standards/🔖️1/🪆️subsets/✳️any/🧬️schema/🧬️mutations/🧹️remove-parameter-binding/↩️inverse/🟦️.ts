/** 🧺️ Concrete mutations of `remove-parameter-binding` built from the base, replayed in reverse order. */
import type {RemoveParameterBinding} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: RemoveParameterBinding, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  return [{ mutation: "changeParameterBinding", key: payload.key, newValue: base.parameterBindings[payload.key]! }];
}
