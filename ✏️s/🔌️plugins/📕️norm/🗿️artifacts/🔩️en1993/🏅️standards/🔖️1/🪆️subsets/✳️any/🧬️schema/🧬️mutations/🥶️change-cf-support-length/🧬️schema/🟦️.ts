/** 🥶️ `change-cf-support-length` wire twin: the leaf payload `ChangeCfSupportLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeCfSupportLength {
  id: string;
  newSupportLength: number;
}

export const parseChangeCfSupportLength: NormWireReader<ChangeCfSupportLength> = normWireObject<ChangeCfSupportLength>({ id: normWireRequired(normWireString), newSupportLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
