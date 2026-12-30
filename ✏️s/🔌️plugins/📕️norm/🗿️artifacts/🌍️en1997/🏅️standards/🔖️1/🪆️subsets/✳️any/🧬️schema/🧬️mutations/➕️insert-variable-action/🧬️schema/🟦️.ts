/** ➕ `insert-variable-action` wire twin: the leaf payload `InsertVariableAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1997VariableAction, parseEn1997VariableAction } from "../../../📸️snapshot/🟦️.ts";

export interface InsertVariableAction {
  mutation: "insertVariableAction";
  footingId: string;
  loadCaseId: string;
  index: number;
  variableAction: En1997VariableAction;
}

export const parseInsertVariableAction: NormWireReader<InsertVariableAction> = normWireObject<InsertVariableAction>({ mutation: normWireRequired(normWireLiteral("insertVariableAction")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), variableAction: normWireRequired(parseEn1997VariableAction) });
