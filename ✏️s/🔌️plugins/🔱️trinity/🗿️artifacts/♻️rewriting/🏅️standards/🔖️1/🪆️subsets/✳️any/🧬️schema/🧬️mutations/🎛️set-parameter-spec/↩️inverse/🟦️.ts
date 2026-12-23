/** 🎙️ Concrete mutations of `set-parameter-spec` built from the base, replayed in reverse order. */
import type {SetParameterSpec} from "../🟦️.ts";
import { diff } from "../🔺️diff/🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import type { RewriteRuleMutation } from "../../🟦️.ts";

export function inverse(payload: SetParameterSpec, base: RewritingArtifact): RewriteRuleMutation[] {
  if (diff(payload, base).status !== "applied") return [];
  const old = base.rule.parameters.find((row) => row.name === payload.parameter.name);
  return [old ? { mutation: "setParameterSpec", parameter: old } : { mutation: "removeParameterSpec", name: payload.parameter.name }];
}
