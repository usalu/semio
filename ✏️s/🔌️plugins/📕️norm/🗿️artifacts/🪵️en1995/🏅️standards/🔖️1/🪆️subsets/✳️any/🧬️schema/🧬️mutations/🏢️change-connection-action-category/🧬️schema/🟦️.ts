/** 🏢️ `change-connection-action-category` wire twin: the leaf payload `ChangeConnectionActionCategory`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type ImposedCategory, parseImposedCategory } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeConnectionActionCategory {
  connectionId: string;
  actionId: string;
  newValue: ImposedCategory;
}

export const parseChangeConnectionActionCategory: NormWireReader<ChangeConnectionActionCategory> = normWireObject<ChangeConnectionActionCategory>({ connectionId: normWireRequired(normWireString), actionId: normWireRequired(normWireString), newValue: normWireRequired(parseImposedCategory) });
