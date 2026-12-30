/** 🔄 `change-fatigue-detail-category` wire twin: the leaf payload `ChangeFatigueDetailCategory`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFatigueDetailCategory {
  mutation: "changeFatigueDetailCategory";
  id: string;
  newDetailCategory: number;
}

export const parseChangeFatigueDetailCategory: NormWireReader<ChangeFatigueDetailCategory> = normWireObject<ChangeFatigueDetailCategory>({ mutation: normWireRequired(normWireLiteral("changeFatigueDetailCategory")), id: normWireRequired(normWireString), newDetailCategory: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
