/** 🗼️ `change-tower-log-decrement` wire twin: the leaf payload `ChangeTowerLogDecrement`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTowerLogDecrement {
  id: string;
  newLogDecrement: number;
}

export const parseChangeTowerLogDecrement: NormWireReader<ChangeTowerLogDecrement> = normWireObject<ChangeTowerLogDecrement>({ id: normWireRequired(normWireString), newLogDecrement: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
