/** 🧱️ `change-fastened-joint-washer-diameter` wire twin: the leaf payload `ChangeFastenedJointWasherDiameter`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFastenedJointWasherDiameter {
  id: string;
  newWasherDiameter: number;
}

export const parseChangeFastenedJointWasherDiameter: NormWireReader<ChangeFastenedJointWasherDiameter> = normWireObject<ChangeFastenedJointWasherDiameter>({ id: normWireRequired(normWireString), newWasherDiameter: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
