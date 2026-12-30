/** 🌉 `change-bridge-natural-frequency` wire twin: the leaf payload `ChangeBridgeNaturalFrequency`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeNaturalFrequency {
  mutation: "changeBridgeNaturalFrequency";
  id: string;
  newNaturalFrequency: number;
}

export const parseChangeBridgeNaturalFrequency: NormWireReader<ChangeBridgeNaturalFrequency> = normWireObject<ChangeBridgeNaturalFrequency>({ mutation: normWireRequired(normWireLiteral("changeBridgeNaturalFrequency")), id: normWireRequired(normWireString), newNaturalFrequency: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
