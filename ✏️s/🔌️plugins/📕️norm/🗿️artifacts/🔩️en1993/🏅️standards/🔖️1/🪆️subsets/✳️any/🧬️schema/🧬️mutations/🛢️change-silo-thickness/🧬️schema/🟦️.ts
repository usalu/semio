/** 🛢️ `change-silo-thickness` wire twin: the leaf payload `ChangeSiloThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeSiloThickness {
  id: string;
  newThickness: number;
}

export const parseChangeSiloThickness: NormWireReader<ChangeSiloThickness> = normWireObject<ChangeSiloThickness>({ id: normWireRequired(normWireString), newThickness: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
