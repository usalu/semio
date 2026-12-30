/** 🏛️ `change-variable-action-lengthwise` wire twin: the leaf payload `ChangeVariableActionLengthwise`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeVariableActionLengthwise {
  mutation: "changeVariableActionLengthwise";
  footingId: string;
  loadCaseId: string;
  id: string;
  horizontalLengthwise: number | null;
  momentLengthwise: number | null;
}

export const parseChangeVariableActionLengthwise: NormWireReader<ChangeVariableActionLengthwise> = normWireObject<ChangeVariableActionLengthwise>({ mutation: normWireRequired(normWireLiteral("changeVariableActionLengthwise")), footingId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), horizontalLengthwise: normWireRequired(normWireNullable(normWireNumber)), momentLengthwise: normWireRequired(normWireNullable(normWireNumber)) });
