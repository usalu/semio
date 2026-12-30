/** ✏️ `change-bridge-bearing-offset-m` wire twin: the leaf payload `ChangeBridgeBearingOffsetM`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBridgeBearingOffsetM {
  mutation: "changeBridgeBearingOffsetM";
  id: string;
  newBearingOffsetDisplacementM: number;
}

export const parseChangeBridgeBearingOffsetM: NormWireReader<ChangeBridgeBearingOffsetM> = normWireObject<ChangeBridgeBearingOffsetM>({ mutation: normWireRequired(normWireLiteral("changeBridgeBearingOffsetM")), id: normWireRequired(normWireString), newBearingOffsetDisplacementM: normWireRequired(normWireNumber) });
