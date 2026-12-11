/** 🧽️ `clear-vent-monthly-fan-evidence` wire twin: the leaf payload `ClearVentMonthlyFanEvidence`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface ClearVentMonthlyFanEvidence {
  ventId: string;
}

export const parseClearVentMonthlyFanEvidence: NormWireReader<ClearVentMonthlyFanEvidence> = normWireObject<ClearVentMonthlyFanEvidence>({ ventId: normWireRequired(normWireString) });
