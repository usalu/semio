/** ⚙ `change-rotating-machine-frequency` wire twin: the leaf payload `ChangeRotatingMachineFrequency`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeRotatingMachineFrequency {
  id: string;
  newFrequency: number;
}

export const parseChangeRotatingMachineFrequency: NormWireReader<ChangeRotatingMachineFrequency> = normWireObject<ChangeRotatingMachineFrequency>({ id: normWireRequired(normWireString), newFrequency: normWireRequired(normWireRange(normWireNumber, {"exclusiveMinimum":0})) });
