/** 🏛️ `change-uplift-action-destabilizing` wire twin: the leaf payload `ChangeUpliftActionDestabilizing`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeUpliftActionDestabilizing {
  mutation: "changeUpliftActionDestabilizing";
  upliftCaseId: string;
  id: string;
  newDestabilizing: number;
}

export const parseChangeUpliftActionDestabilizing: NormWireReader<ChangeUpliftActionDestabilizing> = normWireObject<ChangeUpliftActionDestabilizing>({ mutation: normWireRequired(normWireLiteral("changeUpliftActionDestabilizing")), upliftCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newDestabilizing: normWireRequired(normWireNumber) });
