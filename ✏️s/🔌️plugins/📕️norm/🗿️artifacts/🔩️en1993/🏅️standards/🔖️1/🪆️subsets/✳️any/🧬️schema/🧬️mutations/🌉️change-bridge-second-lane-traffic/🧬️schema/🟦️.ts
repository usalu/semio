/** 🌉️ `change-bridge-second-lane-traffic` wire twin: the leaf payload `ChangeBridgeSecondLaneTraffic`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeSecondLaneTraffic {
  id: string;
  newSecondLaneTraffic: number;
}

export const parseChangeBridgeSecondLaneTraffic: NormWireReader<ChangeBridgeSecondLaneTraffic> = normWireObject<ChangeBridgeSecondLaneTraffic>({ id: normWireRequired(normWireString), newSecondLaneTraffic: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
