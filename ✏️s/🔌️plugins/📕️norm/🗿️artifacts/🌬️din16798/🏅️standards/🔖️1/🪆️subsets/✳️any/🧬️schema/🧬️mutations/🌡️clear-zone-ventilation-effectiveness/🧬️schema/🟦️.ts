/** 🌡️ `clear-zone-ventilation-effectiveness` wire twin: the leaf payload `ClearZoneVentilationEffectiveness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearZoneVentilationEffectiveness {
  zoneId: string;
}

export const parseClearZoneVentilationEffectiveness: NormWireReader<ClearZoneVentilationEffectiveness> = normWireObject<ClearZoneVentilationEffectiveness>({ zoneId: normWireRequired(normWireString) });
