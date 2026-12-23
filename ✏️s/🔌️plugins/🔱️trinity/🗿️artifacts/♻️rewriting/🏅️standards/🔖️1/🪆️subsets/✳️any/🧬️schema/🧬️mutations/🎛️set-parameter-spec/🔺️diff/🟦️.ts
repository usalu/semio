/** 🎚️ Sparse diff of `set-parameter-spec`. */
import type {SetParameterSpec} from "../🟦️.ts";
import type { RewritingArtifact } from "../../../🟦️.ts";
import { isIdentifier, patched, refused, same, setEntries, unchanged, type MutationOutcome } from "../../🧰️support/🟦️.ts";

export function diff(payload: SetParameterSpec, base: RewritingArtifact): MutationOutcome {
  const { parameter } = payload;
  if (!isIdentifier(parameter.name)) return refused("mutation.invariant");
  if (same(base.rule.parameters.find((row) => row.name === parameter.name), parameter)) return unchanged();
  return patched({ parameters: setEntries([[parameter.name, parameter]]) });
}
