/** 🗼️ `change-tower-k-factor` wire twin: the leaf payload `ChangeTowerKFactor`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTowerKFactor {
  id: string;
  newKFactor: number;
}

export const parseChangeTowerKFactor: NormWireReader<ChangeTowerKFactor> = normWireObject<ChangeTowerKFactor>({ id: normWireRequired(normWireString), newKFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
