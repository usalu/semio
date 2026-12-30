/** 🔩️ `change-joint-stiffness-ratio` wire twin: the leaf payload `ChangeJointStiffnessRatio`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointStiffnessRatio {
  id: string;
  newStiffnessRatio: number;
}

export const parseChangeJointStiffnessRatio: NormWireReader<ChangeJointStiffnessRatio> = normWireObject<ChangeJointStiffnessRatio>({ id: normWireRequired(normWireString), newStiffnessRatio: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
