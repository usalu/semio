/** ↕️ `change-wall-height` wire twin: the leaf payload `ChangeWallHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeWallHeight {
  id: string;
  newHeightM: number;
}

export const parseChangeWallHeight: NormWireReader<ChangeWallHeight> = normWireObject<ChangeWallHeight>({ id: normWireRequired(normWireString), newHeightM: normWireRequired(normWireRange(normWireNumber, {"maximum":10000,"exclusiveMinimum":0})) });
