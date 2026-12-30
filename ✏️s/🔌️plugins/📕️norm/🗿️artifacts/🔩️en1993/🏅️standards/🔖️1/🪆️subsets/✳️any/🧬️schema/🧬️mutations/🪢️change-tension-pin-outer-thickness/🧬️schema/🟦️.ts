/** 🪢️ `change-tension-pin-outer-thickness` wire twin: the leaf payload `ChangeTensionPinOuterThickness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTensionPinOuterThickness {
  id: string;
  newPinOuterThickness: number;
}

export const parseChangeTensionPinOuterThickness: NormWireReader<ChangeTensionPinOuterThickness> = normWireObject<ChangeTensionPinOuterThickness>({ id: normWireRequired(normWireString), newPinOuterThickness: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
