/** 🏛️ `change-pile-action-category` wire twin: the leaf payload `ChangePileActionCategory`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type VariableActionCategory, parseVariableActionCategory } from "../../../📸️snapshot/🟦️.ts";

export interface ChangePileActionCategory {
  mutation: "changePileActionCategory";
  pileId: string;
  id: string;
  newCategory: VariableActionCategory;
}

export const parseChangePileActionCategory: NormWireReader<ChangePileActionCategory> = normWireObject<ChangePileActionCategory>({ mutation: normWireRequired(normWireLiteral("changePileActionCategory")), pileId: normWireRequired(normWireString), id: normWireRequired(normWireString), newCategory: normWireRequired(parseVariableActionCategory) });
