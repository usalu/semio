/** 📏️ `change-member-torque-position` wire twin: the leaf payload `ChangeMemberTorquePosition`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberTorquePosition {
  id: string;
  newTorquePosition: number;
}

export const parseChangeMemberTorquePosition: NormWireReader<ChangeMemberTorquePosition> = normWireObject<ChangeMemberTorquePosition>({ id: normWireRequired(normWireString), newTorquePosition: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1})) });
