/** 🧩️ `change-joint-plate-plate-width` wire twin: the leaf payload `ChangeJointPlatePlateWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointPlatePlateWidth {
  id: string;
  newPlateWidth: number;
}

export const parseChangeJointPlatePlateWidth: NormWireReader<ChangeJointPlatePlateWidth> = normWireObject<ChangeJointPlatePlateWidth>({ id: normWireRequired(normWireString), newPlateWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
