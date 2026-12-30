/** 🪜️ `change-built-up-chord-depth` wire twin: the leaf payload `ChangeBuiltUpChordDepth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBuiltUpChordDepth {
  id: string;
  newChordDepth: number;
}

export const parseChangeBuiltUpChordDepth: NormWireReader<ChangeBuiltUpChordDepth> = normWireObject<ChangeBuiltUpChordDepth>({ id: normWireRequired(normWireString), newChordDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
