/** 🌡️ `clear-zone-local-air-temperature-c` wire twin: the leaf payload `ClearZoneLocalAirTemperatureC`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearZoneLocalAirTemperatureC {
  zoneId: string;
}

export const parseClearZoneLocalAirTemperatureC: NormWireReader<ClearZoneLocalAirTemperatureC> = normWireObject<ClearZoneLocalAirTemperatureC>({ zoneId: normWireRequired(normWireString) });
