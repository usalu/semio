/** 🪢️ `change-tension-rod-stress-area` wire twin: the leaf payload `ChangeTensionRodStressArea`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTensionRodStressArea {
  id: string;
  newRodStressArea: number;
}

export const parseChangeTensionRodStressArea: NormWireReader<ChangeTensionRodStressArea> = normWireObject<ChangeTensionRodStressArea>({ id: normWireRequired(normWireString), newRodStressArea: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
