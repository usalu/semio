/** 🛢️ `withdraw-tank-shell-section` wire twin: the leaf payload `WithdrawTankShellSection`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWirePattern, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface WithdrawTankShellSection {
  mutation: "withdrawTankShellSection";
  assessmentId: string;
  sectionId: string;
}

export const parseWithdrawTankShellSection: NormWireReader<WithdrawTankShellSection> = normWireObject<WithdrawTankShellSection>({ mutation: normWireRequired(normWireLiteral("withdrawTankShellSection")), assessmentId: normWireRequired(normWirePattern(normWireString, "\\S")), sectionId: normWireRequired(normWirePattern(normWireString, "\\S")) });
