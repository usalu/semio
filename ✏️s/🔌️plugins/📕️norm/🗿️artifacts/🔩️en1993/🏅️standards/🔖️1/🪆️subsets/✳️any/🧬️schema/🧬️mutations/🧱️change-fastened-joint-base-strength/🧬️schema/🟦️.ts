/** 🧱️ `change-fastened-joint-base-strength` wire twin: the leaf payload `ChangeFastenedJointBaseStrength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFastenedJointBaseStrength {
  id: string;
  newBaseStrength: number;
}

export const parseChangeFastenedJointBaseStrength: NormWireReader<ChangeFastenedJointBaseStrength> = normWireObject<ChangeFastenedJointBaseStrength>({ id: normWireRequired(normWireString), newBaseStrength: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
