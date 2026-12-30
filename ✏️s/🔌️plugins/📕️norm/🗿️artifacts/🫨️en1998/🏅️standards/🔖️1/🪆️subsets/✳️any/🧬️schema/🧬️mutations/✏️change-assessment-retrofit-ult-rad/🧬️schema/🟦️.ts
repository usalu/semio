/** ✏️ `change-assessment-retrofit-ult-rad` wire twin: the leaf payload `ChangeAssessmentRetrofitUltRad`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAssessmentRetrofitUltRad {
  mutation: "changeAssessmentRetrofitUltRad";
  id: string;
  newRetrofitChordRotationUltimateRad: number;
}

export const parseChangeAssessmentRetrofitUltRad: NormWireReader<ChangeAssessmentRetrofitUltRad> = normWireObject<ChangeAssessmentRetrofitUltRad>({ mutation: normWireRequired(normWireLiteral("changeAssessmentRetrofitUltRad")), id: normWireRequired(normWireString), newRetrofitChordRotationUltimateRad: normWireRequired(normWireNumber) });
