/** ⚙ `change-fatigue-model-assumed-udl` wire twin: the leaf payload `ChangeFatigueModelAssumedUdl`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFatigueModelAssumedUdl {
  id: string;
  newAssumedUdl: number;
}

export const parseChangeFatigueModelAssumedUdl: NormWireReader<ChangeFatigueModelAssumedUdl> = normWireObject<ChangeFatigueModelAssumedUdl>({ id: normWireRequired(normWireString), newAssumedUdl: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
