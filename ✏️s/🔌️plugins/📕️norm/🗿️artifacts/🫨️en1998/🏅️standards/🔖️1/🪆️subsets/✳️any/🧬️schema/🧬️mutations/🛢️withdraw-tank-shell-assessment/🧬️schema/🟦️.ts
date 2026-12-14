/** 🛢️ Tank shell evidence event wire contract. */
import { normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRefuse, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellAssessment, parseEn1998TankShellAssessment, type En1998TankShellSection, parseEn1998TankShellSection } from "../../../📸️snapshot/🟦️.ts";
export interface WithdrawTankShellAssessment {
  mutation: "withdrawTankShellAssessment";
  assessmentId: string;
}
export const parseWithdrawTankShellAssessment: NormWireReader<WithdrawTankShellAssessment> = normWireObject<WithdrawTankShellAssessment>({ mutation: normWireRequired(normWireLiteral("withdrawTankShellAssessment")), assessmentId: normWireRequired(normWireString) });
