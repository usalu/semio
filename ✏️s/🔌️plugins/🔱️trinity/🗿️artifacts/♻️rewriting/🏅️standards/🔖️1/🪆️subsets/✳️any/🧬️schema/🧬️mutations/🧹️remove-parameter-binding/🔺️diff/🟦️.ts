/** 🪣️ Sparse diff of `remove-parameter-binding`. */
import type {RemoveParameterBinding} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { applied, removeEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: RemoveParameterBinding, base: RewritingArtifact): MutationOutcome {
  if (!Object.hasOwn(base.parameterBindings, payload.key)) return unchanged();
  return applied({ parameterBindings: removeEntries([payload.key]) });
}
