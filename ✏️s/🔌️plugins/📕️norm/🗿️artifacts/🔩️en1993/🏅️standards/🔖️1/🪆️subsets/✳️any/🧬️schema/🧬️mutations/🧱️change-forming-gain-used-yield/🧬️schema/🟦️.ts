/** 🧱️ `change-forming-gain-used-yield` wire twin: the leaf payload `ChangeFormingGainUsedYield`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFormingGainUsedYield {
  id: string;
  newUsedYield: number;
}

export const parseChangeFormingGainUsedYield: NormWireReader<ChangeFormingGainUsedYield> = normWireObject<ChangeFormingGainUsedYield>({ id: normWireRequired(normWireString), newUsedYield: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
