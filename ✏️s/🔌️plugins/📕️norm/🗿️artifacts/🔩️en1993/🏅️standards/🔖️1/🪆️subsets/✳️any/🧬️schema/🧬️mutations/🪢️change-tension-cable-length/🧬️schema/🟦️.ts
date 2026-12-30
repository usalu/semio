/** 🪢️ `change-tension-cable-length` wire twin: the leaf payload `ChangeTensionCableLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTensionCableLength {
  id: string;
  newCableLength: number;
}

export const parseChangeTensionCableLength: NormWireReader<ChangeTensionCableLength> = normWireObject<ChangeTensionCableLength>({ id: normWireRequired(normWireString), newCableLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
