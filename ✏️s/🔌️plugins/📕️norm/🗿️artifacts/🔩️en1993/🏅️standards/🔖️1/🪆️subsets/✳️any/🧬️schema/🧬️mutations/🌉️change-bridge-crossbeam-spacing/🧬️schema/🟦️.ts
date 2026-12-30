/** 🌉️ `change-bridge-crossbeam-spacing` wire twin: the leaf payload `ChangeBridgeCrossbeamSpacing`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeCrossbeamSpacing {
  id: string;
  newCrossbeamSpacing: number;
}

export const parseChangeBridgeCrossbeamSpacing: NormWireReader<ChangeBridgeCrossbeamSpacing> = normWireObject<ChangeBridgeCrossbeamSpacing>({ id: normWireRequired(normWireString), newCrossbeamSpacing: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
