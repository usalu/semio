/** 🧪️ `change-lab-test-drainage-height` wire twin: the leaf payload `ChangeLabTestDrainageHeight`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeLabTestDrainageHeight {
  mutation: "changeLabTestDrainageHeight";
  id: string;
  newDrainageHeight: number;
}

export const parseChangeLabTestDrainageHeight: NormWireReader<ChangeLabTestDrainageHeight> = normWireObject<ChangeLabTestDrainageHeight>({ mutation: normWireRequired(normWireLiteral("changeLabTestDrainageHeight")), id: normWireRequired(normWireString), newDrainageHeight: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
