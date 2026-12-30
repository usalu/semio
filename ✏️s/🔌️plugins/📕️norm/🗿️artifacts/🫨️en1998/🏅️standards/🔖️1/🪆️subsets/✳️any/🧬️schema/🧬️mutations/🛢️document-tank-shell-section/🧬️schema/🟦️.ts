/** 🛢️ `document-tank-shell-section` wire twin: the leaf payload `DocumentTankShellSection`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireInteger, normWireLiteral, normWireNullable, normWireObject, normWireOptional, normWirePattern, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1998TankShellSection, parseEn1998TankShellSection } from "../../../📸️snapshot/🟦️.ts";

export interface DocumentTankShellSection {
  mutation: "documentTankShellSection";
  assessmentId: string;
  index?: number | null;
  section: En1998TankShellSection;
}

export const parseDocumentTankShellSection: NormWireReader<DocumentTankShellSection> = normWireObject<DocumentTankShellSection>({ mutation: normWireRequired(normWireLiteral("documentTankShellSection")), assessmentId: normWireRequired(normWirePattern(normWireString, "\\S")), index: normWireOptional(normWireNullable(normWireRange(normWireInteger, {"minimum":0}))), section: normWireRequired(parseEn1998TankShellSection) });
