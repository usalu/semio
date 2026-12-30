/** 🔺️ `change-truss-chord-depth` wire twin: the leaf payload `ChangeTrussChordDepth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTrussChordDepth {
  trussId: string;
  newValue: number;
}

export const parseChangeTrussChordDepth: NormWireReader<ChangeTrussChordDepth> = normWireObject<ChangeTrussChordDepth>({ trussId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
