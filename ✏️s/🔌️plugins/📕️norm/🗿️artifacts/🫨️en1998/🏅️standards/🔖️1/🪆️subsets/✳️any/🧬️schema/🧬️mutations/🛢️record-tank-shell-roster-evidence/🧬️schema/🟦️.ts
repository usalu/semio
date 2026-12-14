/** 🛢️ Tank shell evidence event wire contract. */
import { normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRefuse, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellAssessment, parseEn1998TankShellAssessment, type En1998TankShellSection, parseEn1998TankShellSection } from "../../../📸️snapshot/🟦️.ts";
export interface RecordTankShellRosterEvidence {
  mutation: "recordTankShellRosterEvidence";
  assessmentId: string;
  source: string;
}
export const parseRecordTankShellRosterEvidence: NormWireReader<RecordTankShellRosterEvidence> = normWireObject<RecordTankShellRosterEvidence>({ mutation: normWireRequired(normWireLiteral("recordTankShellRosterEvidence")), assessmentId: normWireRequired(normWireString), source: normWireRequired(normWireString) });
