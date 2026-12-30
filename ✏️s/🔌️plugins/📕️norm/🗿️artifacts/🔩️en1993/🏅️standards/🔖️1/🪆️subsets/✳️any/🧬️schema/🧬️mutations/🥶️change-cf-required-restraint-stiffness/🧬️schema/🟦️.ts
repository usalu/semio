/** 🥶️ `change-cf-required-restraint-stiffness` wire twin: the leaf payload `ChangeCfRequiredRestraintStiffness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeCfRequiredRestraintStiffness {
  id: string;
  newRequiredRestraintStiffness: number;
}

export const parseChangeCfRequiredRestraintStiffness: NormWireReader<ChangeCfRequiredRestraintStiffness> = normWireObject<ChangeCfRequiredRestraintStiffness>({ id: normWireRequired(normWireString), newRequiredRestraintStiffness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
