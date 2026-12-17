/** 📎️ `change-zone-ventilation-effectiveness-reference` wire twin: the leaf payload `ChangeZoneVentilationEffectivenessReference`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ChangeZoneVentilationEffectivenessReference {
  zoneId: string;
  newVentilationEffectivenessReference: string;
}

export const parseChangeZoneVentilationEffectivenessReference: NormWireReader<ChangeZoneVentilationEffectivenessReference> = normWireObject<ChangeZoneVentilationEffectivenessReference>({ zoneId: normWireRequired(normWireString), newVentilationEffectivenessReference: normWireRequired(normWireString) });
