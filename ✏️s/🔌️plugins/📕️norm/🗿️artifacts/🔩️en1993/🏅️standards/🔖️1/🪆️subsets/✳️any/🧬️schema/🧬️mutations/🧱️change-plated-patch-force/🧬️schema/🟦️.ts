/** 🧱️ `change-plated-patch-force` wire twin: the leaf payload `ChangePlatedPatchForce`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedPatchForce {
  id: string;
  newPatchForce: number;
}

export const parseChangePlatedPatchForce: NormWireReader<ChangePlatedPatchForce> = normWireObject<ChangePlatedPatchForce>({ id: normWireRequired(normWireString), newPatchForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
