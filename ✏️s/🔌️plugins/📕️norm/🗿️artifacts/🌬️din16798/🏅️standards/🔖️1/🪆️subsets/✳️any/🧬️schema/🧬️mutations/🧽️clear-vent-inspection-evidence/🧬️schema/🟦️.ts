/** 🧽️ `clear-vent-inspection-evidence` wire twin: the leaf payload `ClearVentInspectionEvidence`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearVentInspectionEvidence {
  ventId: string;
}

export const parseClearVentInspectionEvidence: NormWireReader<ClearVentInspectionEvidence> = normWireObject<ClearVentInspectionEvidence>({ ventId: normWireRequired(normWireString) });
