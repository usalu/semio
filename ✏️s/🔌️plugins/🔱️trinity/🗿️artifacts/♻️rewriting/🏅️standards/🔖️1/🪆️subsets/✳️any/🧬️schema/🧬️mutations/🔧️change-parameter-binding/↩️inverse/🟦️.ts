/** 🔩️ Concrete mutations of `change-parameter-binding` built from the base, replayed in reverse order. */
import type {ChangeParameterBinding} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: ChangeParameterBinding, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const old = base.parameterBindings[payload.key];
  return [old ? { mutation: "changeParameterBinding", key: payload.key, newValue: old } : { mutation: "removeParameterBinding", key: payload.key }];
}
