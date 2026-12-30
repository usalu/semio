/** 🏛️ `change-variable-action-horizontal` wire twin: the leaf payload `ChangeVariableActionHorizontal`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeVariableActionHorizontal {
  mutation: "changeVariableActionHorizontal";
  footingId: string;
  loadCaseId: string;
  id: string;
  newHorizontal: number;
}

export const parseChangeVariableActionHorizontal: NormWireReader<ChangeVariableActionHorizontal> = normWireObject<ChangeVariableActionHorizontal>({ mutation: normWireRequired(normWireLiteral("changeVariableActionHorizontal")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newHorizontal: normWireRequired(normWireNumber) });
