/** 🌡️ `change-zone-local-thermal-comfort` wire twin: the leaf payload `ChangeZoneLocalThermalComfort`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Din16798LocalThermalComfortEvidence, parseDin16798LocalThermalComfortEvidence } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeZoneLocalThermalComfort {
  zoneId: string;
  newLocalThermalComfort: Din16798LocalThermalComfortEvidence;
}

export const parseChangeZoneLocalThermalComfort: NormWireReader<ChangeZoneLocalThermalComfort> = normWireObject<ChangeZoneLocalThermalComfort>({ zoneId: normWireRequired(normWireString), newLocalThermalComfort: normWireRequired(parseDin16798LocalThermalComfortEvidence) });
