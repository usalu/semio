/** 🛢️ `change-silo-length` wire twin: the leaf payload `ChangeSiloLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeSiloLength {
  id: string;
  newLength: number;
}

export const parseChangeSiloLength: NormWireReader<ChangeSiloLength> = normWireObject<ChangeSiloLength>({ id: normWireRequired(normWireString), newLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
