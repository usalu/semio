/** 🛢️ Tank shell evidence event wire contract. */
import { normWireInteger, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRefuse, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellAssessment, parseEn1998TankShellAssessment, type En1998TankShellSection, parseEn1998TankShellSection } from "../../../📸️snapshot/🟦️.ts";
export interface DocumentTankShellSection {
  mutation: "documentTankShellSection";
  assessmentId: string;
  index?: number | null;
  section: En1998TankShellSection;
}
export const parseDocumentTankShellSection: NormWireReader<DocumentTankShellSection> = normWireObject<DocumentTankShellSection>({ mutation: normWireRequired(normWireLiteral("documentTankShellSection")), assessmentId: normWireRequired(normWireString), index: normWireOptional(normWireNullable(normWireRange(normWireInteger, {minimum:0}))), section: normWireRequired(parseEn1998TankShellSection) });
