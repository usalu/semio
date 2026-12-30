/** 🌡️ `change-assumed-delta-t` wire twin: the leaf payload `ChangeAssumedDeltaT`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAssumedDeltaT {
  newAssumedDeltaT: number;
}

export const parseChangeAssumedDeltaT: NormWireReader<ChangeAssumedDeltaT> = normWireObject<ChangeAssumedDeltaT>({ newAssumedDeltaT: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
