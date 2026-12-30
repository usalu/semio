/** 🛢️ `withdraw-tank-shell-assessment` wire twin: the leaf payload `WithdrawTankShellAssessment`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWirePattern, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface WithdrawTankShellAssessment {
  mutation: "withdrawTankShellAssessment";
  assessmentId: string;
}

export const parseWithdrawTankShellAssessment: NormWireReader<WithdrawTankShellAssessment> = normWireObject<WithdrawTankShellAssessment>({ mutation: normWireRequired(normWireLiteral("withdrawTankShellAssessment")), assessmentId: normWireRequired(normWirePattern(normWireString, "\\S")) });
