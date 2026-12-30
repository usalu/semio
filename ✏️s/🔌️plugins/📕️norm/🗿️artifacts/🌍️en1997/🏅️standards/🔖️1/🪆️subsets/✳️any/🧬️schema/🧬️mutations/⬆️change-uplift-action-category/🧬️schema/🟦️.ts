/** 🏛️ `change-uplift-action-category` wire twin: the leaf payload `ChangeUpliftActionCategory`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type VariableActionCategory, parseVariableActionCategory } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeUpliftActionCategory {
  mutation: "changeUpliftActionCategory";
  upliftCaseId: string;
  id: string;
  newCategory: VariableActionCategory;
}

export const parseChangeUpliftActionCategory: NormWireReader<ChangeUpliftActionCategory> = normWireObject<ChangeUpliftActionCategory>({ mutation: normWireRequired(normWireLiteral("changeUpliftActionCategory")), upliftCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newCategory: normWireRequired(parseVariableActionCategory) });
