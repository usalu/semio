/** ➕ `insert-pile-action` wire twin: the leaf payload `InsertPileAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1997PileVariableAction, parseEn1997PileVariableAction } from "../../../📸️snapshot/🟦️.ts";

export interface InsertPileAction {
  mutation: "insertPileAction";
  pileId: string;
  index: number;
  pileAction: En1997PileVariableAction;
}

export const parseInsertPileAction: NormWireReader<InsertPileAction> = normWireObject<InsertPileAction>({ mutation: normWireRequired(normWireLiteral("insertPileAction")), pileId: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), pileAction: normWireRequired(parseEn1997PileVariableAction) });
