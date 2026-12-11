/** 🗂️ `change-vent-monthly-fan-evidence` wire twin: the leaf payload `ChangeVentMonthlyFanEvidence`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Din16798MonthlyFanEvidence, parseDin16798MonthlyFanEvidence } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeVentMonthlyFanEvidence {
  ventId: string;
  newMonthlyFanEvidence: Din16798MonthlyFanEvidence;
}

export const parseChangeVentMonthlyFanEvidence: NormWireReader<ChangeVentMonthlyFanEvidence> = normWireObject<ChangeVentMonthlyFanEvidence>({ ventId: normWireRequired(normWireString), newMonthlyFanEvidence: normWireRequired(parseDin16798MonthlyFanEvidence) });
