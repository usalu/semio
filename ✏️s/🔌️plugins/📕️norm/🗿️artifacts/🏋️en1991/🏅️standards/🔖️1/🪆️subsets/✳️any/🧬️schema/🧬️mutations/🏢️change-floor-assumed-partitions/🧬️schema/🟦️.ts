/** 🏢 `change-floor-assumed-partitions` wire twin: the leaf payload `ChangeFloorAssumedPartitions`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFloorAssumedPartitions {
  id: string;
  newAssumedPartitions: number;
}

export const parseChangeFloorAssumedPartitions: NormWireReader<ChangeFloorAssumedPartitions> = normWireObject<ChangeFloorAssumedPartitions>({ id: normWireRequired(normWireString), newAssumedPartitions: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
