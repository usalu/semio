/** ✏️ `change-assessment-retrofit-yield-rad` wire twin: the leaf payload `ChangeAssessmentRetrofitYieldRad`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAssessmentRetrofitYieldRad {
  mutation: "changeAssessmentRetrofitYieldRad";
  id: string;
  newRetrofitChordRotationYieldRad: number;
}

export const parseChangeAssessmentRetrofitYieldRad: NormWireReader<ChangeAssessmentRetrofitYieldRad> = normWireObject<ChangeAssessmentRetrofitYieldRad>({ mutation: normWireRequired(normWireLiteral("changeAssessmentRetrofitYieldRad")), id: normWireRequired(normWireString), newRetrofitChordRotationYieldRad: normWireRequired(normWireNumber) });
