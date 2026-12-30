/** 🌉 `change-bridge-deck-mass` wire twin: the leaf payload `ChangeBridgeDeckMass`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeDeckMass {
  mutation: "changeBridgeDeckMass";
  id: string;
  newDeckMass: number;
}

export const parseChangeBridgeDeckMass: NormWireReader<ChangeBridgeDeckMass> = normWireObject<ChangeBridgeDeckMass>({ mutation: normWireRequired(normWireLiteral("changeBridgeDeckMass")), id: normWireRequired(normWireString), newDeckMass: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
