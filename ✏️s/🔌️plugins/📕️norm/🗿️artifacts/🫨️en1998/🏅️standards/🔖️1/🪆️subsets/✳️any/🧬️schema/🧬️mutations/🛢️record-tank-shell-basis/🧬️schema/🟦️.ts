/** 🛢️ Tank shell evidence event wire contract. */
import { normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRefuse, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellAssessment, parseEn1998TankShellAssessment, type En1998TankShellSection, parseEn1998TankShellSection } from "../../../📸️snapshot/🟦️.ts";
export interface RecordTankShellBasis {
  mutation: "recordTankShellBasis";
  assessmentId: string;
  tankId: string;
  scope: "unconfirmed" | "cylindrical-steel";
  heightM: number;
}
export const parseRecordTankShellBasis: NormWireReader<RecordTankShellBasis> = normWireObject<RecordTankShellBasis>({ mutation: normWireRequired(normWireLiteral("recordTankShellBasis")), assessmentId: normWireRequired(normWireString), tankId: normWireRequired(normWireString), scope: normWireRequired(normWireLiteral("unconfirmed", "cylindrical-steel")), heightM: normWireRequired(normWireNumber) });
