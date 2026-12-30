/** 🪵️ `change-pile-interlock-stiffness-factor` wire twin: the leaf payload `ChangePileInterlockStiffnessFactor`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileInterlockStiffnessFactor {
  id: string;
  newInterlockStiffnessFactor: number;
}

export const parseChangePileInterlockStiffnessFactor: NormWireReader<ChangePileInterlockStiffnessFactor> = normWireObject<ChangePileInterlockStiffnessFactor>({ id: normWireRequired(normWireString), newInterlockStiffnessFactor: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
