/** ✏️ `change-tie-beam-displacement-limit-source` wire twin: the leaf payload `ChangeTieBeamDisplacementLimitSource`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeTieBeamDisplacementLimitSource {
  mutation: "changeTieBeamDisplacementLimitSource";
  id: string;
  newDisplacementLimitSource: string;
}

export const parseChangeTieBeamDisplacementLimitSource: NormWireReader<ChangeTieBeamDisplacementLimitSource> = normWireObject<ChangeTieBeamDisplacementLimitSource>({ mutation: normWireRequired(normWireLiteral("changeTieBeamDisplacementLimitSource")), id: normWireRequired(normWireString), newDisplacementLimitSource: normWireRequired(normWireString) });
