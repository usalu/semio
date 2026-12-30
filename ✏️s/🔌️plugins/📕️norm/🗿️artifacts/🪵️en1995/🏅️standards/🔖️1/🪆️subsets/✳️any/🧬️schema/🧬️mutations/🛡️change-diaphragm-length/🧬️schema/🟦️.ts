/** 🛡️ `change-diaphragm-length` wire twin: the leaf payload `ChangeDiaphragmLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeDiaphragmLength {
  diaphragmId: string;
  newValue: number;
}

export const parseChangeDiaphragmLength: NormWireReader<ChangeDiaphragmLength> = normWireObject<ChangeDiaphragmLength>({ diaphragmId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
