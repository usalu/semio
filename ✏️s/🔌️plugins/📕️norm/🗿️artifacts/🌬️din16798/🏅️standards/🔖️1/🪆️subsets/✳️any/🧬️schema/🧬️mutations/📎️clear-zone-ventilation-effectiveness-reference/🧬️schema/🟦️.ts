/** 📎️ `clear-zone-ventilation-effectiveness-reference` wire twin: the leaf payload `ClearZoneVentilationEffectivenessReference`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearZoneVentilationEffectivenessReference {
  zoneId: string;
}

export const parseClearZoneVentilationEffectivenessReference: NormWireReader<ClearZoneVentilationEffectivenessReference> = normWireObject<ClearZoneVentilationEffectivenessReference>({ zoneId: normWireRequired(normWireString) });
