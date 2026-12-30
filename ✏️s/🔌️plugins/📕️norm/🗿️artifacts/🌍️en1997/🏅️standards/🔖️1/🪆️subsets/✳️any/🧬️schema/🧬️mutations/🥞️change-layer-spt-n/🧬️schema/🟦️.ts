/** 🥞️ `change-layer-spt-n` wire twin: the leaf payload `ChangeLayerSptN`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeLayerSptN {
  mutation: "changeLayerSptN";
  id: string;
  newSptN: number;
}

export const parseChangeLayerSptN: NormWireReader<ChangeLayerSptN> = normWireObject<ChangeLayerSptN>({ mutation: normWireRequired(normWireLiteral("changeLayerSptN")), id: normWireRequired(normWireString), newSptN: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
