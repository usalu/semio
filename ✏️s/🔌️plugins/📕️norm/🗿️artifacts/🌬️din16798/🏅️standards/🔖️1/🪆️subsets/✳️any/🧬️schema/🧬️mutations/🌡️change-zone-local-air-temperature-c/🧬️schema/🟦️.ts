/** 🌡️ `change-zone-local-air-temperature-c` wire twin: the leaf payload `ChangeZoneLocalAirTemperatureC`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString, normWireNumber } from "@semio-tech/norm-js/registry/contract";

export interface ChangeZoneLocalAirTemperatureC {
  zoneId: string;
  newLocalAirTemperatureC: number;
}

export const parseChangeZoneLocalAirTemperatureC: NormWireReader<ChangeZoneLocalAirTemperatureC> = normWireObject<ChangeZoneLocalAirTemperatureC>({ zoneId: normWireRequired(normWireString), newLocalAirTemperatureC: normWireRequired(normWireNumber) });
