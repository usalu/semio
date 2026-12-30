/** ✏️ `change-bearing-offset-m` wire twin: the leaf payload `ChangeBearingOffsetM`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeBearingOffsetM {
  mutation: "changeBearingOffsetM";
  id: string;
  newOffsetDisplacementM: number;
}

export const parseChangeBearingOffsetM: NormWireReader<ChangeBearingOffsetM> = normWireObject<ChangeBearingOffsetM>({ mutation: normWireRequired(normWireLiteral("changeBearingOffsetM")), id: normWireRequired(normWireString), newOffsetDisplacementM: normWireRequired(normWireNumber) });
