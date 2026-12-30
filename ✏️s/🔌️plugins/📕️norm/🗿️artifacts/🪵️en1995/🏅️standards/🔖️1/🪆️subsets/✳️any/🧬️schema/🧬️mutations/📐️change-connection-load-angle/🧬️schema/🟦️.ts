/** 📐️ `change-connection-load-angle` wire twin: the leaf payload `ChangeConnectionLoadAngle`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeConnectionLoadAngle {
  connectionId: string;
  newValue: number;
}

export const parseChangeConnectionLoadAngle: NormWireReader<ChangeConnectionLoadAngle> = normWireObject<ChangeConnectionLoadAngle>({ connectionId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireNumber, {"minimum":0,"maximum":1.5707963267948966})) });
