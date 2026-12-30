/** 🧱️ `change-panel-load-duration` wire twin: the leaf payload `ChangePanelLoadDuration`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type LoadDurationClass, parseLoadDurationClass } from "../../../📸️snapshot/🟦️.ts";

export interface ChangePanelLoadDuration {
  panelId: string;
  newValue: LoadDurationClass;
}

export const parseChangePanelLoadDuration: NormWireReader<ChangePanelLoadDuration> = normWireObject<ChangePanelLoadDuration>({ panelId: normWireRequired(normWireString), newValue: normWireRequired(parseLoadDurationClass) });
