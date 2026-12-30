/** ✖️ `change-bracing-brace-width` wire twin: the leaf payload `ChangeBracingBraceWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBracingBraceWidth {
  bracingId: string;
  newValue: number;
}

export const parseChangeBracingBraceWidth: NormWireReader<ChangeBracingBraceWidth> = normWireObject<ChangeBracingBraceWidth>({ bracingId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
