/** 🧱️ `change-panel-span` wire twin: the leaf payload `ChangePanelSpan`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePanelSpan {
  panelId: string;
  newValue: number;
}

export const parseChangePanelSpan: NormWireReader<ChangePanelSpan> = normWireObject<ChangePanelSpan>({ panelId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
