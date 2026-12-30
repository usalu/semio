/** 🏗️ `change-crane-dispersion` wire twin: the leaf payload `ChangeCraneDispersion`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeCraneDispersion {
  id: string;
  newDispersion: number;
}

export const parseChangeCraneDispersion: NormWireReader<ChangeCraneDispersion> = normWireObject<ChangeCraneDispersion>({ id: normWireRequired(normWireString), newDispersion: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
