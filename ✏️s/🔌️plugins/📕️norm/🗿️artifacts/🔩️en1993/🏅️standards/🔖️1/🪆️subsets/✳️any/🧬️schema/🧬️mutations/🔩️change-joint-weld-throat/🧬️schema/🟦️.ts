/** 🔩️ `change-joint-weld-throat` wire twin: the leaf payload `ChangeJointWeldThroat`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointWeldThroat {
  id: string;
  newWeldThroat: number;
}

export const parseChangeJointWeldThroat: NormWireReader<ChangeJointWeldThroat> = normWireObject<ChangeJointWeldThroat>({ id: normWireRequired(normWireString), newWeldThroat: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
