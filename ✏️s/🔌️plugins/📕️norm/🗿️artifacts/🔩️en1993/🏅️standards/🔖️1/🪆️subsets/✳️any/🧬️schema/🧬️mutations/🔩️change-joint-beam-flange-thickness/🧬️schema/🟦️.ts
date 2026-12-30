/** 🔩️ `change-joint-beam-flange-thickness` wire twin: the leaf payload `ChangeJointBeamFlangeThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointBeamFlangeThickness {
  id: string;
  newBeamFlangeThickness: number;
}

export const parseChangeJointBeamFlangeThickness: NormWireReader<ChangeJointBeamFlangeThickness> = normWireObject<ChangeJointBeamFlangeThickness>({ id: normWireRequired(normWireString), newBeamFlangeThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
