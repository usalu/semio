/** 🧱️ `change-buckling-length-beam-stiffness-b` wire twin: the leaf payload `ChangeBucklingLengthBeamStiffnessB`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBucklingLengthBeamStiffnessB {
  id: string;
  newBeamStiffnessB: number;
}

export const parseChangeBucklingLengthBeamStiffnessB: NormWireReader<ChangeBucklingLengthBeamStiffnessB> = normWireObject<ChangeBucklingLengthBeamStiffnessB>({ id: normWireRequired(normWireString), newBeamStiffnessB: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
