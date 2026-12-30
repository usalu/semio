/** 🧱️ `change-plated-stiff-flange-width` wire twin: the leaf payload `ChangePlatedStiffFlangeWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedStiffFlangeWidth {
  id: string;
  newStiffenerFlangeWidth: number;
}

export const parseChangePlatedStiffFlangeWidth: NormWireReader<ChangePlatedStiffFlangeWidth> = normWireObject<ChangePlatedStiffFlangeWidth>({ id: normWireRequired(normWireString), newStiffenerFlangeWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
