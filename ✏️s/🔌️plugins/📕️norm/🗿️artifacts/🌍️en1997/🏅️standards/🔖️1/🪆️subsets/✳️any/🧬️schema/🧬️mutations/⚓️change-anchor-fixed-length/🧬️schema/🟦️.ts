/** ⚓️ `change-anchor-fixed-length` wire twin: the leaf payload `ChangeAnchorFixedLength`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAnchorFixedLength {
  mutation: "changeAnchorFixedLength";
  id: string;
  newFixedLength: number;
}

export const parseChangeAnchorFixedLength: NormWireReader<ChangeAnchorFixedLength> = normWireObject<ChangeAnchorFixedLength>({ mutation: normWireRequired(normWireLiteral("changeAnchorFixedLength")), id: normWireRequired(normWireString), newFixedLength: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
