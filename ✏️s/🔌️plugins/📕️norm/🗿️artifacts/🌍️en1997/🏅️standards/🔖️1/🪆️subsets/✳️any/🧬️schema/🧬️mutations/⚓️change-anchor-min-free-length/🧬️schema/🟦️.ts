/** ⚓️ `change-anchor-min-free-length` wire twin: the leaf payload `ChangeAnchorMinFreeLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAnchorMinFreeLength {
  mutation: "changeAnchorMinFreeLength";
  id: string;
  newMinFreeLength: number;
}

export const parseChangeAnchorMinFreeLength: NormWireReader<ChangeAnchorMinFreeLength> = normWireObject<ChangeAnchorMinFreeLength>({ mutation: normWireRequired(normWireLiteral("changeAnchorMinFreeLength")), id: normWireRequired(normWireString), newMinFreeLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
