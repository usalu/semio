/** 🧱️ `change-plated-flange-fy` wire twin: the leaf payload `ChangePlatedFlangeFy`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedFlangeFy {
  id: string;
  newFlangeFy: number;
}

export const parseChangePlatedFlangeFy: NormWireReader<ChangePlatedFlangeFy> = normWireObject<ChangePlatedFlangeFy>({ id: normWireRequired(normWireString), newFlangeFy: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
