/** 🧱️ `change-plated-shear-force` wire twin: the leaf payload `ChangePlatedShearForce`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedShearForce {
  id: string;
  newShearForce: number;
}

export const parseChangePlatedShearForce: NormWireReader<ChangePlatedShearForce> = normWireObject<ChangePlatedShearForce>({ id: normWireRequired(normWireString), newShearForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
