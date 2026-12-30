/** 🧱️ `change-plated-stiffener-flange-width` wire twin: the leaf payload `ChangePlatedStiffenerFlangeWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedStiffenerFlangeWidth {
  id: string;
  newStiffenerFlangeWidth: number;
}

export const parseChangePlatedStiffenerFlangeWidth: NormWireReader<ChangePlatedStiffenerFlangeWidth> = normWireObject<ChangePlatedStiffenerFlangeWidth>({ id: normWireRequired(normWireString), newStiffenerFlangeWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
