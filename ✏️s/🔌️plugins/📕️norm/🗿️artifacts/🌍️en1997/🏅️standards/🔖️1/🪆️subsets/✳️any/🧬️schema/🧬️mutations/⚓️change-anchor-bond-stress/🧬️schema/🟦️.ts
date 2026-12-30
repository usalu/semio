/** ⚓️ `change-anchor-bond-stress` wire twin: the leaf payload `ChangeAnchorBondStress`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeAnchorBondStress {
  mutation: "changeAnchorBondStress";
  id: string;
  newBondStress: number;
}

export const parseChangeAnchorBondStress: NormWireReader<ChangeAnchorBondStress> = normWireObject<ChangeAnchorBondStress>({ mutation: normWireRequired(normWireLiteral("changeAnchorBondStress")), id: normWireRequired(normWireString), newBondStress: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
