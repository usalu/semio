/** 🚆 `change-derailment-assumed-force` wire twin: the leaf payload `ChangeDerailmentAssumedForce`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeDerailmentAssumedForce {
  id: string;
  newAssumedForce: number;
}

export const parseChangeDerailmentAssumedForce: NormWireReader<ChangeDerailmentAssumedForce> = normWireObject<ChangeDerailmentAssumedForce>({ id: normWireRequired(normWireString), newAssumedForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
