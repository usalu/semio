/** 🧱️ `change-fastened-joint-gauge` wire twin: the leaf payload `ChangeFastenedJointGauge`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFastenedJointGauge {
  id: string;
  newGauge: number;
}

export const parseChangeFastenedJointGauge: NormWireReader<ChangeFastenedJointGauge> = normWireObject<ChangeFastenedJointGauge>({ id: normWireRequired(normWireString), newGauge: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
