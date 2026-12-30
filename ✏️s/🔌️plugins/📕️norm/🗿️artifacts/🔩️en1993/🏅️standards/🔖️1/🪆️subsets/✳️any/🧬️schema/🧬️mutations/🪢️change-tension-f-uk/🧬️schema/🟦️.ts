/** 🪢️ `change-tension-f-uk` wire twin: the leaf payload `ChangeTensionFUk`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTensionFUk {
  id: string;
  newFUk: number;
}

export const parseChangeTensionFUk: NormWireReader<ChangeTensionFUk> = normWireObject<ChangeTensionFUk>({ id: normWireRequired(normWireString), newFUk: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
