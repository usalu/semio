/** 🪢️ `change-tension-fk` wire twin: the leaf payload `ChangeTensionFk`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTensionFk {
  id: string;
  newFK: number;
}

export const parseChangeTensionFk: NormWireReader<ChangeTensionFk> = normWireObject<ChangeTensionFk>({ id: normWireRequired(normWireString), newFK: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
