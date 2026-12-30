/** 🔩️ `change-joint-column-moment-resistance` wire twin: the leaf payload `ChangeJointColumnMomentResistance`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointColumnMomentResistance {
  id: string;
  newColumnMomentResistance: number;
}

export const parseChangeJointColumnMomentResistance: NormWireReader<ChangeJointColumnMomentResistance> = normWireObject<ChangeJointColumnMomentResistance>({ id: normWireRequired(normWireString), newColumnMomentResistance: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
