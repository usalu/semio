/** ✏️ `change-assessment-retrofit-source` wire twin: the leaf payload `ChangeAssessmentRetrofitSource`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAssessmentRetrofitSource {
  mutation: "changeAssessmentRetrofitSource";
  id: string;
  newRetrofitCapacitySource: string;
}

export const parseChangeAssessmentRetrofitSource: NormWireReader<ChangeAssessmentRetrofitSource> = normWireObject<ChangeAssessmentRetrofitSource>({ mutation: normWireRequired(normWireLiteral("changeAssessmentRetrofitSource")), id: normWireRequired(normWireString), newRetrofitCapacitySource: normWireRequired(normWireString) });
