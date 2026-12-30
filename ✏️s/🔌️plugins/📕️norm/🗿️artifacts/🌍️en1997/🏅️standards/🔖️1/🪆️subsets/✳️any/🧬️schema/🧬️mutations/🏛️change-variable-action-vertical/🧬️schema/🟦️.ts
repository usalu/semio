/** 🏛️ `change-variable-action-vertical` wire twin: the leaf payload `ChangeVariableActionVertical`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeVariableActionVertical {
  mutation: "changeVariableActionVertical";
  footingId: string;
  loadCaseId: string;
  id: string;
  newVertical: number;
}

export const parseChangeVariableActionVertical: NormWireReader<ChangeVariableActionVertical> = normWireObject<ChangeVariableActionVertical>({ mutation: normWireRequired(normWireLiteral("changeVariableActionVertical")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newVertical: normWireRequired(normWireNumber) });
