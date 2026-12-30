/** 🧱️ `change-fatigue-stress-thickness` wire twin: the leaf payload `ChangeFatigueStressThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFatigueStressThickness {
  id: string;
  newThickness: number;
}

export const parseChangeFatigueStressThickness: NormWireReader<ChangeFatigueStressThickness> = normWireObject<ChangeFatigueStressThickness>({ id: normWireRequired(normWireString), newThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
