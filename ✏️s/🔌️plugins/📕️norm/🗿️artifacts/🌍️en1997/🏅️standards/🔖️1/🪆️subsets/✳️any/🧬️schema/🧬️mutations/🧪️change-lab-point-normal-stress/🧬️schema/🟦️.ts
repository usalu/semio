/** 🧪️ `change-lab-point-normal-stress` wire twin: the leaf payload `ChangeLabPointNormalStress`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeLabPointNormalStress {
  mutation: "changeLabPointNormalStress";
  labTestId: string;
  id: string;
  newNormalStress: number;
}

export const parseChangeLabPointNormalStress: NormWireReader<ChangeLabPointNormalStress> = normWireObject<ChangeLabPointNormalStress>({ mutation: normWireRequired(normWireLiteral("changeLabPointNormalStress")), labTestId: normWireRequired(normWireString), id: normWireRequired(normWireString), newNormalStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
