/** 🌉️ Explicitly replace the documented air-treatment evidence. */
import { normWireLiteral, normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { parseAirTreatmentEvidence, type AirTreatmentEvidence } from "../../../📸️snapshot/🟦️.ts";
export interface ChangeAirTreatmentEvidence { mutation: "changeAirTreatmentEvidence"; newAirTreatmentEvidence: AirTreatmentEvidence | null; }
export const parseChangeAirTreatmentEvidence: NormWireReader<ChangeAirTreatmentEvidence> = normWireObject<ChangeAirTreatmentEvidence>({ mutation: normWireRequired(normWireLiteral("changeAirTreatmentEvidence")), newAirTreatmentEvidence: normWireRequired(normWireNullable(parseAirTreatmentEvidence)) });
