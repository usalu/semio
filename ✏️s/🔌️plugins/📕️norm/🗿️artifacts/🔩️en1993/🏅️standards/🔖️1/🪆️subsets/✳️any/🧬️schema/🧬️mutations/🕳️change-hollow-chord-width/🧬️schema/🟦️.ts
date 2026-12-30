/** 🕳️ `change-hollow-chord-width` wire twin: the leaf payload `ChangeHollowChordWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeHollowChordWidth {
  id: string;
  newChordWidth: number;
}

export const parseChangeHollowChordWidth: NormWireReader<ChangeHollowChordWidth> = normWireObject<ChangeHollowChordWidth>({ id: normWireRequired(normWireString), newChordWidth: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
