/** ⬇ `change-falling-assumed-force` wire twin: the leaf payload `ChangeFallingAssumedForce`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFallingAssumedForce {
  id: string;
  newAssumedForce: number;
}

export const parseChangeFallingAssumedForce: NormWireReader<ChangeFallingAssumedForce> = normWireObject<ChangeFallingAssumedForce>({ id: normWireRequired(normWireString), newAssumedForce: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
