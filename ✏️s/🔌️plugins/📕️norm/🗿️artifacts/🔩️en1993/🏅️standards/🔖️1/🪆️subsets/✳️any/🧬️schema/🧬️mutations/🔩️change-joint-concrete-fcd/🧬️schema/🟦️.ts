/** 🔩️ `change-joint-concrete-fcd` wire twin: the leaf payload `ChangeJointConcreteFcd`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointConcreteFcd {
  id: string;
  newConcreteFcd: number;
}

export const parseChangeJointConcreteFcd: NormWireReader<ChangeJointConcreteFcd> = normWireObject<ChangeJointConcreteFcd>({ id: normWireRequired(normWireString), newConcreteFcd: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
