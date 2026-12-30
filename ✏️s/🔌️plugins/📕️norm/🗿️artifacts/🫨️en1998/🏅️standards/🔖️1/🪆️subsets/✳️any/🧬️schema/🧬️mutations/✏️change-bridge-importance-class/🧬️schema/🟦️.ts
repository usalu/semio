/** ✏️ `change-bridge-importance-class` wire twin: the leaf payload `ChangeBridgeImportanceClass`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeImportanceClass {
  mutation: "changeBridgeImportanceClass";
  id: string;
  newImportanceClass: number;
}

export const parseChangeBridgeImportanceClass: NormWireReader<ChangeBridgeImportanceClass> = normWireObject<ChangeBridgeImportanceClass>({ mutation: normWireRequired(normWireLiteral("changeBridgeImportanceClass")), id: normWireRequired(normWireString), newImportanceClass: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":3,"multipleOf":1})) });
