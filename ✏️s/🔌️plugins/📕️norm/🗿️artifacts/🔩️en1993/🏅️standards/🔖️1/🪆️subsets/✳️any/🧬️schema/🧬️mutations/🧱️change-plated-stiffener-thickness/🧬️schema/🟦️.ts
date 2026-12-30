/** 🧱️ `change-plated-stiffener-thickness` wire twin: the leaf payload `ChangePlatedStiffenerThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedStiffenerThickness {
  id: string;
  newStiffenerThickness: number;
}

export const parseChangePlatedStiffenerThickness: NormWireReader<ChangePlatedStiffenerThickness> = normWireObject<ChangePlatedStiffenerThickness>({ id: normWireRequired(normWireString), newStiffenerThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
