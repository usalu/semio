/** 🗼️ `change-tower-lateral-force-coefficient` wire twin: the leaf payload `ChangeTowerLateralForceCoefficient`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTowerLateralForceCoefficient {
  id: string;
  newLateralForceCoefficient: number;
}

export const parseChangeTowerLateralForceCoefficient: NormWireReader<ChangeTowerLateralForceCoefficient> = normWireObject<ChangeTowerLateralForceCoefficient>({ id: normWireRequired(normWireString), newLateralForceCoefficient: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
