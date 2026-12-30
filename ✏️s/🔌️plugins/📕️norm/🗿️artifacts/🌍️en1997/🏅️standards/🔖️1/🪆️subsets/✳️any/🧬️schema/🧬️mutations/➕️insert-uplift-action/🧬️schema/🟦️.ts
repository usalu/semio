/** ➕ `insert-uplift-action` wire twin: the leaf payload `InsertUpliftAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1997UpliftVariableAction, parseEn1997UpliftVariableAction } from "../../../📸️snapshot/🟦️.ts";

export interface InsertUpliftAction {
  mutation: "insertUpliftAction";
  upliftCaseId: string;
  index: number;
  upliftAction: En1997UpliftVariableAction;
}

export const parseInsertUpliftAction: NormWireReader<InsertUpliftAction> = normWireObject<InsertUpliftAction>({ mutation: normWireRequired(normWireLiteral("insertUpliftAction")), upliftCaseId: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), upliftAction: normWireRequired(parseEn1997UpliftVariableAction) });
