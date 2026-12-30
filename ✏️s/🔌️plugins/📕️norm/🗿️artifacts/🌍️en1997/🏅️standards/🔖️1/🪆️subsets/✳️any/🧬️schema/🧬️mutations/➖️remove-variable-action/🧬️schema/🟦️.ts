/** ➖ `remove-variable-action` wire twin: the leaf payload `RemoveVariableAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface RemoveVariableAction {
  mutation: "removeVariableAction";
  footingId: string;
  loadCaseId: string;
  index: number;
}

export const parseRemoveVariableAction: NormWireReader<RemoveVariableAction> = normWireObject<RemoveVariableAction>({ mutation: normWireRequired(normWireLiteral("removeVariableAction")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
