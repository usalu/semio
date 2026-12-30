/** 🏛️ `change-variable-action-moment` wire twin: the leaf payload `ChangeVariableActionMoment`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeVariableActionMoment {
  mutation: "changeVariableActionMoment";
  footingId: string;
  loadCaseId: string;
  id: string;
  newMoment: number;
}

export const parseChangeVariableActionMoment: NormWireReader<ChangeVariableActionMoment> = normWireObject<ChangeVariableActionMoment>({ mutation: normWireRequired(normWireLiteral("changeVariableActionMoment")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newMoment: normWireRequired(normWireNumber) });
