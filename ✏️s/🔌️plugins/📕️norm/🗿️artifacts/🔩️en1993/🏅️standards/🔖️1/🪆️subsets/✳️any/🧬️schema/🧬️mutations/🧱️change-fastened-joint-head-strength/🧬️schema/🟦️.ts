/** 🧱️ `change-fastened-joint-head-strength` wire twin: the leaf payload `ChangeFastenedJointHeadStrength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFastenedJointHeadStrength {
  id: string;
  newHeadStrength: number;
}

export const parseChangeFastenedJointHeadStrength: NormWireReader<ChangeFastenedJointHeadStrength> = normWireObject<ChangeFastenedJointHeadStrength>({ id: normWireRequired(normWireString), newHeadStrength: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
