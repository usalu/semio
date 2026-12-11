/** 🗂️ `change-vent-inspection-evidence` wire twin: the leaf payload `ChangeVentInspectionEvidence`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Din16798VentilationInspectionEvidence, parseDin16798VentilationInspectionEvidence } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeVentInspectionEvidence {
  ventId: string;
  newInspectionEvidence: Din16798VentilationInspectionEvidence;
}

export const parseChangeVentInspectionEvidence: NormWireReader<ChangeVentInspectionEvidence> = normWireObject<ChangeVentInspectionEvidence>({ ventId: normWireRequired(normWireString), newInspectionEvidence: normWireRequired(parseDin16798VentilationInspectionEvidence) });
