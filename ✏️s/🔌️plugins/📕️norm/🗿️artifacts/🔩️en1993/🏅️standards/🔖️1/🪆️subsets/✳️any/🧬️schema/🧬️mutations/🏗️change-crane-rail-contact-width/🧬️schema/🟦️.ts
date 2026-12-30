/** 🏗️ `change-crane-rail-contact-width` wire twin: the leaf payload `ChangeCraneRailContactWidth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeCraneRailContactWidth {
  id: string;
  newRailContactWidth: number;
}

export const parseChangeCraneRailContactWidth: NormWireReader<ChangeCraneRailContactWidth> = normWireObject<ChangeCraneRailContactWidth>({ id: normWireRequired(normWireString), newRailContactWidth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
