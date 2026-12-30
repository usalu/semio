/** 🔩️ `change-joint-plate-fu` wire twin: the leaf payload `ChangeJointPlateFu`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointPlateFu {
  id: string;
  newPlateFu: number;
}

export const parseChangeJointPlateFu: NormWireReader<ChangeJointPlateFu> = normWireObject<ChangeJointPlateFu>({ id: normWireRequired(normWireString), newPlateFu: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
