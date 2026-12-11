/** 🧹️ `clear-zone-hourly-comfort` wire twin: the leaf payload `ClearZoneHourlyComfort`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearZoneHourlyComfort {
  zoneId: string;
}

export const parseClearZoneHourlyComfort: NormWireReader<ClearZoneHourlyComfort> = normWireObject<ClearZoneHourlyComfort>({ zoneId: normWireRequired(normWireString) });
