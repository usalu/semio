/** ⚙ `change-rail-load-group-assumed-axle-load` wire twin: the leaf payload `ChangeRailLoadGroupAssumedAxleLoad`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeRailLoadGroupAssumedAxleLoad {
  id: string;
  newAssumedAxleLoad: number;
}

export const parseChangeRailLoadGroupAssumedAxleLoad: NormWireReader<ChangeRailLoadGroupAssumedAxleLoad> = normWireObject<ChangeRailLoadGroupAssumedAxleLoad>({ id: normWireRequired(normWireString), newAssumedAxleLoad: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
