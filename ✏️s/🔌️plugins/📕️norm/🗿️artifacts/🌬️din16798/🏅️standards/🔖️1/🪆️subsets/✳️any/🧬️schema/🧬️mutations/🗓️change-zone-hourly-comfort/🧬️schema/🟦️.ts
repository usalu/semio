/** 🗓️ `change-zone-hourly-comfort` wire twin: the leaf payload `ChangeZoneHourlyComfort`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Din16798HourlyComfortEvidence, parseDin16798HourlyComfortEvidence } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeZoneHourlyComfort {
  zoneId: string;
  newHourlyComfort: Din16798HourlyComfortEvidence;
}

export const parseChangeZoneHourlyComfort: NormWireReader<ChangeZoneHourlyComfort> = normWireObject<ChangeZoneHourlyComfort>({ zoneId: normWireRequired(normWireString), newHourlyComfort: normWireRequired(parseDin16798HourlyComfortEvidence) });
