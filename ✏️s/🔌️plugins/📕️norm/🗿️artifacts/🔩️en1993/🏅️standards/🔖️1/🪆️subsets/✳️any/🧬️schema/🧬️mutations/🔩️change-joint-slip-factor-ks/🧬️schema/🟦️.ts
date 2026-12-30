/** 🔩️ `change-joint-slip-factor-ks` wire twin: the leaf payload `ChangeJointSlipFactorKs`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeJointSlipFactorKs {
  id: string;
  newSlipFactorKs: number;
}

export const parseChangeJointSlipFactorKs: NormWireReader<ChangeJointSlipFactorKs> = normWireObject<ChangeJointSlipFactorKs>({ id: normWireRequired(normWireString), newSlipFactorKs: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
