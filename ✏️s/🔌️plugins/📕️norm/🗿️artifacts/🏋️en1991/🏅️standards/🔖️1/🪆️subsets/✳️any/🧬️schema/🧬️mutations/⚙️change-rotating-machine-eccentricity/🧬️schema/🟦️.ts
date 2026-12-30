/** ⚙ `change-rotating-machine-eccentricity` wire twin: the leaf payload `ChangeRotatingMachineEccentricity`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeRotatingMachineEccentricity {
  id: string;
  newEccentricity: number;
}

export const parseChangeRotatingMachineEccentricity: NormWireReader<ChangeRotatingMachineEccentricity> = normWireObject<ChangeRotatingMachineEccentricity>({ id: normWireRequired(normWireString), newEccentricity: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
