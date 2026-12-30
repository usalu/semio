/** 🧱️ `change-plated-equivalent-span` wire twin: the leaf payload `ChangePlatedEquivalentSpan`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePlatedEquivalentSpan {
  id: string;
  newEquivalentSpan: number;
}

export const parseChangePlatedEquivalentSpan: NormWireReader<ChangePlatedEquivalentSpan> = normWireObject<ChangePlatedEquivalentSpan>({ id: normWireRequired(normWireString), newEquivalentSpan: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
