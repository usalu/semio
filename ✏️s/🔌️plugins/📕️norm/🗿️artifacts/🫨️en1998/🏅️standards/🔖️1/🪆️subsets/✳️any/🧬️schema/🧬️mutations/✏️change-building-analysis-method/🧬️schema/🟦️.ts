/** ✏️ `change-building-analysis-method` wire twin: the leaf payload `ChangeBuildingAnalysisMethod`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBuildingAnalysisMethod {
  mutation: "changeBuildingAnalysisMethod";
  id: string;
  newAnalysisMethod: "derived" | "lf" | "mrs" | "pushover" | "nlth";
}

export const parseChangeBuildingAnalysisMethod: NormWireReader<ChangeBuildingAnalysisMethod> = normWireObject<ChangeBuildingAnalysisMethod>({ mutation: normWireRequired(normWireLiteral("changeBuildingAnalysisMethod")), id: normWireRequired(normWireString), newAnalysisMethod: normWireRequired(normWireLiteral("derived", "lf", "mrs", "pushover", "nlth")) });
