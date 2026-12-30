/** 🏗️ `change-stage-assumed-qk` wire twin: the leaf payload `ChangeStageAssumedQk`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeStageAssumedQk {
  id: string;
  newAssumedQk: number;
}

export const parseChangeStageAssumedQk: NormWireReader<ChangeStageAssumedQk> = normWireObject<ChangeStageAssumedQk>({ id: normWireRequired(normWireString), newAssumedQk: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
