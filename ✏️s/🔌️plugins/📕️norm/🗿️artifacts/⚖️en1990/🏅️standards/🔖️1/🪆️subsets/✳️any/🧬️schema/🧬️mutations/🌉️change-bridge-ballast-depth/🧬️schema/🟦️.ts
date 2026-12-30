/** 🌉 `change-bridge-ballast-depth` wire twin: the leaf payload `ChangeBridgeBallastDepth`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeBallastDepth {
  mutation: "changeBridgeBallastDepth";
  id: string;
  newBallastDepth: number;
}

export const parseChangeBridgeBallastDepth: NormWireReader<ChangeBridgeBallastDepth> = normWireObject<ChangeBridgeBallastDepth>({ mutation: normWireRequired(normWireLiteral("changeBridgeBallastDepth")), id: normWireRequired(normWireString), newBallastDepth: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
