/** ➖ `remove-uplift-action` wire twin: the leaf payload `RemoveUpliftAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface RemoveUpliftAction {
  mutation: "removeUpliftAction";
  upliftCaseId: string;
  index: number;
}

export const parseRemoveUpliftAction: NormWireReader<RemoveUpliftAction> = normWireObject<RemoveUpliftAction>({ mutation: normWireRequired(normWireLiteral("removeUpliftAction")), upliftCaseId: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
