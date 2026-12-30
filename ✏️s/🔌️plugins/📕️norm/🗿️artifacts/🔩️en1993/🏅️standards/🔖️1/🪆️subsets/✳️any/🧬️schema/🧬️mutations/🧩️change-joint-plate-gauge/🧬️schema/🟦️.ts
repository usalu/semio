/** 🧩️ `change-joint-plate-gauge` wire twin: the leaf payload `ChangeJointPlateGauge`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointPlateGauge {
  id: string;
  newGauge: number;
}

export const parseChangeJointPlateGauge: NormWireReader<ChangeJointPlateGauge> = normWireObject<ChangeJointPlateGauge>({ id: normWireRequired(normWireString), newGauge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
