/** ⚗️ `change-material-fy` wire twin: the leaf payload `ChangeMaterialFy`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMaterialFy {
  id: string;
  newFy: number;
}

export const parseChangeMaterialFy: NormWireReader<ChangeMaterialFy> = normWireObject<ChangeMaterialFy>({ id: normWireRequired(normWireString), newFy: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
