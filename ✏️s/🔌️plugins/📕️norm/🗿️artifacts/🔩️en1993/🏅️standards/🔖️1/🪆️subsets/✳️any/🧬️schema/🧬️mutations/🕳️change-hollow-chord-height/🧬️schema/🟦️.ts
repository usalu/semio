/** 🕳️ `change-hollow-chord-height` wire twin: the leaf payload `ChangeHollowChordHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeHollowChordHeight {
  id: string;
  newChordHeight: number;
}

export const parseChangeHollowChordHeight: NormWireReader<ChangeHollowChordHeight> = normWireObject<ChangeHollowChordHeight>({ id: normWireRequired(normWireString), newChordHeight: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
