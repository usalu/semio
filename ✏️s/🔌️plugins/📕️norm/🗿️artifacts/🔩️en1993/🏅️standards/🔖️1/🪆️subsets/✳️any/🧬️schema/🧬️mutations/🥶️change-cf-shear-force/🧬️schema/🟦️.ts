/** 🥶️ `change-cf-shear-force` wire twin: the leaf payload `ChangeCfShearForce`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeCfShearForce {
  id: string;
  newShearForce: number;
}

export const parseChangeCfShearForce: NormWireReader<ChangeCfShearForce> = normWireObject<ChangeCfShearForce>({ id: normWireRequired(normWireString), newShearForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
