/** ↔️ `change-wall-length` wire twin: the leaf payload `ChangeWallLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeWallLength {
  id: string;
  newLengthM: number;
}

export const parseChangeWallLength: NormWireReader<ChangeWallLength> = normWireObject<ChangeWallLength>({ id: normWireRequired(normWireString), newLengthM: normWireRequired(normWireRange(normWireNumber, {"maximum":10000,"exclusiveMinimum":0})) });
