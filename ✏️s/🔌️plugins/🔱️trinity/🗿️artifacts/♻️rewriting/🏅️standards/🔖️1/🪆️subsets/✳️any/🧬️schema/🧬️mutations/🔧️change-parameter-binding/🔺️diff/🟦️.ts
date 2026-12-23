/** 🪛️ Sparse diff of `change-parameter-binding`. */
import type {ChangeParameterBinding} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, same, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: ChangeParameterBinding, base: RewritingArtifact): MutationOutcome {
  if (same(base.parameterBindings[payload.key], payload.newValue)) return unchanged();
  return applied({ parameterBindings: setEntries([[payload.key, payload.newValue]]) });
}
