/** 🏛️ `change-variable-action-category` wire twin: the leaf payload `ChangeVariableActionCategory`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type VariableActionCategory, parseVariableActionCategory } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeVariableActionCategory {
  mutation: "changeVariableActionCategory";
  footingId: string;
  loadCaseId: string;
  id: string;
  newCategory: VariableActionCategory;
}

export const parseChangeVariableActionCategory: NormWireReader<ChangeVariableActionCategory> = normWireObject<ChangeVariableActionCategory>({ mutation: normWireRequired(normWireLiteral("changeVariableActionCategory")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newCategory: normWireRequired(parseVariableActionCategory) });
