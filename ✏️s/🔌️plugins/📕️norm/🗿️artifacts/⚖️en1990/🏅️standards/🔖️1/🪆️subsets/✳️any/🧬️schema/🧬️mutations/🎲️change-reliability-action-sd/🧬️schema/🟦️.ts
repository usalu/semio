/** 🎲 `change-reliability-action-sd` wire twin: the leaf payload `ChangeReliabilityActionSd`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeReliabilityActionSd {
  mutation: "changeReliabilityActionSd";
  id: string;
  newActionSd: number;
}

export const parseChangeReliabilityActionSd: NormWireReader<ChangeReliabilityActionSd> = normWireObject<ChangeReliabilityActionSd>({ mutation: normWireRequired(normWireLiteral("changeReliabilityActionSd")), id: normWireRequired(normWireString), newActionSd: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
