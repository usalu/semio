/** ⛰️ `change-slope-length` wire twin: the leaf payload `ChangeSlopeLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeSlopeLength {
  mutation: "changeSlopeLength";
  id: string;
  newLength: number;
}

export const parseChangeSlopeLength: NormWireReader<ChangeSlopeLength> = normWireObject<ChangeSlopeLength>({ mutation: normWireRequired(normWireLiteral("changeSlopeLength")), id: normWireRequired(normWireString), newLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
