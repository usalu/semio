/** 🛢️ Tank shell evidence event wire contract. */
import { normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRefuse, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellAssessment, parseEn1998TankShellAssessment, type En1998TankShellSection, parseEn1998TankShellSection } from "../../../📸️snapshot/🟦️.ts";
const parseEmptyAssessment: NormWireReader<En1998TankShellAssessment> = (value, at) => { const row = parseEn1998TankShellAssessment(value, at); return row.sections.length === 0 ? row : normWireRefuse(at ?? "$", "new assessment must have no sections"); };
export interface OpenTankShellAssessment {
  mutation: "openTankShellAssessment";
  index?: number | null;
  assessment: En1998TankShellAssessment;
}
export const parseOpenTankShellAssessment: NormWireReader<OpenTankShellAssessment> = normWireObject<OpenTankShellAssessment>({ mutation: normWireRequired(normWireLiteral("openTankShellAssessment")), index: normWireOptional(normWireNullable(normWireRange(normWireInteger, {minimum:0}))), assessment: normWireRequired(parseEmptyAssessment) });
