/** 🌡️ `change-zone-ventilation-effectiveness` wire twin: the leaf payload `ChangeZoneVentilationEffectiveness`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString, normWireNumber } from "@semio-tech/norm-js/registry/contract";

export interface ChangeZoneVentilationEffectiveness {
  zoneId: string;
  newVentilationEffectiveness: number;
}

export const parseChangeZoneVentilationEffectiveness: NormWireReader<ChangeZoneVentilationEffectiveness> = normWireObject<ChangeZoneVentilationEffectiveness>({ zoneId: normWireRequired(normWireString), newVentilationEffectiveness: normWireRequired(normWireNumber) });
