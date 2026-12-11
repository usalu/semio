/** 🧊️ `clear-zone-local-thermal-comfort` wire twin: the leaf payload `ClearZoneLocalThermalComfort`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearZoneLocalThermalComfort {
  zoneId: string;
}

export const parseClearZoneLocalThermalComfort: NormWireReader<ClearZoneLocalThermalComfort> = normWireObject<ClearZoneLocalThermalComfort>({ zoneId: normWireRequired(normWireString) });
