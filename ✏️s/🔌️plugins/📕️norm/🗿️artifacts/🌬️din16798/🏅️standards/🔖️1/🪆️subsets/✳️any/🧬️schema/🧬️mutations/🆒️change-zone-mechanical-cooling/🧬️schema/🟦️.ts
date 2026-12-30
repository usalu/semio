/** 🆒️ `change-zone-mechanical-cooling` wire twin: the leaf payload `ChangeZoneMechanicalCooling`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Din16798MechanicalCooling, parseDin16798MechanicalCooling } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeZoneMechanicalCooling {
  zoneId: string;
  newMechanicalCooling: Din16798MechanicalCooling;
}

export const parseChangeZoneMechanicalCooling: NormWireReader<ChangeZoneMechanicalCooling> = normWireObject<ChangeZoneMechanicalCooling>({ zoneId: normWireRequired(normWireString), newMechanicalCooling: normWireRequired(parseDin16798MechanicalCooling) });
