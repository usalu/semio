/** ⬆️ `change-uplift-total-stress` wire twin: the leaf payload `ChangeUpliftTotalStress`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeUpliftTotalStress {
  mutation: "changeUpliftTotalStress";
  id: string;
  newTotalStress: number;
}

export const parseChangeUpliftTotalStress: NormWireReader<ChangeUpliftTotalStress> = normWireObject<ChangeUpliftTotalStress>({ mutation: normWireRequired(normWireLiteral("changeUpliftTotalStress")), id: normWireRequired(normWireString), newTotalStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
