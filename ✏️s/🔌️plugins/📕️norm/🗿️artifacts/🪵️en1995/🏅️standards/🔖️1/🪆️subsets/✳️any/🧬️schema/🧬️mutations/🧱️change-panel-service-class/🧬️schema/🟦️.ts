/** 🧱️ `change-panel-service-class` wire twin: the leaf payload `ChangePanelServiceClass`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePanelServiceClass {
  panelId: string;
  newValue: number;
}

export const parseChangePanelServiceClass: NormWireReader<ChangePanelServiceClass> = normWireObject<ChangePanelServiceClass>({ panelId: normWireRequired(normWireString), newValue: normWireRequired(normWireRange(normWireInteger, {"minimum":1,"maximum":3})) });
